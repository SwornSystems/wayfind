use alloc::borrow::ToOwned as _;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::ToString as _;
use core::fmt;
use core::num::NonZeroUsize;

use crate::bounds::Bounds;
use crate::needle::NeedleCache;
use crate::state::{DynamicState, EndWildcardState, StaticState, WildcardState};
use crate::storage::Storage;

/// Per-search state.
pub(crate) struct SearchContext<'p> {
    pub needles: NeedleCache,
    pub caps: Storage<usize, 8>,
    pub parameters: Storage<&'p str, 4>,
}

impl SearchContext<'_> {
    pub(crate) const fn new() -> Self {
        Self {
            needles: NeedleCache::new(),
            caps: Storage::new(),
            parameters: Storage::new(),
        }
    }

    /// Caps a boundary scan to exclude everything an earlier visit covered.
    fn cap(&self, node: Option<NonZeroUsize>, offset: usize, max: usize) -> usize {
        let Some(node) = node else {
            return max;
        };

        match self.caps.get(node.get() - 1) {
            Some(&current) => max.min(current.saturating_sub(offset + 1)),
            None => max,
        }
    }

    /// Lowers a node's cap after a visit fails.
    fn lower(&mut self, node: Option<NonZeroUsize>, offset: usize) {
        let Some(node) = node else {
            return;
        };

        if let Some(current) = self.caps.slot(node.get() - 1, usize::MAX) {
            *current = (*current).min(offset + 1);
        }
    }
}

/// A route stored at a leaf node.
#[derive(Clone, Debug)]
pub(crate) struct Route<T> {
    pub data: T,
    pub template: Box<str>,
}

/// Node children search approach.
#[derive(Clone, Debug)]
pub(crate) enum SearchMode {
    /// All children are whole segments.
    Segment,
    /// Children can have inline suffixes.
    Inline,
}

/// The parameter children of a node.
#[derive(Clone, Debug)]
pub(crate) struct Parameters<T> {
    pub dynamic_child: Option<Node<DynamicState, T>>,
    pub wildcard_child: Option<Node<WildcardState, T>>,
    pub end_wildcard: Option<EndWildcardState<T>>,
}

impl<T> Parameters<T> {
    pub(crate) const fn is_empty(&self) -> bool {
        self.dynamic_child.is_none() && self.wildcard_child.is_none() && self.end_wildcard.is_none()
    }
}

/// An immutable node in the search tree.
#[derive(Clone, Debug)]
pub(crate) struct Node<S, T> {
    pub state: S,
    pub data: Option<Box<Route<T>>>,

    pub static_children: Box<[Node<StaticState, T>]>,
    pub parameters: Option<Box<Parameters<T>>>,

    pub bounds: Bounds,
}

impl<S, T> Node<S, T> {
    pub(crate) fn dynamic_child(&self) -> Option<&Node<DynamicState, T>> {
        self.parameters.as_deref()?.dynamic_child.as_ref()
    }

    pub(crate) fn wildcard_child(&self) -> Option<&Node<WildcardState, T>> {
        self.parameters.as_deref()?.wildcard_child.as_ref()
    }

    pub(crate) fn end_wildcard(&self) -> Option<&EndWildcardState<T>> {
        self.parameters.as_deref()?.end_wildcard.as_ref()
    }

