use alloc::boxed::Box;
use core::num::NonZeroUsize;

use memchr::memmem::FinderRev;

use crate::node::Node;

/// A single pre-computed suffix pattern.
#[derive(Clone, Debug)]
pub(crate) struct Suffix {
    bytes: Box<[u8]>,
    finder: FinderRev<'static>,
}

impl Suffix {
    fn new(suffix: &str) -> Self {
        let bytes: Box<[u8]> = suffix.as_bytes().into();
        let finder = FinderRev::new(&bytes).into_owned();
        Self { bytes, finder }
    }

    /// The greatest starting position not exceeding the bound.
    fn rfind(&self, remaining: &[u8], bound: usize) -> Option<usize> {
        let upper = (bound + self.bytes.len()).min(remaining.len());
        self.finder.rfind(&remaining[..upper])
    }
}

/// Pre-computed suffix patterns for parameter matching.
#[derive(Clone, Default, Debug)]
pub(crate) struct Suffixes {
    edges: Box<[Suffix]>,
}

impl Suffixes {
    /// Whether the input starts with any suffix's first edge.
    pub(crate) fn accepts(&self, after: &[u8]) -> bool {
        self.edges.iter().any(|edge| {
            after.len() >= edge.bytes.len() && edge.bytes.iter().zip(after).all(|(a, b)| a == b)
        })
    }

    /// Yields candidate boundary positions, walking from right to left.
    pub(crate) fn positions<'a>(
        &'a self,
        remaining: &'a [u8],
        cap: usize,
    ) -> impl Iterator<Item = NonZeroUsize> + 'a {
        let mut limit = cap;

        core::iter::from_fn(move || {
            let position = self
                .edges
                .iter()
                .filter_map(|edge| edge.rfind(remaining, limit))
                .max()?;

            limit = position.saturating_sub(1);
            NonZeroUsize::new(position)
        })
    }

    /// Computes the suffixes from a node's static descendants.
    pub(crate) fn compute<S, T>(node: &Node<S, T>) -> Self {
        let edges = node
            .static_children
            .iter()
            .map(|child| Suffix::new(&child.state.prefix))
            .collect();

        Self { edges }
    }
}
