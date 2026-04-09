//! Structured task tree (deny orphan tasks).

use crate::lifecycle::{LifecycleLog, TaskLifecycleEvent, TaskLifecycleEventKind};
use crate::task::{TaskId, TaskState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskTreeError {
    Full,
    OrphanTask,
    MissingTask,
    DuplicateTask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskNode {
    pub id: TaskId,
    pub parent: Option<TaskId>,
    pub state: TaskState,
}

pub struct TaskTree<const N: usize, const L: usize> {
    nodes: [Option<TaskNode>; N],
    next_id: u64,
    log: LifecycleLog<L>,
}

impl<const N: usize, const L: usize> TaskTree<N, L> {
    pub const fn new() -> Self {
        Self {
            nodes: [None; N],
            next_id: 0,
            log: LifecycleLog::new(),
        }
    }

    pub fn log_mut(&mut self) -> &mut LifecycleLog<L> {
        &mut self.log
    }

    pub fn pop_event(&mut self) -> Option<TaskLifecycleEvent> {
        self.log.pop()
    }

    pub fn register(&mut self, parent: Option<TaskId>) -> Result<TaskId, TaskTreeError> {
        self.next_id = self.next_id.wrapping_add(1);
        let id = TaskId(self.next_id);
        self.attach(id, parent)?;
        Ok(id)
    }

    pub fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), TaskTreeError> {
        if self.find(id).is_some() {
            return Err(TaskTreeError::DuplicateTask);
        }
        if let Some(pid) = parent {
            if self.find(pid).is_none() {
                return Err(TaskTreeError::OrphanTask);
            }
        }

        let slot = self.find_free().ok_or(TaskTreeError::Full)?;
        let node = TaskNode {
            id,
            parent,
            state: TaskState::Created,
        };
        self.nodes[slot] = Some(node);
        if id.0 > self.next_id {
            self.next_id = id.0;
        }
        self.log.push(TaskLifecycleEvent {
            id,
            kind: TaskLifecycleEventKind::Registered,
            state: TaskState::Created,
        });
        Ok(())
    }

    pub fn set_state(&mut self, id: TaskId, state: TaskState) -> Result<(), TaskTreeError> {
        let idx = self.find_index(id).ok_or(TaskTreeError::MissingTask)?;
        if let Some(mut node) = self.nodes[idx] {
            node.state = state;
            self.nodes[idx] = Some(node);
        }
        self.log.push(TaskLifecycleEvent {
            id,
            kind: TaskLifecycleEventKind::StateChanged,
            state,
        });
        Ok(())
    }

    pub fn cancel_subtree(&mut self, id: TaskId) -> Result<usize, TaskTreeError> {
        if self.find(id).is_none() {
            return Err(TaskTreeError::MissingTask);
        }
        let mut stack: [Option<TaskId>; N] = [None; N];
        let mut sp = 0usize;
        stack[sp] = Some(id);
        sp += 1;

        let mut cancelled = 0usize;
        while sp > 0 {
            sp -= 1;
            let current = stack[sp].take().unwrap_or(TaskId(0));
            if let Some(idx) = self.find_index(current) {
                if let Some(mut node) = self.nodes[idx] {
                    node.state = TaskState::Terminated;
                    self.nodes[idx] = Some(node);
                    self.log.push(TaskLifecycleEvent {
                        id: current,
                        kind: TaskLifecycleEventKind::Cancelled,
                        state: TaskState::Terminated,
                    });
                    cancelled += 1;
                }
            }

            // push children
            for child in self.children_of(current).iter().flatten() {
                if sp < N {
                    stack[sp] = Some(*child);
                    sp += 1;
                }
            }
        }
        Ok(cancelled)
    }

    pub fn find(&self, id: TaskId) -> Option<TaskNode> {
        self.find_index(id).and_then(|idx| self.nodes[idx])
    }

    fn find_index(&self, id: TaskId) -> Option<usize> {
        self.nodes
            .iter()
            .position(|n| n.map(|v| v.id) == Some(id))
    }

    fn find_free(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.is_none())
    }

    fn children_of(&self, parent: TaskId) -> [Option<TaskId>; N] {
        let mut out: [Option<TaskId>; N] = [None; N];
        let mut idx = 0usize;
        for node in self.nodes.iter().flatten() {
            if node.parent == Some(parent) {
                if idx < N {
                    out[idx] = Some(node.id);
                    idx += 1;
                }
            }
        }
        out
    }
}

pub trait TaskTreeOps {
    fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), TaskTreeError>;
    fn set_state(&mut self, id: TaskId, state: TaskState) -> Result<(), TaskTreeError>;
    fn cancel_subtree(&mut self, id: TaskId) -> Result<usize, TaskTreeError>;
    fn pop_event(&mut self) -> Option<TaskLifecycleEvent>;
    fn parent_of(&self, id: TaskId) -> Option<TaskId>;
}

impl<const N: usize, const L: usize> TaskTreeOps for TaskTree<N, L> {
    fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), TaskTreeError> {
        self.attach(id, parent)
    }

    fn set_state(&mut self, id: TaskId, state: TaskState) -> Result<(), TaskTreeError> {
        self.set_state(id, state)
    }

    fn cancel_subtree(&mut self, id: TaskId) -> Result<usize, TaskTreeError> {
        self.cancel_subtree(id)
    }

    fn pop_event(&mut self) -> Option<TaskLifecycleEvent> {
        self.pop_event()
    }

    fn parent_of(&self, id: TaskId) -> Option<TaskId> {
        self.find(id).and_then(|n| n.parent)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NoopTaskTree;

impl NoopTaskTree {
    pub const fn new() -> Self {
        Self
    }
}

impl TaskTreeOps for NoopTaskTree {
    fn attach(&mut self, _id: TaskId, _parent: Option<TaskId>) -> Result<(), TaskTreeError> {
        Ok(())
    }

    fn set_state(&mut self, _id: TaskId, _state: TaskState) -> Result<(), TaskTreeError> {
        Ok(())
    }

    fn cancel_subtree(&mut self, _id: TaskId) -> Result<usize, TaskTreeError> {
        Ok(0)
    }

    fn pop_event(&mut self) -> Option<TaskLifecycleEvent> {
        None
    }

    fn parent_of(&self, _id: TaskId) -> Option<TaskId> {
        None
    }
}
