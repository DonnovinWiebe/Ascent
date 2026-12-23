use std::sync::Arc;

use nexus::standard::{sync::server_controller};
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

use crate::{auth::validate_token, init::load_bank};

pub mod auth;
pub mod init;

#[tokio::main]
async fn main() {
    // setting up logging
    let tracing_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));
    tracing_subscriber::fmt()
        .with_env_filter(tracing_filter)
        .init();
    tracing::info!("Initializing server...");
    
    // validating the token
    let token = validate_token();
    
    // setting up network listening
    let port = std::env::var("PORT").unwrap_or_else(|_| "3587".to_string());
    let listener = server_controller::create_listener(&port).await;
    let router = server_controller::create_router(Arc::new(Mutex::new(load_bank())), token);

    // serving
    tracing::info!("Serving on internal port: {}", port);
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("This should not crash. - main()");
}

/// Shuts down the server gracefully
async fn shutdown_signal() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.ok(); };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! { () = ctrl_c => {}, () = terminate => {} }
    tracing::info!("Shutting down...");
}