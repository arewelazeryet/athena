mod handlers;
mod refresh;
mod schedule;
mod worker;

use color_eyre::{Result, eyre::eyre};

use crate::state::SharedState;

// Start jobs
pub async fn run(state: SharedState) -> Result<()> {
    let storage = apalis_redis::RedisStorage::new(job_redis().await?);
    let claims = schedule::InFlightJobs::default();
    let monitor = worker::monitor(storage.clone(), state, claims.clone());

    tracing::info!(worker = worker::WORKER_NAME, "Starting cache-warming jobs");
    tokio::try_join!(
        async {
            monitor
                .run()
                .await
                .map_err(|error| eyre!("Apalis monitor failed: {error}"))
        },
        schedule::run(storage, claims),
    )?;
    Ok(())
}

/// Opens the Redis connection backing the job queue.
async fn job_redis() -> Result<apalis_redis::ConnectionManager> {
    let url = std::env::var("CACHE_URL").unwrap();
    apalis_redis::connect(url)
        .await
        .map_err(|error| eyre!("Failed to connect the job queue to Redis: {error}"))
}
