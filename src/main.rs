mod api;
mod jobs;
pub mod state;

use std::{env, sync::Arc};

use axum::Router;
use color_eyre::{Result, eyre::bail};
use dotenvy::dotenv;
use metrics::{Unit, describe_gauge};
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use utoipa_axum::router::OpenApiRouter;
use utoipa_scalar::{Scalar, Servable};

use crate::{
    api::{aggregates, changelogs},
    state::new_shared,
};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let _ = dotenv();
    tracing::info!("Starting up");

    let state = new_shared().await?;

    // Do a scoped migration to avoid holding onto the connection for too long
    {
        let mut conn = state.database().acquire().await?;
        sqlx::migrate!().run(&mut conn).await?;
    }

    let addr = match env::var("APP_ADDR") {
        Ok(addr) => addr,
        Err(error) => {
            tracing::debug!(%error, "APP_ADDR not set, using default address");
            "0.0.0.0:6726".to_owned()
        }
    };

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%addr, %error, "Failed to bind HTTP listener");
            bail!("Failed to startup a TCP listener");
        }
    };
    tracing::info!(%addr, "Listening for HTTP requests");

    let (router, api) = OpenApiRouter::new()
        .nest("/distribution", api::router())
        .nest("/aggregate", aggregates::router())
        .nest("/changelogs", changelogs::router())
        .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()))
        .with_state(Arc::clone(&state))
        .split_for_parts();

    let router = router.merge(Scalar::with_url("/scalar", api));

    let jobs_state = Arc::clone(&state);
    tokio::spawn(async move {
        if let Err(error) = jobs::run(jobs_state).await {
            tracing::error!(%error, "Cache-warming jobs exited");
        }
    });
    describe_gauge!(
        "athena.last_inserted_time",
        Unit::Seconds,
        "Timestamp of latest insertion"
    );

    tokio::select! {
        _ = axum::serve(listener, router.into_make_service()) => {}
    }

    Ok(())
}
