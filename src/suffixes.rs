use crate::node::Node;

/// Pre-computed byte-scanning strategy.
#[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
pub(crate) enum Suffixes {
    #[default]
    Empty,

    One {
        byte: u8,
        offset: u16,
    },

    Two {
        first: u8,
        second: u8,
    },

    Three {
        first: u8,
        second: u8,
        third: u8,
    },

    Many,
}

impl Suffixes {
    /// Decide on the scanning strategy.
    pub(crate) fn compute<S, T>(node: &Node<S, T>) -> Self {
        match node.static_children.as_ref() {
            [] => Self::Empty,
            [child] => {
                let bytes = child.state.prefix.as_bytes();
                let target = bytes
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|&(_, &byte)| byte != b'/')
                    .or_else(|| bytes.iter().enumerate().next_back());

                match target {
                    Some((index, &byte)) => match u16::try_from(index) {
                        Ok(offset) => Self::One { byte, offset },
                        Err(_) => Self::One {
                            byte: child.state.first,
                            offset: 0,
                        },
                    },
                    None => Self::Empty,
                }
            },
            [first, second] => Self::Two {
                first: first.state.first,
                second: second.state.first,
            },
            [first, second, third] => Self::Three {
                first: first.state.first,
                second: second.state.first,
                third: third.state.first,
            },
            [_, _, _, _, ..] => Self::Many,
        }
    }

    /// Scans for matching static children.
    #[inline(never)]
    pub(crate) fn search<R>(
        self,
        remaining: &[u8],
        end: usize,
        mut visitor: impl FnMut(usize) -> Option<R>,
    ) -> Option<R> {
        match self {
            Self::Empty => None,
            Self::One { byte, offset } => {
                let offset = usize::from(offset);
                let high = (end + offset).min(remaining.len());

                let window = remaining.get(1 + offset..high)?;
                memchr::memchr_iter(byte, window).find_map(|found| visitor(1 + found))
            },
            Self::Two { first, second } => {
                let window = remaining.get(1..end)?;
                memchr::memchr2_iter(first, second, window).find_map(|found| visitor(1 + found))
            },
            Self::Three {
                first,
                second,
                third,
            } => {
                let window = remaining.get(1..end)?;
                memchr::memchr3_iter(first, second, third, window)
                    .find_map(|found| visitor(1 + found))
            },
            Self::Many => (1..end).find_map(visitor),
        }
    }
}
