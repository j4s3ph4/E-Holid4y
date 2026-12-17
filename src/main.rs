use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::{SqliteConnectOptions, SqlitePoolOptions}, SqlitePool};
use std::{env, net::SocketAddr, str::FromStr, time::Duration};
use tower_http::{compression::CompressionLayer, services::ServeDir, trace::TraceLayer};
use tracing::{error, info};
use uuid::Uuid;

#[derive(Clone)]
struct AppState { db: SqlitePool }

#[derive(Serialize)]
struct Holiday {
    id: &'static str,
    name: &'static str,
    emoji: &'static str,
    greeting: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
struct CardInput {
    to: String,
    from: String,
    msg: String,
    holiday: String,
    bg: String,
    text_color: String,
    font: String,
    emoji: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GenReq { holiday: String, to: String, tone: String, lang: String }

#[derive(Serialize)]
struct ApiError { error: &'static str }

fn clean_text(value: &str, max: usize) -> bool {
    !value.trim().is_empty()
        && value.chars().count() <= max
        && !value.chars().any(char::is_control)
}

fn valid_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn valid_card(card: &CardInput) -> bool {
    clean_text(&card.to, 80)
        && clean_text(&card.from, 80)
        && clean_text(&card.msg, 1200)
        && clean_text(&card.holiday, 40)
        && valid_color(&card.bg)
        && valid_color(&card.text_color)
        && ["Georgia", "Arial", "cursive", "system-ui"].contains(&card.font.as_str())
        && card.emoji.chars().count() <= 32
}

fn holidays_data() -> Vec<Holiday> {
    vec![
        Holiday { id: "christmas", name: "Christmas", emoji: "🎄", greeting: "Merry Christmas!" },
        Holiday { id: "newyear", name: "New Year", emoji: "🎆", greeting: "Happy New Year!" },
        Holiday { id: "eid", name: "Eid", emoji: "🌙", greeting: "Eid Mubarak!" },
        Holiday { id: "diwali", name: "Diwali", emoji: "🪔", greeting: "Happy Diwali!" },
        Holiday { id: "halloween", name: "Halloween", emoji: "🎃", greeting: "Happy Halloween!" },
        Holiday { id: "valentine", name: "Valentine's Day", emoji: "❤️", greeting: "With love!" },
        Holiday { id: "easter", name: "Easter", emoji: "🐣", greeting: "Happy Easter!" },
        Holiday { id: "birthday", name: "Birthday", emoji: "🎂", greeting: "Happy Birthday!" },
        Holiday { id: "wedding", name: "Wedding", emoji: "💍", greeting: "Congratulations!" },
        Holiday { id: "graduation", name: "Graduation", emoji: "🎓", greeting: "You did it!" },
        Holiday { id: "mothers_day", name: "Mother's Day", emoji: "🌸", greeting: "Happy Mother's Day!" },
        Holiday { id: "fathers_day", name: "Father's Day", emoji: "👔", greeting: "Happy Father's Day!" },
        Holiday { id: "independence_ng", name: "Nigeria Independence", emoji: "🇳🇬", greeting: "Happy Independence Day!" },
        Holiday { id: "ramadan", name: "Ramadan", emoji: "☪️", greeting: "Ramadan Kareem!" },
        Holiday { id: "thanksgiving", name: "Thanksgiving", emoji: "🦃", greeting: "Happy Thanksgiving!" },
        Holiday { id: "apology", name: "A little apology", emoji: "🥺", greeting: "I'm sorry." },
        Holiday { id: "goodluck", name: "Good Luck", emoji: "🍀", greeting: "Good luck!" },
        Holiday { id: "getwell", name: "Get Well Soon", emoji: "💐", greeting: "Get well soon!" },
    ]
}

async fn holidays() -> Json<Vec<Holiday>> {
    Json(holidays_data())
}

async fn generate(
    Json(req): Json<GenReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ApiError>)> {
    if !clean_text(&req.to, 80) || !clean_text(&req.holiday, 40) {
        return Err((StatusCode::BAD_REQUEST, Json(ApiError {
            error: "Please enter a valid name and occasion.",
        })));
    }

    let templates = match req.tone.as_str() {
        "funny" => vec![
            format!("{}, wishing you premium enjoyment, good food and absolutely zero wahala this {}!", req.to, req.holiday),
            format!("May your bills be small, your blessings be loud and your snacks never finish. Happy {}!", req.holiday),
        ],
        "emotional" => vec![
            format!("Dear {}, may this season remind you how deeply valued and loved you are. Wishing you peace, joy and beautiful moments this {}.", req.to, req.holiday),
            format!("{}, thank you for being part of my story. I hope this {} brings you comfort, hope and countless reasons to smile.", req.to, req.holiday),
        ],
        "formal" => vec![
            format!("Dear {}, wishing you and your loved ones a joyful {} filled with peace, good health and prosperity.", req.to, req.holiday),
        ],
        _ => vec![
            format!("Happy {}, {}! Wishing you happiness, good health and wonderful memories.", req.holiday, req.to),
        ],
    };

    let mut message = templates[rand::random::<usize>() % templates.len()].clone();
    if req.lang == "pidgin" {
        message.push_str(" No wahala, better days dey ahead. Enjoy yourself!");
    }
    Ok(Json(serde_json::json!({ "message": message })))
}

async fn save(
    State(state): State<AppState>,
    Json(card): Json<CardInput>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ApiError>)> {
    if !valid_card(&card) {
        return Err((StatusCode::BAD_REQUEST, Json(ApiError {
            error: "Card data is invalid or exceeds allowed limits.",
        })));
    }

    let id = Uuid::new_v4().simple().to_string();
    let payload = serde_json::to_string(&card).map_err(|_| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError {
            error: "Could not save card.",
        }))
    })?;

