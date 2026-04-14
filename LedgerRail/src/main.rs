mod api;
mod callback;
mod config;
mod db;
mod model;
mod observability;
mod provider;
mod queue;
mod reconcile;
mod worker;
use std::{ fs, sync::Arc };
use api::{ router, AppState };
use axum::serve;
use callback::CallbackClient;
use db::Database;
use provider::FakeProvider;
use queue::Queue;
use tokio::net::TcpListener;
use worker::Worker;
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    fs::create_dir_all("data")?;
    let db = Database::new(config::DB_PATH);
    db.init()?;
    let queue = Queue::new(db.clone());
    let state = Arc::new(AppState {
        db: db.clone(),
        queue: queue.clone(),
    });
    let worker = Arc::new(Worker {
        db: db.clone(),
        queue,
        provider: FakeProvider::default(),
        callback: CallbackClient::default(),
    });
    tokio::spawn(worker.run_forever());
    let listener = TcpListener::bind(config::APP_HOST).await?;
    println!("[main] server_started addr={}", config::APP_HOST);
    serve(listener, router(state)).await?;
    Ok(())
}
