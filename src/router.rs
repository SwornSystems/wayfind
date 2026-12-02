use core::fmt;

use crate::collections::SmallVec;
use crate::node::{Node, Route};
use crate::parameters::Parameters;
use crate::state::StaticState;

/// Stores data from a successful router match.
pub struct Match<'r, 'p, T> {
    route: &'r Route<T>,
    parameters: SmallVec<&'p str, 4>,
}

impl<'r, 'p, T> Match<'r, 'p, T> {
    pub(crate) const fn new(route: &'r Route<T>, parameters: SmallVec<&'p str, 4>) -> Self {
        Self { route, parameters }
    }

    /// A reference to the data associated with the matched template.
    #[must_use]
    pub const fn data(&self) -> &'r T {
        &self.route.data
    }

    /// The matched template string.
    #[must_use]
    pub const fn template(&self) -> &'r str {
        &self.route.template
    }

    /// The matched parameters as key-value pairs.
    #[must_use]
    pub const fn parameters(&self) -> Parameters<'_, 'r, 'p> {
        Parameters::new(&self.route.names, self.parameters.as_slice())
    }
}

impl<T> Clone for Match<'_, '_, T> {
    fn clone(&self) -> Self {
        Self {
            route: self.route,
            parameters: self.parameters.clone(),
        }
    }
}

impl<T: PartialEq> PartialEq for Match<'_, '_, T> {
    fn eq(&self, other: &Self) -> bool {
        self.data() == other.data()
            && self.template() == other.template()
            && self.parameters() == other.parameters()
    }
}

impl<T: Eq> Eq for Match<'_, '_, T> {}

impl<T: fmt::Debug> fmt::Debug for Match<'_, '_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Match")
            .field("data", self.data())
            .field("template", &self.template())
            .field("parameters", &self.parameters())
            .finish()
    }
}

/// An immutable, optimized router.
#[derive(Clone)]
pub struct Router<T> {
    root: Option<Node<StaticState, T>>,
}

impl<T> Router<T> {
    pub(crate) const fn new(root: Option<Node<StaticState, T>>) -> Self {
        Self { root }
    }

    /// Searches for a matching template in the router.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use wayfind::RouterBuilder;
    ///
    /// let mut builder = RouterBuilder::new();
    /// builder.insert("/users/<id>", 1)?;
    ///
    /// let router = builder.build();
    ///
    /// let search = router.search("/users/123").unwrap();
    /// assert_eq!(search.data(), &1);
    /// assert_eq!(search.template(), "/users/<id>");
    /// assert_eq!(search.parameters(), &[("id", "123")]);
    ///
    /// assert!(router.search("/not/found").is_none());
    /// # Ok::<_, Box<dyn core::error::Error>>(())
    /// ```
    #[must_use]
    pub fn search<'r, 'p>(&'r self, path: &'p str) -> Option<Match<'r, 'p, T>> {
        self.root.as_ref()?.search(path)
    }
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self::new(None)
    }
}

impl<T> fmt::Debug for Router<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Router").finish_non_exhaustive()
    }
}

impl<T> fmt::Display for Router<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(root) = &self.root {
            write!(f, "{root}")?;
        }

        Ok(())
    }
}
