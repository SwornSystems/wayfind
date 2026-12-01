use alloc::boxed::Box;
use core::fmt;

/// Matched parameters as key-value pairs.
#[derive(Clone, Copy)]
pub struct Parameters<'a, 'r, 'p> {
    names: &'r [Box<str>],
    values: &'a [&'p str],
}

impl<'a, 'r, 'p> Parameters<'a, 'r, 'p> {
    pub(crate) const fn new(names: &'r [Box<str>], values: &'a [&'p str]) -> Self {
        Self { names, values }
    }

    /// Returns the number of matched parameters.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if there are no matched parameters.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns the value of the parameter with the given name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&'p str> {
        self.iter()
            .find_map(|(key, value)| (key == name).then_some(value))
    }

    /// Returns an iterator over the matched pairs.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&'r str, &'p str)> + use<'a, 'r, 'p> {
        self.names
            .iter()
            .zip(self.values.iter())
            .map(|(name, &value)| (&**name, value))
    }
}

impl fmt::Debug for Parameters<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl PartialEq for Parameters<'_, '_, '_> {
    fn eq(&self, other: &Self) -> bool {
        self.values.len() == other.values.len() && self.iter().eq(other.iter())
    }
}

impl Eq for Parameters<'_, '_, '_> {}

impl PartialEq<[(&str, &str)]> for Parameters<'_, '_, '_> {
    fn eq(&self, other: &[(&str, &str)]) -> bool {
        self.values.len() == other.len() && self.iter().eq(other.iter().copied())
    }
}

impl PartialEq<&[(&str, &str)]> for Parameters<'_, '_, '_> {
    fn eq(&self, other: &&[(&str, &str)]) -> bool {
        self.eq(*other)
    }
}

impl<const N: usize> PartialEq<[(&str, &str); N]> for Parameters<'_, '_, '_> {
    fn eq(&self, other: &[(&str, &str); N]) -> bool {
        self.eq(other.as_slice())
    }
}

impl<const N: usize> PartialEq<&[(&str, &str); N]> for Parameters<'_, '_, '_> {
    fn eq(&self, other: &&[(&str, &str); N]) -> bool {
        self.eq(other.as_slice())
    }
}
