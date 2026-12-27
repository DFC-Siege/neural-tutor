use anyhow::Context;
use clap::Parser;
use neural_tutor::{
    administration::command::{create_administrator, reset_administrator_password},
    custom_tools::builder::build_tools_continuously,
    lesson_review::reviewer::review_lessons_continuously,
    router::{build_administration_router, build_router},
    server::{
        application_state::ApplicationState,
        configuration::{Command, Configuration},
    },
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

    match configuration.command {
        Some(Command::CreateAdministrator { email }) => {
            return create_administrator(&database, email).await;
        }
        Some(Command::ResetAdministratorPassword { email }) => {
            return reset_administrator_password(&database, email).await;
        }
        None => {}
    }

    let listener = TcpListener::bind(configuration.listen_address).await?;
    let administration_listener =
        TcpListener::bind(configuration.administration_listen_address).await?;
    info!(
        application = %configuration.listen_address,
        administration = %configuration.administration_listen_address,
        "listening",
    );

    let state = ApplicationState::new(database, configuration);
    tokio::spawn(review_lessons_continuously(state.clone()));
    tokio::spawn(build_tools_continuously(state.clone()));
    let application = axum::serve(listener, build_router(state.clone()))
        .with_graceful_shutdown(wait_for_shutdown_signal());
    let administration = axum::serve(administration_listener, build_administration_router(state))
        .with_graceful_shutdown(wait_for_shutdown_signal());
    tokio::try_join!(application, administration)?;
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
