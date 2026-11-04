pub mod aggregates;
pub mod changelogs;

use std::fmt::Display;

use apply::Apply as _;
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use mnemosyne::{api::UserIdDistributionEntry, database::scores::BucketSize};
use serde::{Deserialize, Serialize};

use crate::state::SharedState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub struct BucketQuery {
    range: BucketSize,
}

async fn get_unique_users(
    Query(range): Query<BucketQuery>,
    State(state): State<SharedState>,
) -> Result<Json<Vec<UserIdDistributionEntry>>, (StatusCode, String)> {
    let bucket = range.range;
    state
        .get_unique_users_by_id(bucket)
        .await
        .inspect_err(|e| tracing::warn!(%e, "Failed to return unique users"))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .apply(Json)
        .apply(Ok)
}

async fn get_unique_scores(
    Query(range): Query<BucketQuery>,
    State(state): State<SharedState>,
) -> Result<Json<Vec<UserIdDistributionEntry>>, (StatusCode, String)> {
    let bucket = range.range;
    state
        .get_scores_by_id(bucket)
        .await
        .inspect_err(|e| tracing::warn!(%e, "Failed to return unique scores"))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .apply(Json)
        .apply(Ok)
}

pub(crate) fn router() -> Router<SharedState> {
    Router::new()
        .route("/distribution", get(get_unique_users))
        .route("/distribution/scores", get(get_unique_scores))
}
