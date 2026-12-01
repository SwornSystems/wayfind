use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::num::NonZeroUsize;

use crate::node::{Route, SearchMode};
use crate::reachable::Reachable;
use crate::suffixes::Suffixes;

/// Root node of the tree.
#[derive(Clone, Debug)]
pub(crate) struct RootState;

impl RootState {
    pub(crate) const fn new() -> Self {
        Self
    }
}

impl fmt::Display for RootState {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

/// A static prefix.
#[derive(Clone, Debug)]
pub(crate) struct StaticState {
    pub prefix: Box<str>,
    pub first: u8,
}

impl StaticState {
    pub(crate) fn new(prefix: &str) -> Self {
        Self {
            prefix: prefix.into(),
            first: prefix.bytes().next().unwrap_or_default(),
        }
    }
}

impl fmt::Display for StaticState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.prefix)
    }
}

/// A dynamic parameter.
#[derive(Clone, Debug)]
pub(crate) struct DynamicState {
    pub id: Option<NonZeroUsize>,
    pub names: Names,
    pub search: SearchMode,
    pub suffixes: Suffixes,
    pub reachable: Reachable,
}

impl DynamicState {
    pub(crate) fn new(name: &str) -> Self {
        Self {
            id: None,
            names: Names::new(name),
            search: SearchMode::Segment,
            suffixes: Suffixes::default(),
            reachable: Reachable::default(),
        }
    }
}

impl fmt::Display for DynamicState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.names)
    }
}

/// A mid-route wildcard parameter.
#[derive(Clone, Debug)]
pub(crate) struct WildcardState {
    pub id: Option<NonZeroUsize>,
    pub names: Names,
    pub search: SearchMode,
    pub suffixes: Suffixes,
    pub reachable: Reachable,
}

impl WildcardState {
    pub(crate) fn new(name: &str) -> Self {
        Self {
            id: None,
            names: Names::new(name),
            search: SearchMode::Segment,
            suffixes: Suffixes::default(),
            reachable: Reachable::default(),
        }
    }
}

impl fmt::Display for WildcardState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<*{}>", self.names)
    }
}

/// An end-of-route catch-all wildcard.
#[derive(Clone, Debug)]
pub(crate) struct EndWildcardState<T> {
    pub name: Box<str>,
    /// Stores data directly to avoid the need for the full `Node` machinery.
    pub data: Route<T>,
}

impl<T> EndWildcardState<T> {
    pub(crate) fn new(name: &str, data: Route<T>) -> Self {
        Self {
            name: name.into(),
            data,
        }
    }
}

impl<T> fmt::Display for EndWildcardState<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<*{}>", self.name)
    }
}

/// Shared parameter names.
#[derive(Clone, Debug)]
pub(crate) struct Names(Vec<Box<str>>);

impl Names {
    pub(crate) fn new(name: &str) -> Self {
        Self(vec![name.into()])
    }

    /// Adds a name, unless already present.
    pub(crate) fn insert(&mut self, name: &str) {
        if !self.0.iter().any(|existing| **existing == *name) {
            self.0.push(name.into());
            self.0.sort();
        }
    }
}

impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("|"))
    }
}
