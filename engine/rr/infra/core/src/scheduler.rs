#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScheduleTick(pub u64);

use crate::kernel::KernelEvent;

pub trait Scheduler {
    fn schedule(&mut self, event: KernelEvent) -> ScheduleTick;
    fn next_tick(&mut self) -> ScheduleTick;
}
