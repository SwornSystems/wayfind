use alloc::borrow::ToOwned as _;
use alloc::boxed::Box;
use alloc::format;
use core::fmt;

use crate::collections::{SmallMap, SmallVec};
use crate::router::Match;
use crate::state::{DynamicState, EndWildcardState, StaticState, WildcardState};
use crate::suffixes::Suffixes;

/// Per-search state.
struct SearchContext<'p> {
    seen: SmallMap<usize, usize, 4>,
    parameters: SmallVec<&'p str, 4>,
}

impl SearchContext<'_> {
    const fn new() -> Self {
        Self {
            seen: SmallMap::new(),
            parameters: SmallVec::new(),
        }
    }

    /// Returns whether a recorded visit to a revisitable node covers an offset.
    #[cold]
    #[inline(never)]
    fn seen(&self, key: usize, offset: usize) -> bool {
        match self.seen.get(&key) {
            Some(&until) => offset <= until,
            None => false,
        }
    }

    /// Records a revisitable node as seen up to an offset.
    #[cold]
    #[inline(never)]
    fn record(&mut self, key: usize, until: usize) {
        self.seen.insert(key, until);
    }
}

/// A route stored at a leaf node.
#[derive(Clone, Debug)]
pub(crate) struct Route<T> {
    pub data: T,
    pub template: Box<str>,
    pub names: Box<[Box<str>]>,
}

/// Node children search approach.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SearchMode {
    /// All children are whole segments.
    Segment,
    /// Children can have inline suffixes.
    Inline(Suffixes),
}

/// An immutable node in the search tree.
#[derive(Clone, Debug)]
pub(crate) struct Node<S, T> {
    pub state: S,
    pub data: Option<Route<T>>,

    pub static_children: Box<[Node<StaticState, T>]>,
    pub dynamic_child: Option<Box<Node<DynamicState, T>>>,
    pub wildcard_child: Option<Box<Node<WildcardState, T>>>,
    pub end_wildcard: Option<Box<EndWildcardState<T>>>,
}

impl<T> Node<StaticState, T> {
    pub(crate) fn search<'r, 'p>(&'r self, path: &'p str) -> Option<Match<'r, 'p, T>> {
        if !self.state.matches(path.as_bytes()) {
            return None;
        }

        let mut node = self;
        let mut offset = node.state.prefix.len();

        loop {
            if offset == path.len() {
                return node
                    .data
                    .as_ref()
                    .map(|route| Match::new(route, SmallVec::new()));
            }

            if node.state.parameterized {
                let mut ctx = SearchContext::new();
                let route = node.search_at(&mut ctx, path, offset)?;
                return Some(Match::new(route, ctx.parameters));
            }

            let remaining = path.as_bytes().get(offset..)?;
            node = node
                .static_children
                .iter()
                .find(|child| child.state.matches(remaining))?;

            offset += node.state.prefix.len();
        }
    }
}

impl<S, T> Node<S, T> {
    fn search_at<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        if !self.static_children.is_empty()
            && let Some(result) = self.search_static(ctx, path, offset)
        {
            return Some(result);
        }

        if let Some(child) = self.dynamic_child.as_deref()
            && let Some(result) = Self::search_dynamic(child, ctx, path, offset)
        {
            return Some(result);
        }

        if let Some(child) = self.wildcard_child.as_deref()
            && let Some(result) = Self::search_wildcard(child, ctx, path, offset)
        {
            return Some(result);
        }

        if let Some(child) = self.end_wildcard.as_deref() {
            ctx.parameters.push(path.get(offset..)?);
            return Some(&child.data);
        }

