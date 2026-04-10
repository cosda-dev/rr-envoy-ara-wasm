use crate::fixed::{fp_div, fp_mul, FP_ONE};
use crate::types::{Policy, Provider};

#[inline]
pub fn normalize(value: u64, max: u64) -> u64 {
    fp_div(value, max)
}

#[inline]
pub fn score(p: &Provider, policy: &Policy) -> u128 {
    let lat = normalize(p.latency, policy.max_latency);
    let fee = normalize(p.fee, policy.max_fee);
    let inv_rel = FP_ONE.saturating_sub(p.reliability);

    let s_lat = fp_mul(policy.w_latency, lat);
    let s_fee = fp_mul(policy.w_fee, fee);
    let s_rel = fp_mul(policy.w_reliability, inv_rel);

    (s_lat as u128) + (s_fee as u128) + (s_rel as u128)
}
