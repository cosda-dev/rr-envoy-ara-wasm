//! reality_clock.rs — T41: RealityClock trait + BudgetCounter
//! Strategy: Instruction counting (no hardware clock dependency).
//! FIX: Temporary IPO pass-through — RealityClock returns 0 (mock).
//! ERA5: Replace with monotonic clock abstraction in P4 (hardware target).

// ── RealityClock trait (ERA5 stub) ───────────────────────────────────
/// Monotonic clock abstraction — no_std compatible.
/// // FIX: Temporary IPO pass-through — returns 0 until hardware bound.
pub trait RealityClock {
    /// Current logical tick (instruction count or hardware ns).
    fn now_ticks(&self) -> u64;
}

/// MockClock — always returns 0. ERA5 IPO PASS stub.
/// // FIX: Temporary IPO pass-through — replace with platform clock in P4.
pub struct MockClock;

impl RealityClock for MockClock {
    #[inline]
    fn now_ticks(&self) -> u64 { 0 }
}

// ── BudgetCounter — Instruction counting model ───────────────────────
/// T41: Each hook step() decrements 1 unit from remaining budget.
/// When remaining == 0 → caller must return Abort(ResourceExceeded).
pub struct BudgetCounter {
    pub initial:   u32,
    pub remaining: u32,
}

impl BudgetCounter {
    pub const UNLIMITED: Self = Self { initial: u32::MAX, remaining: u32::MAX };

    pub fn new(budget_steps: u32) -> Self {
        Self { initial: budget_steps, remaining: budget_steps }
    }

    /// Decrement 1 step. Returns false if budget exhausted.
    #[inline]
    pub fn step(&mut self) -> bool {
        if self.remaining == 0 { return false; }
        self.remaining -= 1;
        self.remaining > 0
    }

    #[inline]
    pub fn is_exhausted(&self) -> bool { self.remaining == 0 }

    #[inline]
    pub fn used(&self) -> u32 { self.initial.saturating_sub(self.remaining) }
}

// ── ResourceExceeded violation code ─────────────────────────────────
pub const VIOLATION_RESOURCE_EXCEEDED: u32 = 429;