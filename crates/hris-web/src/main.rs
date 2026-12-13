//! hris-web — server Axum + Askama + HTMX untuk Alfa HRIS.

mod attendance;
mod audit;
mod auth;
mod dashboard;
mod employees;
mod error;
mod i18n;
mod leave;
mod menu;
mod modules;
mod pages;
mod state;
mod view;

use axum::Router;
use axum::routing::{get, post};
use hris_db::{Db, seed};
use state::AppState;
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "hris_web=info,tower_http=warn".into()),
        )
        .init();

    let db = Db::connect_from_env().await?;
    tracing::info!(
        databases = ?db.database_names(),
        "PostgreSQL terhubung (schema alr46_*)"
    );
    let report = seed(&db).await?;
    if report.inserted {
        tracing::info!(
            employees = report.employees,
            users = report.users,
            "seed demo selesai"
        );
    } else {
        tracing::info!(employees = report.employees, "database siap");
    }

    let state = AppState::new(db);
    let static_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/static");

    let protected = Router::new()
        .route("/dashboard", get(dashboard::dashboard))
        .route("/employees", get(employees::list).post(employees::create))
        .route(
            "/employees/new",
            get(employees::new_page).post(employees::create),
        )
        .route(
            "/employees/{id}",
            get(employees::detail).post(employees::update),
        )
        .route(
            "/employees/{id}/edit",
            get(employees::edit_page).post(employees::update),
        )
        .route("/employees/{id}/delete", post(employees::delete))
        .route("/attendance", get(attendance::index))
        .route("/attendance/clock-in", post(attendance::clock_in))
        .route("/attendance/clock-out", post(attendance::clock_out))
        .route("/organization", get(modules::organization))
        .route("/organization/departments", get(modules::organization))
        .route("/organization/positions", get(modules::organization))
        .route("/modules/{module}", get(modules::staging_root))
        .route("/modules/{module}/{page}", get(modules::staging_page))
        .route("/leave", get(leave::index))
        .route("/leave/new", get(leave::new_page).post(leave::create))
        .route("/leave/{id}/cancel", post(leave::cancel))
        .route("/approvals", get(leave::approvals))
        .route("/approvals/{id}/approve", post(leave::approve))
        .route("/approvals/{id}/reject", post(leave::reject))
        .route("/audit", get(audit::index))
        .route("/logout", post(auth::logout))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));

    let app = Router::new()
        .merge(pages::public_routes())
        .merge(auth::public_routes())
        .merge(protected)
        .nest_service("/static", ServeDir::new(static_dir))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!("HRIS berjalan di http://{address}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("mematikan server");
}
