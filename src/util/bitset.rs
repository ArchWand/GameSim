#[derive(Clone, Copy)]
pub struct BitSet<const N: usize> {
    data: [u64; N],
}

impl<const N: usize> BitSet<N> {
    pub const fn new() -> Self {
        Self { data: [0; N] }
    }

    pub fn insert(&mut self, value: usize) {
        self.data[value / 64] |= 1u64 << (value % 64);
    }

    pub fn remove(&mut self, value: usize) {
        self.data[value / 64] &= !(1u64 << (value % 64));
    }

    pub fn contains(&self, value: usize) -> bool {
        self.data[value / 64] & (1u64 << (value % 64)) != 0
    }
}
