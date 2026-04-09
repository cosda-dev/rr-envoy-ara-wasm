//! Dedicated blocking pool (bounded queue).

use crate::task::TaskId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockingKind {
    Io,
    Cpu,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockingTask {
    pub id: TaskId,
    pub kind: BlockingKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockingError {
    Full,
}

pub trait BlockingPool {
    fn submit(&mut self, task: BlockingTask) -> Result<(), BlockingError>;
    fn pop(&mut self) -> Option<BlockingTask>;
    fn len(&self) -> usize;
    fn capacity(&self) -> usize;
}

/// Dedicated blocking pool (fixed capacity, no alloc).
#[derive(Clone, Copy, Debug)]
pub struct DedicatedBlockingPool<const N: usize> {
    queue: [Option<BlockingTask>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> DedicatedBlockingPool<N> {
    pub const fn new() -> Self {
        Self {
            queue: [None; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }
}

impl<const N: usize> BlockingPool for DedicatedBlockingPool<N> {
    fn submit(&mut self, task: BlockingTask) -> Result<(), BlockingError> {
        if self.len == N {
            return Err(BlockingError::Full);
        }
        self.queue[self.tail] = Some(task);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        Ok(())
    }

    fn pop(&mut self) -> Option<BlockingTask> {
        if self.len == 0 {
            return None;
        }
        let task = self.queue[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        task
    }

    fn len(&self) -> usize {
        self.len
    }

    fn capacity(&self) -> usize {
        N
    }
}
