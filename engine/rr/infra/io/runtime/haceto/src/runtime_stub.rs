//! Deterministic in-memory scheduler + registry (no_std, fixed capacity).

use crate::{scheduler, task};

#[derive(Clone, Copy, Debug)]
pub struct FixedQueueScheduler<const N: usize> {
    queue: [Option<task::TaskId>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> FixedQueueScheduler<N> {
    pub const fn new() -> Self {
        Self {
            queue: [None; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    fn push(&mut self, id: task::TaskId) {
        if self.len == N {
            return;
        }
        self.queue[self.tail] = Some(id);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
    }

    fn pop(&mut self) -> Option<task::TaskId> {
        if self.len == 0 {
            return None;
        }
        let id = self.queue[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        id
    }
}

impl<const N: usize> scheduler::Scheduler for FixedQueueScheduler<N> {
    fn register(&mut self, task: task::TaskId, _priority: task::Priority) {
        self.push(task);
    }

    fn wake(&mut self, _key: scheduler::WakeKey) {
        // No-op for deterministic stub.
    }

    fn next(&mut self) -> Option<task::TaskId> {
        self.pop()
    }

    fn tick(&mut self, _now: scheduler::Tick) {
        // Deterministic tick: no time-based priority.
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FixedTaskRegistry<const N: usize> {
    slots: [Option<task::Task>; N],
    next_id: u64,
}

impl<const N: usize> FixedTaskRegistry<N> {
    pub const fn new() -> Self {
        Self {
            slots: [None; N],
            next_id: 0,
        }
    }

    fn index(&self, id: task::TaskId) -> usize {
        (id.0 as usize) % N
    }
}

impl<const N: usize> task::TaskRegistry for FixedTaskRegistry<N> {
    fn register(&mut self, spec: task::TaskSpec) -> task::TaskId {
        self.next_id = self.next_id.wrapping_add(1);
        let id = task::TaskId(self.next_id);
        let idx = self.index(id);
        self.slots[idx] = Some(task::Task {
            id,
            aid: spec.aid,
            dim_snapshot: spec.dim_snapshot,
            authority_scope: spec.authority_scope,
            energy_budget: spec.energy_budget,
            state: task::TaskState::Created,
            priority: spec.priority,
            weight: spec.weight,
        });
        id
    }

    fn state(&self, id: task::TaskId) -> task::TaskState {
        let idx = self.index(id);
        self.slots[idx]
            .map(|t| t.state)
            .unwrap_or(task::TaskState::Created)
    }

    fn set_state(&mut self, id: task::TaskId, state: task::TaskState) {
        let idx = self.index(id);
        if let Some(mut t) = self.slots[idx] {
            if t.id == id {
                t.state = state;
                self.slots[idx] = Some(t);
            }
        }
    }
}
