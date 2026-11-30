use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::num::NonZeroUsize;

use crate::bounds::Bounds;
use crate::builder::BuilderNode;
use crate::node::{Node, SearchMode};
use crate::reachable::Reachable;
use crate::router::Router;
use crate::state::{RootState, StaticState};
use crate::suffixes::Suffixes;

/// Compiles a builder tree into an optimized tree.
pub(crate) struct Compiler {
    needles: BTreeMap<Box<str>, usize>,
    parameters: usize,
}

impl Compiler {
    pub(crate) fn run<T>(builder: BuilderNode<RootState, T>) -> Router<T> {
        let mut compiler = Self {
            needles: BTreeMap::new(),
            parameters: 0,
        };

        let root = compiler.compile(builder, false);
        Router::new(root)
    }

    fn compile<S, T>(&mut self, builder: BuilderNode<S, T>, revisitable: bool) -> Node<S, T> {
        let mut static_children: Vec<Node<StaticState, T>> = builder
            .static_children
            .into_iter()
            .map(|child| self.compile(child, revisitable))
            .collect();

        let dynamic_inline = builder
            .dynamic_child
            .as_deref()
            .is_some_and(|child| !child.is_segment_only());

        let wildcard_inline = builder
            .wildcard_child
            .as_deref()
            .is_some_and(|child| !child.is_segment_only());

        let dynamic_revisitable = revisitable || dynamic_inline;
        let wildcard_revisitable = true;

        let mut dynamic_child = builder
            .dynamic_child
            .map(|child| Box::new(self.compile(*child, dynamic_revisitable)));

        if let Some(child) = &mut dynamic_child {
            if revisitable {
                self.parameters += 1;
                child.state.id = NonZeroUsize::new(self.parameters);
            }

            child.state.suffixes = Suffixes::compute(child);
            child.state.reachable = Reachable::compute(child, &mut self.needles);
        }

        let mut wildcard_child = builder
            .wildcard_child
            .map(|child| Box::new(self.compile(*child, wildcard_revisitable)));

        if let Some(child) = &mut wildcard_child {
            if revisitable {
                self.parameters += 1;
                child.state.id = NonZeroUsize::new(self.parameters);
            }

            child.state.suffixes = Suffixes::compute(child);
            child.state.reachable = Reachable::compute(child, &mut self.needles);
        }

        static_children.sort_by(|a, b| a.state.prefix.cmp(&b.state.prefix));

        let dynamic_search = if dynamic_inline {
            SearchMode::Inline
        } else {
            SearchMode::Segment
        };

        let wildcard_search = if wildcard_inline {
            SearchMode::Inline
        } else {
            SearchMode::Segment
        };

        let parameterized =
            dynamic_child.is_some() || wildcard_child.is_some() || builder.end_wildcard.is_some();

        let mut node = Node {
            state: builder.state,
            data: builder.data,

            static_children: static_children.into_boxed_slice(),
            dynamic_child,
            wildcard_child,
            end_wildcard: builder.end_wildcard.map(Box::new),

            bounds: Bounds::default(),

            dynamic_search,
            wildcard_search,
            parameterized,
        };

        node.bounds = Bounds::compute(&node);
        node
    }
}
