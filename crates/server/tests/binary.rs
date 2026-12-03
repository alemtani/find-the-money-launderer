//! The `server` binary: configuration from the environment, startup errors, and serving.

mod common;

use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use common::FIXTURE;

const BIN: &str = env!("CARGO_BIN_EXE_server");

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn command(dir: &std::path::Path) -> Command {
    let mut command = Command::new(BIN);
    command
        .env_clear()
        .env("SCENARIOS_DIR", dir.join("scenarios"))
        .env("DATABASE_PATH", dir.join("db.sqlite"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Ok(profile) = std::env::var("LLVM_PROFILE_FILE") {
        command.env("LLVM_PROFILE_FILE", profile);
    }
    command
}

fn with_fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("scenarios/fixture")).unwrap();
    std::fs::write(dir.path().join("scenarios/fixture/v1.json"), FIXTURE).unwrap();
    dir
}

fn fails_with(command: &mut Command, message: &str) {
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(message), "{stderr}");
}

#[test]
fn without_configuration_it_says_what_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    fails_with(
        command(dir.path()).env_remove("SCENARIOS_DIR"),
        "SCENARIOS_DIR must be set",
    );
}

#[test]
fn a_startup_error_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("scenarios")).unwrap();
    fails_with(&mut command(dir.path()), "no scenario files in");
}

#[test]
fn a_bad_port_is_reported() {
    let dir = with_fixture();
    fails_with(
        command(dir.path()).env("PORT", "eighty"),
        "PORT must be a port number",
    );
}

#[tokio::test]
async fn it_serves_the_api_on_port() {
    let dir = with_fixture();
    let port = free_port();
    let _server = Running(
        command(dir.path())
            .env("PORT", port.to_string())
            .spawn()
            .unwrap(),
    );
    let url = format!("http://127.0.0.1:{port}/api/v1/players");
    let client = reqwest::Client::new();
    for _ in 0..100 {
        if let Ok(response) = client.post(&url).send().await {
            assert_eq!(response.status(), 201);
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the server never answered on port {port}");
}
