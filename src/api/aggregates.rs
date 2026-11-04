use apply::Apply;
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use mnemosyne::api::ScoreAggregateResponse;

use crate::state::SharedState;

pub async fn get_daily_aggregate_graph(
    State(state): State<SharedState>,
) -> Result<Json<Vec<ScoreAggregateResponse>>, (StatusCode, String)> {
    tracing::trace!("Requesting daily aggregates");
    state
        .get_daily_historic_graphs()
        .await
        .inspect_err(|e| tracing::warn!(%e, "Failed to return daily aggregates"))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .apply(Json)
        .apply(Ok)
}

pub fn router() -> Router<SharedState> {
    Router::new().route("/aggregate", get(get_daily_aggregate_graph))
}