        None
    }

    fn search_static<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        mut offset: usize,
    ) -> Option<&'r Route<T>> {
        if offset == path.len() {
            return self.data.as_ref();
        }

        let mut children = self.static_children.as_ref();

        loop {
            let remaining = path.as_bytes().get(offset..)?;
            let child = children
                .iter()
                .find(|child| child.state.matches(remaining))?;

            offset += child.state.prefix.len();
            if offset == path.len() {
                return child.data.as_ref();
            }

            if child.state.parameterized {
                return child.search_at(ctx, path, offset);
            }

            children = child.static_children.as_ref();
        }
    }

    fn search_dynamic<'r, 'p>(
        child: &'r Node<DynamicState, T>,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let ptr = core::ptr::from_ref(child).addr();
        if child.state.revisitable && ctx.seen(ptr, offset) {
            return None;
        }

        let remaining = path.as_bytes().get(offset..)?;
        let limit = match memchr::memchr(b'/', remaining) {
            Some(0) => return None,
            Some(limit) => limit,
            None => remaining.len(),
        };

        // Try inline suffixes within the segment first.
        if let SearchMode::Inline(suffixes) = child.state.search
            && let Some(result) = suffixes.search(remaining, limit, |position| {
                let boundary = offset + position;
                ctx.parameters.push(path.get(offset..boundary)?);

                if let Some(result) = child.search_static(ctx, path, boundary) {
                    return Some(result);
                }

                ctx.parameters.pop();
                None
            })
        {
            return Some(result);
        }

        // Try consuming the entire segment.
        let boundary = offset + limit;
        ctx.parameters.push(path.get(offset..boundary)?);

        if let Some(result) = child.search_static(ctx, path, boundary) {
            return Some(result);
        }

        ctx.parameters.pop();

        if child.state.revisitable {
            ctx.record(ptr, boundary);
        }

        None
    }

    fn search_wildcard<'r, 'p>(
        child: &'r Node<WildcardState, T>,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let ptr = core::ptr::from_ref(child).addr();
        if child.state.revisitable && ctx.seen(ptr, offset) {
            return None;
        }

        let remaining = path.as_bytes().get(offset..)?;
        if let Some(result) = child
            .state
            .suffixes
            .search(remaining, remaining.len(), |position| {
                let boundary = offset + position;
                ctx.parameters.push(path.get(offset..boundary)?);

                if let Some(result) = child.search_static(ctx, path, boundary) {
                    return Some(result);
                }

                ctx.parameters.pop();
                None
            })
        {
            return Some(result);
        }

        if child.state.revisitable {
            ctx.record(ptr, usize::MAX);
        }

        None
    }
}

impl<S: fmt::Display, T> fmt::Display for Node<S, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// Recursively writes a node and its children as an indented tree.
        ///
        /// # Errors
        ///
        /// Returns an error if writing to the formatter fails.
        fn display_node<S: fmt::Display, T>(
            f: &mut fmt::Formatter<'_>,
            node: &Node<S, T>,
            padding: &str,
            is_root: bool,
            is_last: bool,
        ) -> fmt::Result {
            if is_root {
                writeln!(f, "{}", node.state)?;
            } else {
                let branch = if is_last { "╰─" } else { "├─" };
                writeln!(f, "{padding}{branch} {}", node.state)?;
            }

            let padding = if is_root {
                padding.to_owned()
            } else if is_last {
                format!("{padding}   ")
            } else {
                format!("{padding}│  ")
            };

            let mut count = node.static_children.len()
                + usize::from(node.dynamic_child.is_some())
                + usize::from(node.wildcard_child.is_some())
                + usize::from(node.end_wildcard.is_some());

            for child in &node.static_children {
                count -= 1;
                display_node(f, child, &padding, false, count == 0)?;
            }

            if let Some(child) = &node.dynamic_child {
                count -= 1;
                display_node(f, child, &padding, false, count == 0)?;
            }

            if let Some(child) = &node.wildcard_child {
                count -= 1;
                display_node(f, child, &padding, false, count == 0)?;
            }

            if let Some(child) = &node.end_wildcard {
                writeln!(f, "{padding}╰─ {child}")?;
            }

            Ok(())
        }

        display_node(f, self, "", true, true)
    }
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use crate::{Match, Router};

    assert!(size_of::<Router<usize>>() == 104, "router");

    assert!(size_of::<Node<StaticState, usize>>() == 104, "static");
    assert!(size_of::<Node<DynamicState, usize>>() == 112, "dynamic");
    assert!(size_of::<Node<WildcardState, usize>>() == 112, "wildcard");

    assert!(size_of::<StaticState>() == 24, "static");
    assert!(size_of::<DynamicState>() == 32, "dynamic");
    assert!(size_of::<WildcardState>() == 32, "wildcard");
    assert!(size_of::<EndWildcardState<usize>>() == 56, "end wildcard");

    assert!(size_of::<Route<usize>>() == 40, "route");
    assert!(size_of::<SearchContext<'_>>() == 160, "search");
    assert!(size_of::<Match<'_, '_, usize>>() == 88, "match");
};
