//! Integration tests for rr-core
//! Run: cargo test --features std_stub
#[cfg(all(test, feature = "crh_e2e"))]
mod crh_e2e_test;
#[cfg(test)]
mod trust_seal_tests;
