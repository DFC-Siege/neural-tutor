use anyhow::Context;
use clap::Parser;
use graph_learning::{
    router::build_router,
    server::{application_state::ApplicationState, configuration::Configuration},
};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let configuration = Configuration::parse();
    let database = PgPool::connect(&configuration.database_url)
        .await
        .context("could not connect to the database")?;
    sqlx::migrate!()
        .run(&database)
        .await
        .context("could not migrate the database")?;

    let listener = TcpListener::bind(configuration.listen_address).await?;
    info!(address = %configuration.listen_address, "listening");

    let router = build_router(ApplicationState::new(database, configuration));
    axum::serve(listener, router)
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await?;
    Ok(())
}

async fn wait_for_shutdown_signal() {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("the terminate signal handler should be installable");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
}
