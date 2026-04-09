//! Atomic cancellation token.

use core::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug)]
pub struct CancelToken {
    cancelled: AtomicBool,
}

impl CancelToken {
    pub const fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    pub fn handle(&self) -> CancelHandle<'_> {
        CancelHandle { token: self }
    }
}

pub struct CancelHandle<'a> {
    token: &'a CancelToken,
}

impl<'a> CancelHandle<'a> {
    pub fn cancel(&self) {
        self.token.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }
}