    sqlx::query("INSERT INTO cards (id, payload, created_at) VALUES (?, ?, unixepoch())")
        .bind(&id)
        .bind(payload)
        .execute(&state.db)
        .await
        .map_err(|e| {
            error!("database insert failed: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError {
                error: "Could not save card.",
            }))
        })?;

    Ok(Json(serde_json::json!({ "id": id })))
}

async fn get_card(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    if id.len() != 32 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err((StatusCode::NOT_FOUND, Json(ApiError { error: "Card not found." })));
    }

    let row: Option<(String,)> = sqlx::query_as("SELECT payload FROM cards WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| {
            error!("database read failed: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError {
                error: "Could not load card.",
            }))
        })?;

    match row {
        Some((payload,)) => {
            let card: CardInput = serde_json::from_str(&payload).map_err(|_| {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError {
                    error: "Saved card is unreadable.",
                }))
            })?;
            Ok((StatusCode::OK, Json(card)).into_response())
        }
        None => Err((StatusCode::NOT_FOUND, Json(ApiError { error: "Card not found." }))),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| {
            "holiday_card_studio=info,tower_http=info".into()
        }))
        .init();

    let db_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/holiday-cards.db".into());

    let db_path = db_url
        .strip_prefix("sqlite://")
        .ok_or("DATABASE_URL must use the sqlite:// scheme")?;
    if let Some(parent) = std::path::Path::new(db_path).parent() {
        if !parent.as_os_str().is_empty() {
            tokio::fs::create_dir_all(parent).await?;
        }
    }

    let sqlite_options = SqliteConnectOptions::from_str(&db_url)?
        .create_if_missing(true)
        .foreign_keys(true);

    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(sqlite_options)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS cards (
            id TEXT PRIMARY KEY,
            payload TEXT NOT NULL,
            created_at INTEGER NOT NULL
        )",
    )
    .execute(&db)
    .await?;

    let state = AppState { db };
    let app = Router::new()
        .route("/api/health", get(|| async {
            Json(serde_json::json!({ "status": "ok" }))
        }))
        .route("/api/holidays", get(holidays))
        .route("/api/generate", post(generate))
        .route("/api/save", post(save))
        .route("/api/card/:id", get(get_card))
        .nest_service("/", ServeDir::new("static").append_index_html_on_directories(true))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(tower_http::limit::RequestBodyLimitLayer::new(32 * 1024))
        .with_state(state);

    let addr: SocketAddr = format!(
        "{}:{}",
        env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into()),
        env::var("PORT").unwrap_or_else(|_| "3000".into())
    ).parse()?;

    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("Holiday Card Studio listening on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_card() -> CardInput {
        CardInput {
            to: "A friend".into(),
            from: "Me".into(),
            msg: "Happy holidays!".into(),
            holiday: "christmas".into(),
            bg: "#112233".into(),
            text_color: "#ffffff".into(),
            font: "Georgia".into(),
            emoji: "🎄 ✨".into(),
        }
    }

    #[test]
    fn accepts_valid_card() {
        assert!(valid_card(&sample_card()));
    }

    #[test]
    fn rejects_invalid_hex_colour() {
        let mut card = sample_card();
        card.bg = "red".into();
        assert!(!valid_card(&card));
    }

    #[test]
    fn rejects_oversized_message() {
        let mut card = sample_card();
        card.msg = "x".repeat(1201);
        assert!(!valid_card(&card));
    }

    #[test]
    fn rejects_control_characters() {
        let mut card = sample_card();
        card.to = "Friend\\nInjected".into();
        assert!(!valid_card(&card));
    }
}
