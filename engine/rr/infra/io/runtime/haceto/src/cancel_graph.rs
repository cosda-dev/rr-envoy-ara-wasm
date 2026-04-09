//! Cancel propagation graph (authority + causality + deterministic).

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use heapless::{FnvIndexMap, Vec};

use crate::task::TaskId;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelReason {
    None = 0,
    AuthorityRevoked = 1,
    RuleViolation = 2,
    ParentCancelled = 3,
    DependencyFailed = 4,
    Timeout = 5,
    ResourceExceeded = 6,
    OrphanDetected = 7,
}

#[derive(Debug)]
pub struct CancelSignal {
    flag: AtomicBool,
    reason: AtomicU8,
}

impl CancelSignal {
    pub const fn new() -> Self {
        Self {
            flag: AtomicBool::new(false),
            reason: AtomicU8::new(CancelReason::None as u8),
        }
    }

    #[inline]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }

    #[inline]
    pub fn reason(&self) -> CancelReason {
        match self.reason.load(Ordering::Acquire) {
            1 => CancelReason::AuthorityRevoked,
            2 => CancelReason::RuleViolation,
            3 => CancelReason::ParentCancelled,
            4 => CancelReason::DependencyFailed,
            5 => CancelReason::Timeout,
            6 => CancelReason::ResourceExceeded,
            7 => CancelReason::OrphanDetected,
            _ => CancelReason::None,
        }
    }

    pub fn cancel(&self, reason: CancelReason) -> bool {
        if self
            .flag
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            self.reason.store(reason as u8, Ordering::Release);
            true
        } else {
            false
        }
    }
}

pub struct AuraTaskNode<const C: usize, const D: usize> {
    pub id: TaskId,
    pub parent: Option<TaskId>,
    pub children: Vec<TaskId, C>,
    pub dependencies: Vec<TaskId, D>,
    pub causality_hash: [u8; 32],
    pub cancel: CancelSignal,
}

impl<const C: usize, const D: usize> AuraTaskNode<C, D> {
    pub fn new(id: TaskId, parent: Option<TaskId>) -> Self {
        Self {
            id,
            parent,
            children: Vec::new(),
            dependencies: Vec::new(),
            causality_hash: [0u8; 32],
            cancel: CancelSignal::new(),
        }
    }
}

pub struct TaskRegistry<const N: usize, const C: usize, const D: usize> {
    pub nodes: FnvIndexMap<TaskId, AuraTaskNode<C, D>, N>,
}

