use apalis::prelude::{BoxDynError, Data};

use crate::state::SharedState;

use super::refresh::CacheRefresh;
use super::schedule::InFlightJobs;

/// Refresh data and release the claim for it
pub async fn refresh_cache(
    refresh: CacheRefresh,
    state: Data<SharedState>,
    claims: Data<InFlightJobs>,
) -> Result<(), BoxDynError> {
    let outcome = run_refresh(&state, &refresh).await;
    claims.release(&refresh);

    match outcome {
        Ok(()) => {
            tracing::info!(job = refresh.name(), "Cache refresh succeeded");
            Ok(())
        }
        Err(error) => {
            tracing::error!(job = refresh.name(), %error, "Cache refresh failed");
            Err(error.into())
        }
    }
}

async fn run_refresh(state: &SharedState, refresh: &CacheRefresh) -> color_eyre::Result<()> {
    match *refresh {
        CacheRefresh::DayUserGraph => {
            state.get_day_user_graph().await?;
        }
        CacheRefresh::BothClientsHistory => {
            state.get_both_clients_history_graph().await?;
        }
        CacheRefresh::CompleteHistory(bucket) => {
            state.get_complete_history_graph(bucket.into()).await?;
        }
        CacheRefresh::UniqueUsers(bucket) => {
            state
                .get_unique_users_by_id(bucket.into())
                .await
                .map(|_| ())?;
        }
        CacheRefresh::UniqueScores(bucket) => {
            state.get_scores_by_id(bucket.into()).await.map(|_| ())?;
        }
        CacheRefresh::DailyHistoricGraphs => {
            state.get_daily_historic_graphs().await?;
        }
    }

    Ok(())
}
