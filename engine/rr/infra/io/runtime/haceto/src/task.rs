//! Task model for authority-bound fibers.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActorId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DimSnapshotRef(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeMask(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnergyUnits(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskState {
    Created,
    Ready,
    Running,
    Waiting,
    Completed,
    Terminated,
}

impl Default for TaskState {
    fn default() -> Self {
        TaskState::Created
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Priority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Task {
    pub id: TaskId,
    pub aid: ActorId,
    pub dim_snapshot: DimSnapshotRef,
    pub authority_scope: ScopeMask,
    pub energy_budget: EnergyUnits,
    pub state: TaskState,
    pub priority: Priority,
    pub weight: super::scheduler::AscWeight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskSpec {
    pub aid: ActorId,
    pub dim_snapshot: DimSnapshotRef,
    pub authority_scope: ScopeMask,
    pub energy_budget: EnergyUnits,
    pub priority: Priority,
    pub weight: super::scheduler::AscWeight,
}

pub trait TaskRegistry {
    fn register(&mut self, spec: TaskSpec) -> TaskId;
    fn state(&self, id: TaskId) -> TaskState;
    fn set_state(&mut self, id: TaskId, state: TaskState);
}