impl<const N: usize, const C: usize, const D: usize> TaskRegistry<N, C, D> {
    pub fn new() -> Self {
        Self {
            nodes: FnvIndexMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelGraphError {
    Full,
    Duplicate,
    Missing,
    OrphanDetected,
    Capacity,
}

pub struct CancelGraph<const N: usize, const C: usize, const D: usize> {
    pub registry: TaskRegistry<N, C, D>,
    pub runtime: TaskRuntimeRegistry<N>,
}

impl<const N: usize, const C: usize, const D: usize> CancelGraph<N, C, D> {
    pub fn new() -> Self {
        Self {
            registry: TaskRegistry::new(),
            runtime: TaskRuntimeRegistry::new(),
        }
    }

    pub fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), CancelGraphError> {
        if self.registry.nodes.contains_key(&id) {
            return Err(CancelGraphError::Duplicate);
        }
        if let Some(pid) = parent {
            if !self.registry.nodes.contains_key(&pid) {
                return Err(CancelGraphError::OrphanDetected);
            }
        }
        let node = AuraTaskNode::<C, D>::new(id, parent);
        self.registry
            .nodes
            .insert(id, node)
            .map_err(|_| CancelGraphError::Full)?;

        if let Some(pid) = parent {
            let parent_node = self
                .registry
                .nodes
                .get_mut(&pid)
                .ok_or(CancelGraphError::Missing)?;
            parent_node
                .children
                .push(id)
                .map_err(|_| CancelGraphError::Capacity)?;
        }
        Ok(())
    }

    pub fn spawn_child(
        &mut self,
        parent: TaskId,
        new_id: TaskId,
    ) -> Result<(), CancelGraphError> {
        self.attach(new_id, Some(parent))
    }

    pub fn add_dependency(
        &mut self,
        task: TaskId,
        depends_on: TaskId,
    ) -> Result<(), CancelGraphError> {
        let node = self
            .registry
            .nodes
            .get_mut(&task)
            .ok_or(CancelGraphError::Missing)?;
        node.dependencies
            .push(depends_on)
            .map_err(|_| CancelGraphError::Capacity)?;
        Ok(())
    }

    pub fn cancel_by_authority(&mut self, task: TaskId) {
        cancel_task(&self.registry, task, CancelReason::AuthorityRevoked);
        apply_cancel_decay(&self.registry, &mut self.runtime, task);
    }

    pub fn cancel_with_reason(&mut self, task: TaskId, reason: CancelReason) {
        cancel_task(&self.registry, task, reason);
        apply_cancel_decay(&self.registry, &mut self.runtime, task);
    }

    pub fn is_cancelled(&self, task: TaskId) -> bool {
        self.registry
            .nodes
            .get(&task)
            .map(|n| n.cancel.is_cancelled())
            .unwrap_or(false)
    }

    pub fn cancel_reason(&self, task: TaskId) -> CancelReason {
        self.registry
            .nodes
            .get(&task)
            .map(|n| n.cancel.reason())
            .unwrap_or(CancelReason::None)
    }

    pub fn register_runtime(&mut self, id: TaskId, weight: u32) -> Result<(), CancelGraphError> {
        let runtime = TaskRuntime {
            id,
            weight,
            dynamic_weight: weight.max(1),
            ready: true,
        };
        self.runtime
            .runtime
            .insert(id, runtime)
            .map_err(|_| CancelGraphError::Full)?;
        Ok(())
    }

    pub fn schedule_next(&mut self) -> Option<TaskId> {
        schedule_next(&self.registry, &mut self.runtime)
    }

    pub fn mark_done(&mut self, id: TaskId) {
        if let Some(rt) = self.runtime.runtime.get_mut(&id) {
            rt.ready = false;
        }
    }

    pub fn tick(&mut self, root: TaskId) -> Result<(), CancelGraphError> {
        enforce_no_orphan(&self.registry, root)?;
        // Propagate dependency failures for already-cancelled tasks.
        let mut cancelled: Vec<TaskId, N> = Vec::new();
        for (id, node) in self.registry.nodes.iter() {
            if node.cancel.is_cancelled() {
                let _ = cancelled.push(*id);
            }
        }
        for failed in cancelled.iter() {
            propagate_dependency_failure(&self.registry, &mut self.runtime, *failed);
        }
        Ok(())
    }
}

pub trait CancelGraphOps {
    fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), CancelGraphError>;
    fn register_runtime(&mut self, id: TaskId, weight: u32) -> Result<(), CancelGraphError>;
    fn cancel_with_reason(&mut self, task: TaskId, reason: CancelReason);
    fn cancel_by_authority(&mut self, task: TaskId);
    fn schedule_next(&mut self) -> Option<TaskId>;
    fn mark_done(&mut self, id: TaskId);
    fn tick(&mut self, root: TaskId) -> Result<(), CancelGraphError>;
    fn is_cancelled(&self, id: TaskId) -> bool;
    fn cancel_reason(&self, id: TaskId) -> CancelReason;
}

impl<const N: usize, const C: usize, const D: usize> CancelGraphOps for CancelGraph<N, C, D> {
    fn attach(&mut self, id: TaskId, parent: Option<TaskId>) -> Result<(), CancelGraphError> {
        self.attach(id, parent)
    }

    fn register_runtime(&mut self, id: TaskId, weight: u32) -> Result<(), CancelGraphError> {
        self.register_runtime(id, weight)
    }

    fn cancel_with_reason(&mut self, task: TaskId, reason: CancelReason) {
        self.cancel_with_reason(task, reason)
    }

    fn cancel_by_authority(&mut self, task: TaskId) {
        self.cancel_by_authority(task)
    }

    fn schedule_next(&mut self) -> Option<TaskId> {
        self.schedule_next()
    }

    fn mark_done(&mut self, id: TaskId) {
        self.mark_done(id)
    }

    fn tick(&mut self, root: TaskId) -> Result<(), CancelGraphError> {
        self.tick(root)
    }

    fn is_cancelled(&self, id: TaskId) -> bool {
        self.is_cancelled(id)
    }

