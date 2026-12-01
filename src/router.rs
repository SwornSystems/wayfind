use core::fmt;

use crate::collections::SmallVec;
use crate::node::Node;
use crate::state::StaticState;

/// Stores data from a successful router match.
#[derive(Debug)]
pub struct Match<'r, 'p, T> {
    data: &'r T,
    template: &'r str,
    parameters: SmallVec<&'p str, 4>,
}

impl<'r, 'p, T> Match<'r, 'p, T> {
    /// A reference to the data associated with the matched template.
    #[must_use]
    pub const fn data(&self) -> &'r T {
        self.data
    }

    /// The matched template string.
    #[must_use]
    pub const fn template(&self) -> &'r str {
        self.template
    }

    /// The matched parameter values, in template order.
    #[must_use]
    pub fn parameters(&self) -> &[&'p str] {
        self.parameters.as_slice()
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
    /// assert_eq!(search.parameters(), &["123"]);
    ///
    /// assert!(router.search("/not/found").is_none());
    /// # Ok::<_, Box<dyn core::error::Error>>(())
    /// ```
    #[must_use]
    pub fn search<'r, 'p>(&'r self, path: &'p str) -> Option<Match<'r, 'p, T>> {
        let (route, parameters) = self.root.as_ref()?.search(path)?;

        Some(Match {
            data: &route.data,
            template: &route.template,
            parameters,
        })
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
