pub mod aggregates;
pub mod changelogs;

use apply::Apply as _;
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use mnemosyne::{api::UserIdDistributionEntry, database::scores::BucketSize};
use serde::{Deserialize, Serialize};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::SharedState;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[serde(rename_all = "lowercase")]
pub struct BucketQuery {
    range: BucketSize,
}

#[utoipa::path(
    get,
    path = "/users",
    responses(
        (status = 200, description = "User distribution based on buckets", body = [UserIdDistributionEntry]),
        (status = 500, description = "Server-side error")
    ),
    params(BucketQuery)
)]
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

#[utoipa::path(
    get,
    path = "/scores",
    responses(
        (status = 200, description = "User distribution based on buckets", body = Vec<UserIdDistributionEntry>),
        (status = 500, description = "Server-side error")
    ),
    params(BucketQuery)
)]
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

pub(crate) fn router() -> OpenApiRouter<SharedState> {
    OpenApiRouter::new()
        .routes(routes!(get_unique_users))
        .routes(routes!(get_unique_scores))
}
