use apply::Apply;
use axum::{Json, extract::State, http::StatusCode, routing::get};
use mnemosyne::api::ScoreAggregateResponse;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::SharedState;

#[utoipa::path(
    get,
    path = "",
    responses(
        (status = 200, description = "Daily aggregation of scores", body = [ScoreAggregateResponse]),
        (status = 500, description = "Server-side error")
    )
)]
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

pub fn router() -> OpenApiRouter<SharedState> {
    OpenApiRouter::new().routes(routes!(get_daily_aggregate_graph))
}
