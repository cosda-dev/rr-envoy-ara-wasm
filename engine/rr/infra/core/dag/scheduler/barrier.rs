use tokio::sync::Barrier;

pub async fn sync_barrier(n: usize) {
    let barrier = Barrier::new(n);
    barrier.wait().await;
}
