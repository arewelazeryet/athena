use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use apalis::prelude::TaskSink;
use apalis_redis::RedisStorage;

use super::refresh::CacheRefresh;

/// Scheduler-side claims on queued or running refreshes.
#[derive(Debug, Clone, Default)]
pub struct InFlightJobs(Arc<Mutex<HashSet<&'static str>>>);

impl InFlightJobs {
    fn acquire(&self, job: &CacheRefresh) -> bool {
        self.0
            .lock()
            .map(|mut pending| pending.insert(job.name()))
            .unwrap_or(false)
    }

    pub fn release(&self, job: &CacheRefresh) {
        if let Ok(mut pending) = self.0.lock() {
            pending.remove(job.name());
        }
    }
}

/// Enqueues every refresh on its own Tokio interval.
pub async fn run(
    storage: RedisStorage<CacheRefresh>,
    claims: InFlightJobs,
) -> color_eyre::Result<()> {
    for job in CacheRefresh::all() {
        let mut storage = storage.clone();
        let claims = claims.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(job.interval());
            loop {
                ticker.tick().await;
                if !claims.acquire(&job) {
                    tracing::debug!(
                        job = job.name(),
                        "Skipping refresh, previous job still pending"
                    );
                    continue;
                }
                match storage.push(job).await {
                    Ok(()) => tracing::debug!(job = job.name(), "Enqueued cache refresh"),
                    Err(error) => {
                        claims.release(&job);
                        tracing::error!(job = job.name(), %error, "Failed to enqueue cache refresh");
                    }
                }
            }
        });
    }

    tracing::info!("Cache refresh scheduler started");
    std::future::pending().await
}
