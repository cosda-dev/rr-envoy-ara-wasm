//! Task lifecycle events (bounded log).

use crate::task::{TaskId, TaskState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskLifecycleEventKind {
    Registered,
    StateChanged,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskLifecycleEvent {
    pub id: TaskId,
    pub kind: TaskLifecycleEventKind,
    pub state: TaskState,
}

#[derive(Clone, Copy, Debug)]
pub struct LifecycleLog<const N: usize> {
    buf: [Option<TaskLifecycleEvent>; N],
    head: usize,
    len: usize,
}

impl<const N: usize> LifecycleLog<N> {
    pub const fn new() -> Self {
        Self {
            buf: [None; N],
            head: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, event: TaskLifecycleEvent) {
        if N == 0 {
            return;
        }
        let idx = (self.head + self.len) % N;
        self.buf[idx] = Some(event);
        if self.len < N {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % N;
        }
    }

    pub fn pop(&mut self) -> Option<TaskLifecycleEvent> {
        if self.len == 0 {
            return None;
        }
        let ev = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        ev
    }

    pub fn len(&self) -> usize {
        self.len
    }
}
