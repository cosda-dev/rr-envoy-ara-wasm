//! Deterministic runtime loop stub (tick-based).

use crate::{rng::LcgRng, scheduler, task};
use crate::cancel_graph::{CancelGraphError, CancelGraphOps, NoopCancelGraph};
use crate::task_tree::{NoopTaskTree, TaskTreeError, TaskTreeOps};

pub struct RuntimeLoop<S, R, T = NoopTaskTree, C = NoopCancelGraph> {
    scheduler: S,
    registry: R,
    tick: scheduler::Tick,
    rng: LcgRng,
    tree: T,
    cancel: C,
}

impl<S, R> RuntimeLoop<S, R, NoopTaskTree, NoopCancelGraph>
where
    S: scheduler::Scheduler,
    R: task::TaskRegistry,
{
    pub const fn new(scheduler: S, registry: R) -> Self {
        Self {
            scheduler,
            registry,
            tick: scheduler::Tick(0),
            rng: LcgRng::new(0),
            tree: NoopTaskTree::new(),
            cancel: NoopCancelGraph::new(),
        }
    }

    pub const fn new_with_seed(scheduler: S, registry: R, seed: u64) -> Self {
        Self {
            scheduler,
            registry,
            tick: scheduler::Tick(0),
            rng: LcgRng::new(seed),
            tree: NoopTaskTree::new(),
            cancel: NoopCancelGraph::new(),
        }
    }
}

impl<S, R, T, C> RuntimeLoop<S, R, T, C>
where
    S: scheduler::Scheduler,
    R: task::TaskRegistry,
    T: TaskTreeOps,
    C: CancelGraphOps,
{
    pub fn new_with_tree(scheduler: S, registry: R, tree: T) -> Self
    where
        C: Default,
    {
        Self {
            scheduler,
            registry,
            tick: scheduler::Tick(0),
            rng: LcgRng::new(0),
            tree,
            cancel: C::default(),
        }
    }

    pub fn new_with_seed_and_tree(scheduler: S, registry: R, tree: T, seed: u64) -> Self
    where
        C: Default,
    {
        Self {
            scheduler,
            registry,
            tick: scheduler::Tick(0),
            rng: LcgRng::new(seed),
            tree,
            cancel: C::default(),
        }
    }

    pub fn new_with_tree_and_cancel(
        scheduler: S,
        registry: R,
        tree: T,
        cancel: C,
    ) -> Self {
        Self {
            scheduler,
            registry,
            tick: scheduler::Tick(0),
            rng: LcgRng::new(0),
            tree,
            cancel,
        }
    }

    pub fn tick(&self) -> scheduler::Tick {
        self.tick
    }

    pub fn next_rng(&mut self) -> u64 {
        self.rng.next_u64()
    }

    pub fn scheduler_mut(&mut self) -> &mut S {
        &mut self.scheduler
    }

    pub fn registry_mut(&mut self) -> &mut R {
        &mut self.registry
    }

    pub fn tree_mut(&mut self) -> &mut T {
        &mut self.tree
    }

    pub fn tree_ref(&self) -> &T {
        &self.tree
    }

    pub fn cancel_mut(&mut self) -> &mut C {
        &mut self.cancel
    }

    pub fn cancel_ref(&self) -> &C {
        &self.cancel
    }

    pub fn register_task(
        &mut self,
        spec: task::TaskSpec,
        parent: Option<task::TaskId>,
    ) -> Result<task::TaskId, TaskTreeError> {
        let id = self.registry.register(spec);
        if let Err(err) = self.tree.attach(id, parent) {
            self.registry.set_state(id, task::TaskState::Terminated);
            return Err(err);
        }
        if let Err(err) = self.cancel.attach(id, parent) {
            let mapped = match err {
                CancelGraphError::OrphanDetected => TaskTreeError::OrphanTask,
                CancelGraphError::Duplicate => TaskTreeError::DuplicateTask,
                CancelGraphError::Missing => TaskTreeError::MissingTask,
                CancelGraphError::Full | CancelGraphError::Capacity => TaskTreeError::Full,
            };
            self.registry.set_state(id, task::TaskState::Terminated);
            return Err(mapped);
        }
        if self
            .cancel
            .register_runtime(id, spec.weight.0)
            .is_err()
        {
            self.registry.set_state(id, task::TaskState::Terminated);
            return Err(TaskTreeError::Full);
        }
        self.registry.set_state(id, task::TaskState::Ready);
        let _ = self.tree.set_state(id, task::TaskState::Ready);
        Ok(id)
    }

    /// Deterministic step: advances tick and executes at most one task.
    pub fn step(&mut self) -> Option<task::TaskId> {
        self.tick = scheduler::Tick(self.tick.0.wrapping_add(1));
        self.scheduler.tick(self.tick);

        let next = self.scheduler.next()?;
        let _ = self.tree.set_state(next, task::TaskState::Running);
        self.registry.set_state(next, task::TaskState::Running);
        // Stub execution: immediate completion.
        self.registry.set_state(next, task::TaskState::Completed);
        let _ = self.tree.set_state(next, task::TaskState::Completed);
        Some(next)
    }

    pub fn step_with_cancel(&mut self, root: task::TaskId) -> Option<task::TaskId> {
        loop {
            match self.step_with_cancel_event(root)? {
                StepEvent::Executed(id) => return Some(id),
                StepEvent::Cancelled(_) => continue,
            }
        }
    }

    pub fn step_with_cancel_event(&mut self, root: task::TaskId) -> Option<StepEvent> {
        self.tick = scheduler::Tick(self.tick.0.wrapping_add(1));
        self.scheduler.tick(self.tick);

        if let Err(err) = self.cancel.tick(root) {
            match err {
                CancelGraphError::OrphanDetected => {
                    panic!("HACETO_ORPHAN_TASK_DETECTED");
                }
                _ => {
                    panic!("HACETO_CANCEL_GRAPH_ERROR");
                }
            }
        }

        let mut next = self.cancel.schedule_next();
        if next.is_none() {
            next = self.scheduler.next();
        }
        while let Some(id) = next {
            if self.cancel.is_cancelled(id) {
                self.registry.set_state(id, task::TaskState::Terminated);
                let _ = self.tree.set_state(id, task::TaskState::Terminated);
                self.cancel.mark_done(id);
                return Some(StepEvent::Cancelled(id));
            }
            let _ = self.tree.set_state(id, task::TaskState::Running);
            self.registry.set_state(id, task::TaskState::Running);
            self.registry.set_state(id, task::TaskState::Completed);
            let _ = self.tree.set_state(id, task::TaskState::Completed);
            self.cancel.mark_done(id);
            return Some(StepEvent::Executed(id));
        }
        None
    }
}

pub enum StepEvent {
    Executed(task::TaskId),
    Cancelled(task::TaskId),
}
