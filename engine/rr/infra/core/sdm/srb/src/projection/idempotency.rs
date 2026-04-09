//! Projection idempotency helpers.

use crate::core::Bytes32;

pub trait IdempotencyStore {
    fn exists(&self, projection_id: &Bytes32) -> bool;
    fn insert(&mut self, projection_id: Bytes32);
}

/// Fixed-buffer idempotency store (no alloc).
///
/// - FIFO replacement
/// - Deterministic
/// - O(n) lookup
pub struct FixedIdStore<const N: usize> {
    ids: [Bytes32; N],
    len: usize,
    cursor: usize,
}

impl<const N: usize> FixedIdStore<N> {
    pub const fn new() -> Self {
        Self {
            ids: [[0u8; 32]; N],
            len: 0,
            cursor: 0,
        }
    }
}

impl<const N: usize> IdempotencyStore for FixedIdStore<N> {
    fn exists(&self, projection_id: &Bytes32) -> bool {
        let mut i = 0;
        while i < self.len {
            if &self.ids[i] == projection_id {
                return true;
            }
            i += 1;
        }
        false
    }

    fn insert(&mut self, projection_id: Bytes32) {
        if self.exists(&projection_id) {
            return;
        }

        if N == 0 {
            return;
        }

        if self.len < N {
            self.ids[self.len] = projection_id;
            self.len += 1;
            return;
        }

        self.ids[self.cursor] = projection_id;
        self.cursor = (self.cursor + 1) % N;
    }
}
