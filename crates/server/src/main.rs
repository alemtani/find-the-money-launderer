//! The API server. Reads its configuration from the environment (see [`server::Config`]) and
//! listens on `PORT` (default 8080).

use std::net::{Ipv4Addr, SocketAddr};
use std::process::ExitCode;

use server::{Config, Deps};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("server: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let config = Config::from_env().map_err(|e| e.to_string())?;
    let port = match std::env::var("PORT") {
        Ok(port) => port.parse().map_err(|_| "PORT must be a port number")?,
        Err(_) => 8080,
    };
    let app = server::startup(&config, Deps::system()).map_err(|e| e.to_string())?;
    let listener = tokio::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)))
        .await
        .map_err(|e| format!("can't listen on port {port}: {e}"))?;
    eprintln!("server: listening on port {port}");
    server::serve(listener, app, stop_requested())
        .await
        .map_err(|e| e.to_string())?;
    eprintln!("server: stopped");
    Ok(())
}

/// Ctrl-C, or SIGTERM (how hosts stop a server on deploy).
async fn stop_requested() {
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("can listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = sigterm.recv() => {}
    }
}
