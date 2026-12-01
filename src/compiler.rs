use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::num::NonZeroUsize;

use crate::bounds::Bounds;
use crate::builder::BuilderNode;
use crate::node::{Node, Parameters, SearchMode};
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
            .map(|child| self.compile(*child, dynamic_revisitable));

        if let Some(child) = &mut dynamic_child {
            if revisitable {
                self.parameters += 1;
                child.state.id = NonZeroUsize::new(self.parameters);
            }

            if dynamic_inline {
                child.state.search = SearchMode::Inline;
            }

            child.state.suffixes = Suffixes::compute(child);
            child.state.reachable = Reachable::compute(child, &mut self.needles);
        }

        let mut wildcard_child = builder
            .wildcard_child
            .map(|child| self.compile(*child, wildcard_revisitable));

        if let Some(child) = &mut wildcard_child {
            if revisitable {
                self.parameters += 1;
                child.state.id = NonZeroUsize::new(self.parameters);
            }

            if wildcard_inline {
                child.state.search = SearchMode::Inline;
            }

            child.state.suffixes = Suffixes::compute(child);
            child.state.reachable = Reachable::compute(child, &mut self.needles);
        }

        static_children.sort_by(|a, b| a.state.prefix.cmp(&b.state.prefix));

        let parameters = Parameters {
            dynamic_child,
            wildcard_child,
            end_wildcard: builder.end_wildcard,
        };

        let parameters = if parameters.is_empty() {
            None
        } else {
            Some(Box::new(parameters))
        };

        let mut node = Node {
            state: builder.state,
            data: builder.data.map(Box::new),

            static_children: static_children.into_boxed_slice(),
            parameters,

            bounds: Bounds::default(),
        };

        node.bounds = Bounds::compute(&node);
        node
    }
}
