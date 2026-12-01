use alloc::vec;
use alloc::vec::Vec;

/// An array with inline storage.
#[derive(Clone, Debug)]
pub(crate) enum SmallVec<T, const N: usize> {
    Empty,
    Inline([T; N], usize),
    Heap(Vec<T>),
}

impl<T: Copy, const N: usize> SmallVec<T, N> {
    pub(crate) const fn new() -> Self {
        Self::Empty
    }

    pub(crate) fn push(&mut self, item: T) {
        if N > 0 && matches!(self, Self::Empty) {
            *self = Self::Inline([item; N], 1);
            return;
        }

        if let Self::Inline(items, length) = self
            && let Some(slot) = items.get_mut(*length)
        {
            *slot = item;
            *length += 1;
            return;
        }

        self.push_grow(item);
    }

    #[cold]
    fn push_grow(&mut self, item: T) {
        match self {
            Self::Empty => *self = Self::Heap(vec![item]),
            Self::Inline(items, _) => {
                let mut spilled = Vec::with_capacity(N * 2);
                spilled.extend_from_slice(items);
                spilled.push(item);
                *self = Self::Heap(spilled);
            },
            Self::Heap(items) => items.push(item),
        }
    }

    pub(crate) fn pop(&mut self) -> Option<T> {
        match self {
            Self::Empty => None,
            Self::Inline(items, length) => {
                *length = length.checked_sub(1)?;
                items.get(*length).copied()
            },
            Self::Heap(items) => items.pop(),
        }
    }

    pub(crate) const fn as_slice(&self) -> &[T] {
        match self {
            Self::Empty => &[],
            Self::Inline(items, length) => match items.split_at_checked(*length) {
                Some((head, _)) => head,
                None => &[],
            },
            Self::Heap(items) => items.as_slice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use similar_asserts::assert_eq;

    use super::*;

    #[test]
    fn empty() {
        let mut vec: SmallVec<u32, 2> = SmallVec::new();

        assert_eq!(vec.pop(), None);
        assert_eq!(vec.as_slice(), &[]);
    }

    #[test]
    fn inline() {
        let mut vec: SmallVec<u32, 2> = SmallVec::new();
        vec.push(1);
        vec.push(2);

        assert_eq!(vec.as_slice(), &[1, 2]);

        assert_eq!(vec.pop(), Some(2));
        assert_eq!(vec.pop(), Some(1));
        assert_eq!(vec.pop(), None);
        assert_eq!(vec.as_slice(), &[]);
    }

    #[test]
    fn heap() {
        let mut vec: SmallVec<u32, 2> = SmallVec::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);

        assert_eq!(vec.as_slice(), &[1, 2, 3]);

        vec.push(4);
        assert_eq!(vec.pop(), Some(4));
    }

    #[test]
    fn zero() {
        let mut vec: SmallVec<u32, 0> = SmallVec::new();
        vec.push(1);

        assert_eq!(vec.as_slice(), &[1]);
    }
}
