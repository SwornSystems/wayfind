use alloc::collections::BTreeMap;

/// A map with inline storage.
#[derive(Debug)]
pub(crate) enum SmallMap<K, V, const N: usize> {
    Empty,
    Inline([(K, V); N], usize),
    Heap(BTreeMap<K, V>),
}

impl<K: Copy + Ord, V: Copy, const N: usize> SmallMap<K, V, N> {
    pub(crate) const fn new() -> Self {
        Self::Empty
    }

    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        match self {
            Self::Empty => None,
            Self::Inline(entries, length) => entries
                .get(..*length)
                .unwrap_or(&[])
                .iter()
                .find_map(|(entry, value)| (entry == key).then_some(value)),
            Self::Heap(entries) => entries.get(key),
        }
    }

    pub(crate) fn insert(&mut self, key: K, value: V) {
        if N > 0 && matches!(self, Self::Empty) {
            *self = Self::Inline([(key, value); N], 1);
            return;
        }

        if let Self::Inline(entries, length) = self {
            if let Some((_, existing)) = entries
                .get_mut(..*length)
                .unwrap_or(&mut [])
                .iter_mut()
                .find(|(entry, _)| *entry == key)
            {
                *existing = value;
                return;
            }

            if let Some(slot) = entries.get_mut(*length) {
                *slot = (key, value);
                *length += 1;
                return;
            }
        }

        self.insert_grow(key, value);
    }

    #[cold]
    fn insert_grow(&mut self, key: K, value: V) {
        match self {
            Self::Empty => {
                let mut entries = BTreeMap::new();
                entries.insert(key, value);
                *self = Self::Heap(entries);
            },
            Self::Inline(entries, _) => {
                let mut spilled = BTreeMap::new();
                spilled.extend(*entries);
                spilled.insert(key, value);
                *self = Self::Heap(spilled);
            },
            Self::Heap(entries) => {
                entries.insert(key, value);
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use similar_asserts::assert_eq;

    use super::*;

    #[test]
    fn empty() {
        let map: SmallMap<u32, u32, 2> = SmallMap::new();

        assert_eq!(map.get(&1), None);
    }

    #[test]
    fn inline() {
        let mut map: SmallMap<u32, u32, 2> = SmallMap::new();
        map.insert(1, 10);
        map.insert(2, 20);

        assert_eq!(map.get(&1), Some(&10));
        assert_eq!(map.get(&2), Some(&20));
        assert_eq!(map.get(&3), None);

        map.insert(1, 15);
        assert_eq!(map.get(&1), Some(&15));
        assert_eq!(map.get(&2), Some(&20));
    }

    #[test]
    fn heap() {
        let mut map: SmallMap<u32, u32, 2> = SmallMap::new();
        map.insert(1, 10);
        map.insert(2, 20);
        map.insert(3, 30);

        assert_eq!(map.get(&1), Some(&10));
        assert_eq!(map.get(&2), Some(&20));
        assert_eq!(map.get(&3), Some(&30));

        map.insert(2, 25);
        map.insert(4, 40);
        assert_eq!(map.get(&2), Some(&25));
        assert_eq!(map.get(&4), Some(&40));
    }

    #[test]
    fn zero() {
        let mut map: SmallMap<u32, u32, 0> = SmallMap::new();
        map.insert(1, 10);

        assert_eq!(map.get(&1), Some(&10));
    }
}
