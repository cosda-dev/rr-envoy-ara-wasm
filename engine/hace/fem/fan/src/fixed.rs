pub const FP_SHIFT: u32 = 32;
pub const FP_ONE: u64 = 1u64 << FP_SHIFT;

#[inline]
pub fn fp_div(a: u64, b: u64) -> u64 {
    if b == 0 {
        return 0;
    }
    (((a as u128) << FP_SHIFT) / b as u128) as u64
}

#[inline]
pub fn fp_mul(a: u64, b: u64) -> u64 {
    (((a as u128) * (b as u128)) >> FP_SHIFT) as u64
}
