use std::sync::Arc;

use color_eyre::{Result, eyre::eyre};
use mnemosyne::state::State;

pub(crate) type SharedState = Arc<State>;

pub async fn new_shared() -> Result<SharedState> {
    let database_url = std::env::var("DATABASE_URL")?;
    let cache_url = std::env::var("CACHE_URL")?;

    let state = State::new(&database_url, &cache_url)
        .await
        .map_err(|e| eyre!("Failed to initialize state: {e}"))?;

    Ok(Arc::new(state))
}
