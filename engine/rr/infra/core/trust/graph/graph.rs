use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::{TrustEdge, TrustNode};

#[derive(Default, Debug)]
pub struct TrustGraph {
    pub nodes: BTreeMap<String, TrustNode>,
    pub edges: Vec<TrustEdge>,
}
