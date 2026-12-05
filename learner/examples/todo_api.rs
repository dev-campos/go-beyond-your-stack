use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Task {
    title: String,
}

#[derive(Deserialize)]
struct NewTask {
    title: String,
}

type Tasks = Arc<Mutex<Vec<Task>>>;

fn validate_title(title: &str) -> Result<&str, StatusCode> {
    let title = title.trim();
    if title.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(title)
}

async fn create(
    State(tasks): State<Tasks>,
    Json(input): Json<NewTask>,
) -> Result<(StatusCode, Json<Task>), StatusCode> {
    let task = Task {
        title: validate_title(&input.title)?.to_owned(),
    };
    tasks
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .push(task.clone());
    Ok((StatusCode::CREATED, Json(task)))
}

async fn list(State(tasks): State<Tasks>) -> Result<Json<Vec<Task>>, StatusCode> {
    let snapshot = tasks
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .clone();
    Ok(Json(snapshot))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/tasks", get(list).post(create))
        .with_state(Tasks::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    println!("To-do API is running at http://127.0.0.1:3001");
    axum::serve(listener, app).await
}
