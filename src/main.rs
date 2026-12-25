mod calc;
mod db;
mod handlers;
mod pages;

use axum::{extract::DefaultBodyLimit, routing::{get, post}, Router};
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    std::fs::create_dir_all("uploads").expect("не удалось создать папку uploads");

    let conn = rusqlite::Connection::open("nutrition.db").expect("не удалось открыть базу");
    db::init(&conn).expect("ошибка инициализации базы");

    let state: handlers::AppState = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/", get(handlers::home))
        .route("/api/health", get(|| async {
            axum::Json(serde_json::json!({
                "ok": true,
                "service": "nutrition",
                "db": { "status": "connected" }
            }))
        }))
        .route("/day/{date}", get(handlers::day))
        .route("/years", get(handlers::years))
        .route("/year/{year}", get(handlers::year))
        .route("/month/{ym}", get(handlers::month))
        .route("/week/{yw}", get(handlers::week))
        .route("/add", post(handlers::add))
        .route("/delete/{id}", post(handlers::delete))
        .route("/settings", get(handlers::settings_get).post(handlers::settings_post))
        .route("/weight", post(handlers::weight_post))
        .route("/api/charts", get(handlers::charts_json))
        .route("/api/weight", get(handlers::weight_json))
        .route("/api/kcal7", get(handlers::kcal7_json))
        .route("/sw.js", get(handlers::service_worker))
        .route("/compare", get(handlers::compare_get).post(handlers::compare_post))
        .nest_service("/uploads", tower_http::services::ServeDir::new("uploads"))
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024))
        .with_state(state);

    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Сервер запущен: http://{addr}");
    axum::serve(listener, app).await.unwrap();
}