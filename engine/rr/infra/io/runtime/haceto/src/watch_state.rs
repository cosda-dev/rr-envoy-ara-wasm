//! Single-producer watch channel (state broadcast hub).

use core::cell::Cell;
use core::sync::atomic::{AtomicU64, Ordering};

pub struct WatchState<T: Copy> {
    value: Cell<T>,
    version: AtomicU64,
}

impl<T: Copy> WatchState<T> {
    pub const fn new(initial: T) -> Self {
        Self {
            value: Cell::new(initial),
            version: AtomicU64::new(0),
        }
    }

    pub fn split(&self) -> (WatchSender<'_, T>, WatchReceiver<'_, T>) {
        (
            WatchSender { state: self },
            WatchReceiver {
                state: self,
                seen: self.version.load(Ordering::Acquire),
            },
        )
    }

    pub fn sender(&self) -> WatchSender<'_, T> {
        WatchSender { state: self }
    }

    pub fn receiver(&self) -> WatchReceiver<'_, T> {
        WatchReceiver {
            state: self,
            seen: self.version.load(Ordering::Acquire),
        }
    }
}

pub struct WatchSender<'a, T: Copy> {
    state: &'a WatchState<T>,
}

impl<'a, T: Copy> WatchSender<'a, T> {
    /// Publish a new state (single-producer contract).
    pub fn publish(&self, value: T) -> u64 {
        self.state.value.set(value);
        self.state.version.fetch_add(1, Ordering::Release) + 1
    }
}

pub struct WatchReceiver<'a, T: Copy> {
    state: &'a WatchState<T>,
    seen: u64,
}

impl<'a, T: Copy> WatchReceiver<'a, T> {
    /// Returns Some(value) when state changed since last observe.
    pub fn borrow_if_changed(&mut self) -> Option<T> {
        let current = self.state.version.load(Ordering::Acquire);
        if current == self.seen {
            return None;
        }
        self.seen = current;
        Some(self.state.value.get())
    }

    pub fn borrow(&self) -> T {
        self.state.value.get()
    }
}
