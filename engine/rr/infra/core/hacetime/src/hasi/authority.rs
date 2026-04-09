//! Authority query surface for HASI.

pub trait AuthorityQuery {
    fn authority_query(&self, index: usize) -> f32;
}
