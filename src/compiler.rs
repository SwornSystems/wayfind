use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::builder::BuilderNode;
use crate::node::{Node, SearchMode};
use crate::router::Router;
use crate::state::{RootState, StaticState};
use crate::suffixes::Suffixes;

/// Compiles a builder tree into an optimized tree.
pub(crate) struct Compiler;

impl Compiler {
    pub(crate) fn run<T>(builder: BuilderNode<RootState, T>) -> Router<T> {
        let root = builder
            .static_children
            .into_iter()
            .next()
            .map(|child| Self::compile_static(child, false));

        Router::new(root)
    }

    fn compile<S, T>(builder: BuilderNode<S, T>, revisitable: bool) -> Node<S, T> {
        let mut static_children: Vec<Node<StaticState, T>> = builder
            .static_children
            .into_iter()
            .map(|child| Self::compile_static(child, revisitable))
            .collect();

        let dynamic_inline = builder
            .dynamic_child
            .as_deref()
            .is_some_and(|child| !child.is_segment_only());

        let dynamic_revisitable = revisitable || dynamic_inline;
        let wildcard_revisitable = true;

        let mut dynamic_child = builder
            .dynamic_child
            .map(|child| Box::new(Self::compile(*child, dynamic_revisitable)));

        if let Some(child) = &mut dynamic_child {
            child.state.revisitable = revisitable;

            if dynamic_inline {
                child.state.search = SearchMode::Inline(Suffixes::compute(child));
            }
        }

        let mut wildcard_child = builder
            .wildcard_child
            .map(|child| Box::new(Self::compile(*child, wildcard_revisitable)));

        if let Some(child) = &mut wildcard_child {
            child.state.revisitable = revisitable;
            child.state.suffixes = Suffixes::compute(child);
        }

        static_children.sort_by(|a, b| a.state.prefix.cmp(&b.state.prefix));

        Node {
            state: builder.state,
            data: builder.data,

            static_children: static_children.into_boxed_slice(),
            dynamic_child,
            wildcard_child,
            end_wildcard: builder.end_wildcard.map(Box::new),
        }
    }

    fn compile_static<T>(
        builder: BuilderNode<StaticState, T>,
        revisitable: bool,
    ) -> Node<StaticState, T> {
        let mut compiled = Self::compile(builder, revisitable);

        compiled.state.parameterized = compiled.dynamic_child.is_some()
            || compiled.wildcard_child.is_some()
            || compiled.end_wildcard.is_some();

        compiled
    }
}