    pub(crate) fn search<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
    ) -> Option<&'r Route<T>> {
        self.search_at(ctx, path, 0)
    }

    fn search_at<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        if offset == path.len() {
            return self.data.as_deref();
        }

        let length = path.len() - offset;
        if length < self.bounds.lower() || length > self.bounds.upper() {
            return None;
        }

        if let Some(result) = self.search_static(ctx, path, offset) {
            return Some(result);
        }

        let parameters = self.parameters.as_deref()?;

        let dynamic = match parameters
            .dynamic_child
            .as_ref()
            .map(|child| &child.state.search)
        {
            Some(SearchMode::Segment) => self.search_dynamic_segment(ctx, path, offset),
            Some(SearchMode::Inline) => self.search_dynamic_inline(ctx, path, offset),
            None => None,
        };

        if let Some(result) = dynamic {
            return Some(result);
        }

        let wildcard = match parameters
            .wildcard_child
            .as_ref()
            .map(|child| &child.state.search)
        {
            Some(SearchMode::Segment) => self.search_wildcard_segment(ctx, path, offset),
            Some(SearchMode::Inline) => self.search_wildcard_inline(ctx, path, offset),
            None => None,
        };

        if let Some(result) = wildcard {
            return Some(result);
        }

        self.search_end_wildcard(ctx, path, offset)
    }

    fn search_static<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let (mut child, mut offset) = self.next_static(path, offset)?;

        while offset < path.len() {
            if child.parameters.is_some() {
                return child.search_at(ctx, path, offset);
            }

            (child, offset) = child.next_static(path, offset)?;
        }

        child.data.as_deref()
    }

    fn next_static(&self, path: &str, offset: usize) -> Option<(&Node<StaticState, T>, usize)> {
        let remaining = &path.as_bytes()[offset..];
        let first = remaining.first()?;

        for child in &self.static_children {
            if child.state.first != *first {
                continue;
            }

            let prefix = child.state.prefix.as_bytes();
            if remaining.len() < prefix.len() || prefix.iter().zip(remaining).any(|(a, b)| a != b) {
                continue;
            }

            return Some((child, offset + prefix.len()));
        }

        None
    }

    fn search_dynamic_segment<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let child = self.dynamic_child()?;
        let id = child.state.id;

        let remaining = &path.as_bytes()[offset..];

        let window = (ctx.cap(id, offset, remaining.len()) + 1).min(remaining.len());
        let limit = match memchr::memchr(b'/', &remaining[..window]) {
            Some(limit) if limit > 0 => limit,
            None if window == remaining.len() => remaining.len(),
            Some(_) | None => {
                ctx.lower(id, offset);
                return None;
            },
        };

        if remaining.len() - limit < child.bounds.lower() {
            ctx.lower(id, offset);
            return None;
        }

        let boundary = offset + limit;
        ctx.parameters.push(&path[offset..boundary]);

        if let Some(result) = child.search_at(ctx, path, boundary) {
            return Some(result);
        }

        ctx.parameters.pop();
        ctx.lower(id, offset);
        None
    }

    #[inline(never)]
    fn search_dynamic_inline<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let child = self.dynamic_child()?;
        let id = child.state.id;

        let remaining = &path.as_bytes()[offset..];

        if remaining.len() <= child.bounds.lower() {
            ctx.lower(id, offset);
            return None;
        }

        if !child.state.reachable.check(&mut ctx.needles, path, offset) {
            ctx.lower(id, offset);
            return None;
        }

        let max = remaining.len() - child.bounds.lower();
        let bound = ctx.cap(id, offset, max);

        let window = (bound + 1).min(remaining.len());
        let limit = memchr::memchr(b'/', &remaining[..window]);
        let cap = limit.unwrap_or(bound);

        // Try boundaries with known suffix.
        let mut segment = false;
        for position in child.state.suffixes.positions(remaining, cap) {
            segment |= limit == Some(position.get());

            let boundary = offset + position.get();
            ctx.parameters.push(&path[offset..boundary]);

            if let Some(result) = child.search_at(ctx, path, boundary) {
                return Some(result);
            }

            ctx.parameters.pop();
        }

        // Try the segment end as a boundary.
        let limit = match limit {
            Some(limit) if limit > 0 => limit,
            None if window == remaining.len() => remaining.len(),
            Some(_) | None => {
                ctx.lower(id, offset);
                return None;
            },
        };

        if segment || remaining.len() - limit < child.bounds.lower() {
            ctx.lower(id, offset);
            return None;
        }

        let boundary = offset + limit;
        ctx.parameters.push(&path[offset..boundary]);

        if let Some(result) = child.search_at(ctx, path, boundary) {
            return Some(result);
        }

        ctx.parameters.pop();
        ctx.lower(id, offset);
        None
    }

    #[inline(never)]
    fn search_wildcard_segment<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let child = self.wildcard_child()?;
        let id = child.state.id;

        let remaining = &path.as_bytes()[offset..];

        if remaining.len() <= child.bounds.lower() {
            ctx.lower(id, offset);
            return None;
        }

        if !child.state.reachable.check(&mut ctx.needles, path, offset) {
            ctx.lower(id, offset);
            return None;
        }

        let max = remaining.len() - child.bounds.lower();
        let cap = ctx.cap(id, offset, max);
        let upper = (cap + 1).min(remaining.len());

        let initial = memchr::memrchr(b'/', &remaining[..upper]);
        let positions = core::iter::successors(initial, |&position| {
            memchr::memrchr(b'/', &remaining[..position])
        });

        for position in positions.take_while(|&position| position > 0) {
            let after = &remaining[position..];
            if !child.state.suffixes.accepts(after) {
                continue;
            }

            let boundary = offset + position;
            ctx.parameters.push(&path[offset..boundary]);

            if let Some(result) = child.search_at(ctx, path, boundary) {
                return Some(result);
            }

            ctx.parameters.pop();
        }

        ctx.lower(id, offset);
        None
    }

    #[inline(never)]
    fn search_wildcard_inline<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let child = self.wildcard_child()?;
        let id = child.state.id;

        let remaining = &path.as_bytes()[offset..];

        if remaining.len() <= child.bounds.lower() {
            ctx.lower(id, offset);
            return None;
        }

        if !child.state.reachable.check(&mut ctx.needles, path, offset) {
            ctx.lower(id, offset);
            return None;
        }

        let max = remaining.len() - child.bounds.lower();
        let cap = ctx.cap(id, offset, max);

        for position in child.state.suffixes.positions(remaining, cap) {
            let boundary = offset + position.get();
            ctx.parameters.push(&path[offset..boundary]);

            if let Some(result) = child.search_at(ctx, path, boundary) {
                return Some(result);
            }

            ctx.parameters.pop();
        }

        ctx.lower(id, offset);
        None
    }

    fn search_end_wildcard<'r, 'p>(
        &'r self,
        ctx: &mut SearchContext<'p>,
        path: &'p str,
        offset: usize,
    ) -> Option<&'r Route<T>> {
        let child = self.end_wildcard()?;
        ctx.parameters.push(&path[offset..]);
        Some(&child.data)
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
            let key = node.state.to_string();
            if !key.is_empty() {
                if is_root {
                    writeln!(f, "{key}")?;
                } else {
                    let branch = if is_last { "╰─" } else { "├─" };
                    writeln!(f, "{padding}{branch} {key}")?;
                }
            }

            let padding = if !is_root && !key.is_empty() {
                if is_last {
                    format!("{padding}   ")
                } else {
                    format!("{padding}│  ")
                }
            } else {
                padding.to_owned()
            };

            let mut count = node.static_children.len()
                + usize::from(node.dynamic_child().is_some())
                + usize::from(node.wildcard_child().is_some())
                + usize::from(node.end_wildcard().is_some());

            for child in &node.static_children {
                count -= 1;
                display_node(f, child, &padding, key.is_empty(), count == 0)?;
            }

            if let Some(child) = node.dynamic_child() {
                count -= 1;
                display_node(f, child, &padding, key.is_empty(), count == 0)?;
            }

            if let Some(child) = node.wildcard_child() {
                count -= 1;
                display_node(f, child, &padding, key.is_empty(), count == 0)?;
            }

            if let Some(child) = node.end_wildcard() {
                let branch = if key.is_empty() { "" } else { "╰─ " };
                writeln!(f, "{padding}{branch}{child}")?;
            }

            Ok(())
        }

        display_node(f, self, "", true, true)
    }
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use crate::Match;
    use crate::state::RootState;

    assert!(size_of::<Node<RootState, usize>>() == 40, "root");
    assert!(size_of::<Node<StaticState, usize>>() == 64, "static");
    assert!(size_of::<Node<DynamicState, usize>>() == 112, "dynamic");
    assert!(size_of::<Node<WildcardState, usize>>() == 112, "wildcard");

    assert!(size_of::<Parameters<usize>>() == 264, "parameters");

    assert!(size_of::<StaticState>() == 24, "static");
    assert!(size_of::<DynamicState>() == 72, "dynamic");
    assert!(size_of::<WildcardState>() == 72, "wildcard");
    assert!(size_of::<EndWildcardState<usize>>() == 40, "end wildcard");

    assert!(size_of::<Route<usize>>() == 24, "route");
    assert!(size_of::<SearchContext<'_>>() == 304, "search");
    assert!(size_of::<Match<'_, '_, usize>>() == 104, "match");
};
