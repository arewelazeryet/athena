use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use mnemosyne::{
    api::{PointLineResponse, RatioRegressionResponse, SinglePointResponse},
    database::scores::BucketSize,
};
use serde::Deserialize;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::SharedState;

#[utoipa::path(
    get,
    path = "/current",
    responses(
        (status = 200, description = "Latest recorded changelog", body = SinglePointResponse),
        (status = 500, description = "Server-side error")
    )
)]
async fn get_current(
    State(state): State<SharedState>,
) -> Result<Json<SinglePointResponse>, StatusCode> {
    let changelog = state
        .get_latest_changelog()
        .await
        .inspect_err(|e| tracing::warn!("Error on current data: {e}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    tracing::info!(
        stable = changelog.stable,
        lazer = changelog.lazer,
        "Served current bar data"
    );

    Ok(Json(changelog))
}

#[utoipa::path(
    get,
    path = "/peak_users",
    responses(
        (status = 200, description = "Changelog with the highest lazer user count", body = SinglePointResponse),
        (status = 500, description = "Server-side error")
    )
)]
async fn get_highest_user_count(
    State(state): State<SharedState>,
) -> Result<Json<SinglePointResponse>, StatusCode> {
    let response = state
        .get_peak_user_count()
        .await
        .inspect_err(|error| tracing::warn!(%error, "Failed to fetch peak user count from cache"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tracing::info!("Served peak user count bar data");

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/peak_ratio",
    responses(
        (status = 200, description = "Changelog with the highest lazer user percentage", body = SinglePointResponse),
        (status = 500, description = "Server-side error")
    )
)]
async fn get_highest_user_percentage(
    State(state): State<SharedState>,
) -> Result<Json<SinglePointResponse>, StatusCode> {
    let response = state
        .get_peak_user_ratio()
        .await
        .inspect_err(|error| tracing::warn!(%error, "Failed to fetch peak ratio from cache"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tracing::info!("Served peak ratio bar data");

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/day",
    responses(
        (status = 200, description = "User count graph for the day", body = PointLineResponse),
        (status = 500, description = "Server-side error")
    )
)]
pub async fn user_count_graph(
    State(state): State<SharedState>,
) -> Result<Json<PointLineResponse>, StatusCode> {
    let response = state
        .get_day_user_graph()
        .await
        .inspect_err(|error| tracing::warn!(%error, "Failed to fetch daily graph from cache"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tracing::info!(points = response.timestamp.len(), "Served daily graph data");

    Ok(Json(response))
}

#[derive(Deserialize, Default, utoipa::IntoParams)]
pub struct HistoryQuery {
    from: Option<i64>,
    to: Option<i64>,
    #[serde(default)]
    bucket_size: BucketSize,
}

#[utoipa::path(
    get,
    path = "/history",
    responses(
        (status = 200, description = "User count graph historically", body = PointLineResponse),
        (status = 500, description = "Server-side error")
    ),
    params(HistoryQuery)
)]
pub async fn both_clients_user_history_graph(
    State(state): State<SharedState>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<PointLineResponse>, StatusCode> {
    let response: PointLineResponse;
    match (query.from, query.to) {
        (None, None) => {
            if let BucketSize::Day = query.bucket_size {
                response = state
                    .get_both_clients_history_graph()
                    .await
                    .inspect_err(
                        |error| tracing::warn!(%error, "Failed to fetch history graph from cache"),
                    )
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            } else {
                response = state
                    .database()
                    .get_lazer_history(query.bucket_size)
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                    .into();
            }
        }
        _ => return Err(StatusCode::BAD_REQUEST),
    }
    tracing::info!(
        points = response.timestamp.len(),
        "Served history graph data"
    );

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/complete",
    responses(
        (status = 200, description = "All-time user count graph", body = PointLineResponse),
        (status = 500, description = "Server-side error")
    ),
    params(HistoryQuery)
)]
pub async fn complete_history_graph(
    State(state): State<SharedState>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<PointLineResponse>, StatusCode> {
    let bucket_size = match query.bucket_size {
        BucketSize::Day => BucketSize::Day,
        BucketSize::Week | BucketSize::Month => BucketSize::Week,
    };

    let response = match (query.from, query.to) {
        (None, None) => state
            .get_complete_history_graph(bucket_size)
            .await
            .inspect_err(|error| tracing::warn!(%error, "Failed to fetch history graph from cache"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        _ => return Err(StatusCode::BAD_REQUEST),
    };
    tracing::info!(
        points = response.timestamp.len(),
        "Served history graph data"
    );

    Ok(Json(response))
}
#[utoipa::path(
    get,
    path = "/ratio_estimate/{percentage}",
    responses(
        (status = 200, description = "Estimated time for reaching the milestone", body = RatioRegressionResponse),
        (status = 500, description = "Server-side error")
    ),
    params(("percentage" = f64, Path))
)]
pub async fn ratio_estimate(
    State(state): State<SharedState>,
    Path(percentage): Path<f64>,
) -> Result<Json<RatioRegressionResponse>, StatusCode> {
    if !percentage.is_finite() || !(0.0..=100.0).contains(&percentage) {
        tracing::warn!(percentage, "Rejected invalid ratio estimate target");
        return Err(StatusCode::BAD_REQUEST);
    }
    let estimate = state
        .database()
        .estimate_ratio_percentage(percentage)
        .await
        .inspect_err(|error| tracing::warn!(%error, percentage, "Failed to estimate ratio target"))
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;

    Ok(Json(estimate.into()))
}

pub fn router() -> OpenApiRouter<SharedState> {
    tracing::debug!("Building bars router");
    let charts = OpenApiRouter::new()
        .routes(routes!(user_count_graph))
        .routes(routes!(both_clients_user_history_graph))
        .routes(routes!(complete_history_graph))
        .routes(routes!(ratio_estimate));
    OpenApiRouter::new()
        .nest("/charts", charts)
        .routes(routes!(get_current))
        .routes(routes!(get_highest_user_count))
        .routes(routes!(get_highest_user_percentage))
}
