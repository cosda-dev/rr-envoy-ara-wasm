//! RAC bridge surface for HASI.

use alloc::vec::Vec;

pub trait RacBridge {
    fn rac_emit(&self, req: &[u8]) -> Vec<u8>;
}
