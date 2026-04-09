#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::super::{
        blocking_pool::{BlockingKind, BlockingPool, BlockingTask, DedicatedBlockingPool},
        cancel_graph::{CancelGraph, CancelReason, NoopCancelGraph},
        cancel::CancelToken,
        runtime::RuntimeLoop,
        runtime_stub::FixedTaskRegistry,
        scheduler,
        scheduler::{AuthorityScheduler, Scheduler},
        task,
        task_tree::{TaskTree, TaskTreeError},
        watch_state::WatchState,
    };

    #[test]
    fn rng_is_deterministic() {
        let scheduler = scheduler::WeightRoundRobinScheduler::<4>::new();
        let registry = FixedTaskRegistry::<4>::new();
        let mut rt_a = RuntimeLoop::new_with_seed(scheduler, registry, 42);

        let mut rt_b = RuntimeLoop::new_with_seed(
            scheduler::WeightRoundRobinScheduler::<4>::new(),
            FixedTaskRegistry::<4>::new(),
            42,
        );

        assert_eq!(rt_a.next_rng(), rt_b.next_rng());
        assert_eq!(rt_a.next_rng(), rt_b.next_rng());
    }

    #[test]
    fn weighted_scheduler_favors_high() {
        let mut sched = scheduler::WeightRoundRobinScheduler::<8>::new();
        let high = task::TaskId(1);
        let low = task::TaskId(2);

        sched.register_weighted(high, task::Priority::High, scheduler::AscWeight(5));
        sched.register_weighted(low, task::Priority::Low, scheduler::AscWeight(1));

        let mut high_hits = 0;
        let mut low_hits = 0;
        for _ in 0..12 {
            match sched.next() {
                Some(id) if id == high => high_hits += 1,
                Some(id) if id == low => low_hits += 1,
                _ => {}
            }
        }

        assert!(high_hits > low_hits);
    }

    #[test]
    fn watch_state_broadcasts_changes() {
        let state = WatchState::new(10u32);
        let (sender, mut recv) = state.split();

        assert_eq!(recv.borrow_if_changed(), None);
        sender.publish(42);
        assert_eq!(recv.borrow_if_changed(), Some(42));
    }

    #[test]
    fn cancel_token_is_atomic() {
        let token = CancelToken::new();
        assert!(!token.is_cancelled());
        token.cancel();
        assert!(token.is_cancelled());
    }

    #[test]
    fn blocking_pool_is_dedicated() {
        let mut pool = DedicatedBlockingPool::<4>::new();
        let task = BlockingTask {
            id: task::TaskId(1),
            kind: BlockingKind::Io,
        };
        assert!(pool.submit(task).is_ok());
        assert_eq!(pool.len(), 1);
        assert!(pool.pop().is_some());
    }

    #[test]
    fn task_tree_denies_orphans_and_cancels_subtree() {
        let mut tree = TaskTree::<8, 8>::new();
        let root = tree.register(None).expect("root");
        let child = tree.register(Some(root)).expect("child");
        let orphan = tree.register(Some(task::TaskId(999)));
        assert!(matches!(orphan, Err(TaskTreeError::OrphanTask)));

        let cancelled = tree.cancel_subtree(root).expect("cancel");
        assert!(cancelled >= 2);
        assert_eq!(tree.find(root).unwrap().state, task::TaskState::Terminated);
        assert_eq!(tree.find(child).unwrap().state, task::TaskState::Terminated);
    }

    #[test]
    fn runtime_emits_lifecycle_events_per_tick() {
        let scheduler = scheduler::WeightRoundRobinScheduler::<8>::new();
        let registry = FixedTaskRegistry::<8>::new();
        let tree = TaskTree::<8, 8>::new();
        let mut runtime: RuntimeLoop<_, _, TaskTree<8, 8>, NoopCancelGraph> =
            RuntimeLoop::new_with_tree(scheduler, registry, tree);

        let spec = task::TaskSpec {
            aid: task::ActorId(1),
            dim_snapshot: task::DimSnapshotRef(1),
            authority_scope: task::ScopeMask(0x1),
            energy_budget: task::EnergyUnits(100),
            priority: task::Priority::Normal,
            weight: scheduler::AscWeight(10),
        };

        let id = runtime.register_task(spec, None).expect("register");
        runtime.scheduler_mut().register(id, task::Priority::Normal);
        let _ = runtime.step();

        let mut found_running = false;
        let mut found_completed = false;
        while let Some(ev) = runtime.tree_mut().pop_event() {
            match ev.state {
                task::TaskState::Running => found_running = true,
                task::TaskState::Completed => found_completed = true,
                _ => {}
            }
        }

        assert!(found_running);
        assert!(found_completed);
    }

    #[test]
    fn cancel_graph_propagates_parent_and_dependency() {
        let mut graph: CancelGraph<16, 8, 4> = CancelGraph::new();
        let root = task::TaskId(1);
        let child = task::TaskId(2);
        let dependent = task::TaskId(3);

        graph.attach(root, None).expect("root");
        graph.spawn_child(root, child).expect("child");
        graph.spawn_child(root, dependent).expect("dependent");
        graph
            .add_dependency(dependent, child)
            .expect("dependency");

        graph.cancel_with_reason(root, CancelReason::AuthorityRevoked);

        assert!(graph.is_cancelled(child));
        // dependency should become cancelled once tick runs
        let _ = graph.tick(root);
        assert!(graph.is_cancelled(dependent));
    }
}
