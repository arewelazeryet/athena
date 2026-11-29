use std::time::Duration;

use apalis::prelude::*;
use apalis_redis::RedisStorage;

use crate::state::SharedState;

use super::handlers;
use super::refresh::CacheRefresh;
use super::schedule::InFlightJobs;

pub const WORKER_NAME: &str = "athena-cache-warmer";

/// Builds the Apalis monitor serving cache refreshes from Redis.
///
/// Concurrency stays at one so refreshes cannot overwhelm PostgreSQL or the
/// osu! API. Each attempt gets five minutes before it times out and is
/// retried; exhausted jobs are logged, never cached, so previously cached
/// values survive failed refreshes.
pub fn monitor(
    storage: RedisStorage<CacheRefresh>,
    state: SharedState,
    claims: InFlightJobs,
) -> Monitor {
    Monitor::new()
        .on_event(|worker, event| {
            tracing::info!(worker = worker.name(), event = ?event, "Cache worker event");
        })
        .register(move |_| {
            WorkerBuilder::new(WORKER_NAME)
                .backend(storage.clone())
                .data(state.clone())
                .data(claims.clone())
                .retry(RetryPolicy::retries(3))
                .timeout(Duration::from_secs(5 * 60))
                .catch_panic()
                .concurrency(1)
                .enable_tracing()
                .build(handlers::refresh_cache)
        })
}
