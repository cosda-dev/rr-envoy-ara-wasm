#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KernelEventId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KernelEvent {
    pub id: KernelEventId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthorizedActionId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthorizedAction {
    pub id: AuthorizedActionId,
}

pub mod reality_clock {
    /// Resource exceeded violation code (IPO stub).
    pub const VIOLATION_RESOURCE_EXCEEDED: u32 = 429;

    /// Budget counter (IPO stub).
    #[derive(Debug, Clone, Copy)]
    pub struct BudgetCounter {
        pub remaining: u32,
    }

    impl BudgetCounter {
        pub fn new(limit: u32) -> Self {
            Self { remaining: limit }
        }

        pub fn tick(&mut self) -> bool {
            if self.remaining == 0 {
                return false;
            }
            self.remaining -= 1;
            true
        }
    }
}
