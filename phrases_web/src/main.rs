use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteConnectOptions, FromRow, SqlitePool};
use std::{env, net::SocketAddr, str::FromStr};

const INDEX_HTML: &str = include_str!("../static/index.html");

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
}

#[derive(Debug, Serialize, FromRow)]
struct Phrase {
    id: i64,
    content: String,
    created_at: String,
}

#[derive(Deserialize)]
struct PhraseInput {
    content: String,
}

#[derive(Serialize)]
struct ApiError {
    error: String,
}

type ApiResult<T> = Result<Json<T>, (StatusCode, Json<ApiError>)>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:phrases.db?mode=rwc".to_string());
    let options = SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS phrases (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(&pool)
    .await?;

    let app = Router::new()
        .route("/", get(index))
        .route("/api/phrases", get(list_phrases).post(create_phrase))
        .route("/api/phrases/{id}", axum::routing::put(update_phrase).delete(delete_phrase))
        .with_state(AppState { pool });

    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Servidor disponível em http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn list_phrases(State(state): State<AppState>) -> ApiResult<Vec<Phrase>> {
    let phrases = sqlx::query_as::<_, Phrase>(
        "SELECT id, content, created_at FROM phrases ORDER BY id DESC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(phrases))
}

async fn create_phrase(
    State(state): State<AppState>,
    Json(input): Json<PhraseInput>,
) -> Result<(StatusCode, Json<Phrase>), (StatusCode, Json<ApiError>)> {
    let content = validate_content(input.content)?;
    let phrase = sqlx::query_as::<_, Phrase>(
        "INSERT INTO phrases (content) VALUES (?) RETURNING id, content, created_at",
    )
    .bind(content)
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok((StatusCode::CREATED, Json(phrase)))
}

async fn update_phrase(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<PhraseInput>,
) -> ApiResult<Phrase> {
    let content = validate_content(input.content)?;
    let phrase = sqlx::query_as::<_, Phrase>(
        "UPDATE phrases SET content = ? WHERE id = ? RETURNING id, content, created_at",
    )
    .bind(content)
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "Frase não encontrada."))?;

    Ok(Json(phrase))
}

async fn delete_phrase(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let result = sqlx::query("DELETE FROM phrases WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    if result.rows_affected() == 0 {
        return Err(api_error(StatusCode::NOT_FOUND, "Frase não encontrada."));
    }

    Ok(StatusCode::NO_CONTENT)
}

fn validate_content(content: String) -> Result<String, (StatusCode, Json<ApiError>)> {
    let content = content.trim().to_string();
    if content.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Escreva uma frase antes de salvar.",
        ));
    }
    if content.chars().count() > 500 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "A frase deve ter no máximo 500 caracteres.",
        ));
    }
    Ok(content)
}

fn internal_error(error: sqlx::Error) -> (StatusCode, Json<ApiError>) {
    eprintln!("Erro no banco de dados: {error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Não foi possível acessar as frases.",
    )
}

fn api_error(status: StatusCode, message: &str) -> (StatusCode, Json<ApiError>) {
    (
        status,
        Json(ApiError {
            error: message.to_string(),
        }),
    )
}