    fn cancel_reason(&self, id: TaskId) -> CancelReason {
        self.cancel_reason(id)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NoopCancelGraph;

impl NoopCancelGraph {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for NoopCancelGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl CancelGraphOps for NoopCancelGraph {
    fn attach(&mut self, _id: TaskId, _parent: Option<TaskId>) -> Result<(), CancelGraphError> {
        Ok(())
    }

    fn register_runtime(&mut self, _id: TaskId, _weight: u32) -> Result<(), CancelGraphError> {
        Ok(())
    }

    fn cancel_with_reason(&mut self, _task: TaskId, _reason: CancelReason) {}

    fn cancel_by_authority(&mut self, _task: TaskId) {}

    fn schedule_next(&mut self) -> Option<TaskId> {
        None
    }

    fn mark_done(&mut self, _id: TaskId) {}

    fn tick(&mut self, _root: TaskId) -> Result<(), CancelGraphError> {
        Ok(())
    }

    fn is_cancelled(&self, _id: TaskId) -> bool {
        false
    }

    fn cancel_reason(&self, _id: TaskId) -> CancelReason {
        CancelReason::None
    }
}

pub fn cancel_task<const N: usize, const C: usize, const D: usize>(
    registry: &TaskRegistry<N, C, D>,
    root: TaskId,
    reason: CancelReason,
) {
    if let Some(node) = registry.nodes.get(&root) {
        if node.cancel.cancel(reason) {
            propagate_down(registry, root, reason);
        }
    }
}

fn propagate_down<const N: usize, const C: usize, const D: usize>(
    registry: &TaskRegistry<N, C, D>,
    current: TaskId,
    _reason: CancelReason,
) {
    let mut stack: Vec<TaskId, N> = Vec::new();
    if stack.push(current).is_err() {
        return;
    }

    while let Some(id) = stack.pop() {
        if let Some(node) = registry.nodes.get(&id) {
            for child in node.children.iter() {
                if let Some(child_node) = registry.nodes.get(child) {
                    if child_node.cancel.cancel(CancelReason::ParentCancelled) {
                        let _ = stack.push(*child);
                    }
                }
            }
        }
    }
}

pub fn propagate_dependency_failure<const N: usize, const C: usize, const D: usize>(
    registry: &TaskRegistry<N, C, D>,
    runtime: &mut TaskRuntimeRegistry<N>,
    failed_task: TaskId,
) {
    for (id, node) in registry.nodes.iter() {
        if node.dependencies.iter().any(|d| *d == failed_task) {
            if node.cancel.cancel(CancelReason::DependencyFailed) {
                propagate_down(registry, *id, CancelReason::DependencyFailed);
                apply_cancel_decay(registry, runtime, *id);
            }
        }
    }
}

pub fn enforce_no_orphan<const N: usize, const C: usize, const D: usize>(
    registry: &TaskRegistry<N, C, D>,
    root: TaskId,
) -> Result<(), CancelGraphError> {
    for (id, node) in registry.nodes.iter() {
        if *id != root && node.parent.is_none() {
            node.cancel.cancel(CancelReason::OrphanDetected);
            return Err(CancelGraphError::OrphanDetected);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct TaskRuntime {
    pub id: TaskId,
    pub weight: u32,
    pub dynamic_weight: u32,
    pub ready: bool,
}

pub struct TaskRuntimeRegistry<const N: usize> {
    pub runtime: FnvIndexMap<TaskId, TaskRuntime, N>,
}

impl<const N: usize> TaskRuntimeRegistry<N> {
    pub fn new() -> Self {
        Self {
            runtime: FnvIndexMap::new(),
        }
    }
}

pub fn has_cancelled_dependency<const N: usize, const C: usize, const D: usize>(
    registry: &TaskRegistry<N, C, D>,
    node: &AuraTaskNode<C, D>,
) -> bool {
    for dep in node.dependencies.iter() {
        if let Some(dep_node) = registry.nodes.get(dep) {
            if dep_node.cancel.is_cancelled() {
                return true;
            }
        }
    }
    false
}

pub fn schedule_next<const N: usize, const C: usize, const D: usize, const R: usize>(
    registry: &TaskRegistry<N, C, D>,
    runtime: &mut TaskRuntimeRegistry<R>,
) -> Option<TaskId> {
    let mut best: Option<(TaskId, u32)> = None;
    let mut has_credit = false;

    for (id, node) in registry.nodes.iter() {
        if node.cancel.is_cancelled() {
            continue;
        }
        let rt = match runtime.runtime.get(id) {
            Some(rt) => rt,
            None => continue,
        };
        if !rt.ready {
            continue;
        }
        if has_cancelled_dependency(registry, node) {
            continue;
        }
        if rt.dynamic_weight > 0 {
            has_credit = true;
            let weight = rt.dynamic_weight.max(1);
            match best {
                None => best = Some((*id, weight)),
                Some((_, w)) if weight > w => best = Some((*id, weight)),
                _ => {}
            }
        }
    }

    if !has_credit {
        for (_id, rt) in runtime.runtime.iter_mut() {
            rt.dynamic_weight = rt.weight.max(1);
        }
        // retry after credit reset
        for (id, node) in registry.nodes.iter() {
            if node.cancel.is_cancelled() {
                continue;
            }
            let rt = match runtime.runtime.get(id) {
                Some(rt) => rt,
                None => continue,
            };
            if !rt.ready {
                continue;
            }
            if has_cancelled_dependency(registry, node) {
                continue;
            }
            let weight = rt.dynamic_weight.max(1);
            match best {
                None => best = Some((*id, weight)),
                Some((_, w)) if weight > w => best = Some((*id, weight)),
                _ => {}
            }
        }
    }

    if let Some((id, _)) = best {
        if let Some(rt) = runtime.runtime.get_mut(&id) {
            rt.dynamic_weight = rt.dynamic_weight.saturating_sub(1);
        }
        return Some(id);
    }

    None
}

pub fn apply_cancel_decay<const N: usize, const C: usize, const D: usize, const R: usize>(
    registry: &TaskRegistry<N, C, D>,
    runtime: &mut TaskRuntimeRegistry<R>,
    cancelled_task: TaskId,
) {
    let mut current = cancelled_task;

    loop {
        let parent = match registry.nodes.get(&current).and_then(|n| n.parent) {
            Some(p) => p,
            None => break,
        };

        if let Some(rt) = runtime.runtime.get_mut(&parent) {
            rt.dynamic_weight = (rt.dynamic_weight / 2).max(1);
        }

        current = parent;
    }
}
