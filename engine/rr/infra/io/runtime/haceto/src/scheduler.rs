//! Scheduler constraints: deterministic wake + no priority inversion.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WakeKey(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AscWeight(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tick(pub u64);

pub trait Scheduler {
    fn register(&mut self, task: super::task::TaskId, priority: super::task::Priority);
    fn wake(&mut self, key: WakeKey);
    fn next(&mut self) -> Option<super::task::TaskId>;
    fn tick(&mut self, now: Tick);
}

/// Authority-aware scheduler (weighted round-robin).
pub trait AuthorityScheduler: Scheduler {
    fn register_weighted(
        &mut self,
        task: super::task::TaskId,
        priority: super::task::Priority,
        weight: AscWeight,
    );
}

/// Deterministic weighted round-robin scheduler (fixed capacity, no alloc).
#[derive(Clone, Copy, Debug)]
pub struct WeightRoundRobinScheduler<const N: usize> {
    queue: [Option<super::task::TaskId>; N],
    weights: [AscWeight; N],
    credits: [u32; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> WeightRoundRobinScheduler<N> {
    pub const fn new() -> Self {
        Self {
            queue: [None; N],
            weights: [AscWeight(0); N],
            credits: [0; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    fn push(&mut self, id: super::task::TaskId, weight: AscWeight) {
        if self.len == N {
            return;
        }
        self.queue[self.tail] = Some(id);
        self.weights[self.tail] = weight;
        self.credits[self.tail] = weight.0.max(1);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
    }

    fn pop(&mut self) -> Option<super::task::TaskId> {
        if self.len == 0 {
            return None;
        }

        for _ in 0..self.len {
            if let Some(id) = self.queue[self.head] {
                if self.credits[self.head] > 0 {
                    self.credits[self.head] -= 1;
                    let out = Some(id);
                    self.head = (self.head + 1) % N;
                    return out;
                }
                // Reset credit when exhausted.
                self.credits[self.head] = self.weights[self.head].0.max(1);
            }
            self.head = (self.head + 1) % N;
        }
        None
    }
}

impl<const N: usize> Scheduler for WeightRoundRobinScheduler<N> {
    fn register(&mut self, task: super::task::TaskId, priority: super::task::Priority) {
        let weight = match priority {
            super::task::Priority::Low => AscWeight(1),
            super::task::Priority::Normal => AscWeight(2),
            super::task::Priority::High => AscWeight(3),
        };
        self.push(task, weight);
    }

    fn wake(&mut self, _key: WakeKey) {}

    fn next(&mut self) -> Option<super::task::TaskId> {
        self.pop()
    }

    fn tick(&mut self, _now: Tick) {}
}

impl<const N: usize> AuthorityScheduler for WeightRoundRobinScheduler<N> {
    fn register_weighted(
        &mut self,
        task: super::task::TaskId,
        priority: super::task::Priority,
        weight: AscWeight,
    ) {
        let effective = AscWeight(weight.0.max(priority_to_weight(priority).0));
        self.push(task, effective);
    }
}

const fn priority_to_weight(priority: super::task::Priority) -> AscWeight {
    match priority {
        super::task::Priority::Low => AscWeight(1),
        super::task::Priority::Normal => AscWeight(2),
        super::task::Priority::High => AscWeight(3),
    }
}
