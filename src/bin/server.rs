use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::ws::{Message as WsMessage, WebSocket};
use axum::{
    extract::{Path, State, WebSocketUpgrade},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Json, Router,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
use std::{
    net::SocketAddr,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    community: Arc<RwLock<Community>>,
    events: broadcast::Sender<Event>,
    db: PgPool,
    jwt_secret: Arc<String>,
}

#[derive(Default)]
struct Community {
    channels: Vec<Channel>,
    messages: Vec<Message>,
}

#[derive(Clone, Serialize)]
struct Channel {
    id: Uuid,
    name: String,
    kind: String,
}

#[derive(Clone, Serialize)]
struct Message {
    id: Uuid,
    channel_id: Uuid,
    author: String,
    body: String,
    created_at: String,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", content = "data")]
enum Event {
    MessageCreated(Message),
}

#[derive(Deserialize)]
struct CreateMessage {
    author: String,
    body: String,
}

#[derive(Deserialize)]
struct SignupRequest {
    email: String,
    password: String,
    country: String,
    terms_accepted: bool,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct AuthResponse {
    token: String,
    user: PublicUser,
}

#[derive(Serialize)]
struct PublicUser {
    id: Uuid,
    email: String,
    country: String,
    display_name: String,
    username: String,
    status_message: String,
    presence: String,
    phone: String,
    about_me: String,
    banner_url: String,
}

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    country: String,
    display_name: String,
    username: String,
    status_message: String,
    presence: String,
    phone: String,
    about_me: String,
    banner_url: String,
}

#[derive(Deserialize)]
struct UpdateProfileRequest {
    display_name: String,
    username: String,
    phone: String,
    about_me: String,
    banner_url: String,
}

#[derive(Deserialize)]
struct UpdatePasswordRequest {
    current_password: String,
    new_password: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    exp: u64,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = std::env::var("VICINITY_JWT_SECRET").expect("VICINITY_JWT_SECRET must be set");
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("connect to PostgreSQL");
    initialize_database(&db)
        .await
        .expect("initialize Vicinity database");
    let (events, _) = broadcast::channel(256);
    let general = Channel {
        id: Uuid::new_v4(),
        name: "general".into(),
        kind: "text".into(),
    };
    let announcements = Channel {
        id: Uuid::new_v4(),
        name: "announcements".into(),
        kind: "text".into(),
    };
    let state = AppState {
        community: Arc::new(RwLock::new(Community {
            channels: vec![general, announcements],
            messages: Vec::new(),
        })),
        events,
        db,
        jwt_secret: Arc::new(jwt_secret),
    };
    let app = Router::new()
        .route("/", get(home))
        .route("/api/health", get(health))
        .route("/api/auth/signup", axum::routing::post(signup))
        .route("/api/auth/login", axum::routing::post(login))
        .route("/api/auth/me", get(me))
        .route("/api/auth/me/profile", axum::routing::put(update_profile))
        .route("/api/auth/me/password", axum::routing::put(update_password))
        .route("/api/channels", get(list_channels))
        .route(
            "/api/channels/:channel_id/messages",
            get(list_messages).post(create_message),
        )
        .route("/ws", get(websocket))
        .layer(CorsLayer::permissive())
        .with_state(state);
    let port = std::env::var("SERVER_PORT")
        .or_else(|_| std::env::var("PORT"))
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8787);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Vicinity API listening on {address}");
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind server port");
    axum::serve(listener, app).await.expect("run server");
}

async fn initialize_database(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY, email TEXT NOT NULL UNIQUE, password_hash TEXT NOT NULL, country TEXT NOT NULL, display_name TEXT NOT NULL DEFAULT '', username TEXT NOT NULL DEFAULT '', status_message TEXT NOT NULL DEFAULT '', presence TEXT NOT NULL DEFAULT 'online', phone TEXT NOT NULL DEFAULT '', about_me TEXT NOT NULL DEFAULT '', profile_picture_url TEXT NOT NULL DEFAULT '', banner_url TEXT NOT NULL DEFAULT '', created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())").execute(db).await?;
    for statement in [
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS display_name TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS username TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS status_message TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS presence TEXT NOT NULL DEFAULT 'online'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS phone TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS about_me TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_picture_url TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS banner_url TEXT NOT NULL DEFAULT ''",
    ] {
        sqlx::query(statement).execute(db).await?;
    }
    Ok(())
}

async fn signup(
    State(state): State<AppState>,
    Json(input): Json<SignupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, String)> {
    let email = input.email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 254 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Enter a valid email address".into(),
        ));
    }
    if input.password.chars().count() < 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password must contain at least 8 characters".into(),
        ));
    }
    if input.country.trim().is_empty() || !input.terms_accepted {
        return Err((
            StatusCode::BAD_REQUEST,
            "Country and terms acceptance are required".into(),
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(input.password.as_bytes(), &salt)
        .map_err(internal_error)?
        .to_string();
    let user = UserRow {
        id: Uuid::new_v4(),
        email: email.clone(),
        password_hash: hash,
        country: input.country.trim().to_owned(),
        display_name: email.split('@').next().unwrap_or("Vicinity member").to_owned(),
        username: email.split('@').next().unwrap_or("member").to_owned(),
        status_message: String::new(),
        presence: "online".into(),
        phone: String::new(),
        about_me: String::new(),
        banner_url: String::new(),
    };
    let result = sqlx::query(
        "INSERT INTO users (id, email, password_hash, country, display_name, username, status_message, presence) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(user.id)
    .bind(&user.email)
    .bind(&user.password_hash)
    .bind(&user.country)
    .bind(&user.display_name)
    .bind(&user.username)
    .bind(&user.status_message)
    .bind(&user.presence)
    .execute(&state.db)
    .await;
    if let Err(error) = result {
        if error.to_string().contains("duplicate key") {
            return Err((
                StatusCode::CONFLICT,
                "An account with this email already exists".into(),
            ));
        }
        return Err(internal_error(error));
    }
    Ok((
        StatusCode::CREATED,
        Json(auth_response(&user, &state.jwt_secret)?),
    ))
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let email = input.email.trim().to_lowercase();
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::UNAUTHORIZED, "Invalid email or password".into()))?;
    let parsed = PasswordHash::new(&user.password_hash).map_err(internal_error)?;
    Argon2::default()
        .verify_password(input.password.as_bytes(), &parsed)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid email or password".into()))?;
    Ok(Json(auth_response(&user, &state.jwt_secret)?))
}

async fn me(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or((StatusCode::UNAUTHORIZED, "Missing bearer token".into()))?;
    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token".into()))?
    .claims;
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url FROM users WHERE id = $1",
    )
    .bind(Uuid::parse_str(&claims.sub).map_err(internal_error)?)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::UNAUTHORIZED, "User not found".into()))?;
    Ok(Json(PublicUser {
        id: user.id,
        email: user.email,
        country: user.country,
        display_name: user.display_name,
        username: user.username,
        status_message: user.status_message,
        presence: user.presence,
        phone: user.phone,
        about_me: user.about_me,
        banner_url: user.banner_url,
    }))
}

async fn update_password(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(input): Json<UpdatePasswordRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or((StatusCode::UNAUTHORIZED, "Missing bearer token".into()))?;
    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token".into()))?
    .claims;
    let user_id = Uuid::parse_str(&claims.sub).map_err(internal_error)?;
    if input.new_password.chars().count() < 12 {
        return Err((
            StatusCode::BAD_REQUEST,
            "New password must contain at least 12 characters".into(),
        ));
    }
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::UNAUTHORIZED, "User not found".into()))?;
    let parsed = PasswordHash::new(&user.password_hash).map_err(internal_error)?;
    Argon2::default()
        .verify_password(input.current_password.as_bytes(), &parsed)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Current password is incorrect".into()))?;
    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(input.new_password.as_bytes(), &salt)
        .map_err(internal_error)?
        .to_string();
    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(new_hash)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn update_profile(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(input): Json<UpdateProfileRequest>,
) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or((StatusCode::UNAUTHORIZED, "Missing bearer token".into()))?;
    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token".into()))?
    .claims;
    let user_id = Uuid::parse_str(&claims.sub).map_err(internal_error)?;
    let display_name = input.display_name.trim();
    let username = input.username.trim();
    if display_name.is_empty() || username.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Display name and username are required".into()));
    }
    sqlx::query("UPDATE users SET display_name = $1, username = $2, phone = $3, about_me = $4, banner_url = $5 WHERE id = $6")
        .bind(display_name)
        .bind(username)
        .bind(input.phone.trim())
        .bind(input.about_me.trim())
        .bind(input.banner_url.trim())
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(PublicUser {
        id: user.id,
        email: user.email,
        country: user.country,
        display_name: user.display_name,
        username: user.username,
        status_message: user.status_message,
        presence: user.presence,
        phone: user.phone,
        about_me: user.about_me,
        banner_url: user.banner_url,
    }))
}

fn auth_response(user: &UserRow, secret: &str) -> Result<AuthResponse, (StatusCode, String)> {
    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(internal_error)?
        .as_secs()
        + 60 * 60 * 24 * 30;
    let token = encode(
        &Header::default(),
        &Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            exp,
        },
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(internal_error)?;
    Ok(AuthResponse {
        token,
        user: PublicUser {
            id: user.id,
            email: user.email.clone(),
            country: user.country.clone(),
            display_name: user.display_name.clone(),
            username: user.username.clone(),
            status_message: user.status_message.clone(),
            presence: user.presence.clone(),
            phone: user.phone.clone(),
            about_me: user.about_me.clone(),
            banner_url: user.banner_url.clone(),
        },
    })
}

fn internal_error<E: std::fmt::Display>(error: E) -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("Server error: {error}"),
    )
}

async fn home() -> Html<&'static str> {
    Html("<!doctype html><html><head><meta charset='utf-8'><title>Vicinity Server</title><style>body{font-family:system-ui;margin:4rem;color:#17131f;background:#f5f1ff}main{max-width:640px;margin:auto;background:white;padding:2rem;border-radius:20px;border:1px solid #e8e1f2}code{color:#5b2acb}</style></head><body><main><h1>Vicinity server is running</h1><p>Realtime backend online. Try <code>/api/health</code> or <code>/api/channels</code>.</p></main></body></html>")
}

async fn health() -> Json<serde_json::Value> {
    Json(
        serde_json::json!({ "name": "vicinity", "status": "ok", "features": ["channels", "messages", "realtime"] }),
    )
}

async fn list_channels(State(state): State<AppState>) -> Json<Vec<Channel>> {
    Json(state.community.read().await.channels.clone())
}

async fn list_messages(
    State(state): State<AppState>,
    Path(channel_id): Path<Uuid>,
) -> Json<Vec<Message>> {
    let messages = state
        .community
        .read()
        .await
        .messages
        .iter()
        .filter(|m| m.channel_id == channel_id)
        .cloned()
        .collect();
    Json(messages)
}

async fn create_message(
    State(state): State<AppState>,
    Path(channel_id): Path<Uuid>,
    Json(input): Json<CreateMessage>,
) -> Result<(StatusCode, Json<Message>), (StatusCode, String)> {
    if input.body.trim().is_empty() || input.body.len() > 4_000 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Message must contain 1–4000 characters".into(),
        ));
    }
    let exists = state
        .community
        .read()
        .await
        .channels
        .iter()
        .any(|channel| channel.id == channel_id);
    if !exists {
        return Err((StatusCode::NOT_FOUND, "Channel not found".into()));
    }
    let message = Message {
        id: Uuid::new_v4(),
        channel_id,
        author: input.author.trim().to_owned(),
        body: input.body.trim().to_owned(),
        created_at: chrono_now(),
    };
    state.community.write().await.messages.push(message.clone());
    let _ = state.events.send(Event::MessageCreated(message.clone()));
    Ok((StatusCode::CREATED, Json(message)))
}

async fn websocket(State(state): State<AppState>, upgrade: WebSocketUpgrade) -> impl IntoResponse {
    upgrade.on_upgrade(move |socket| websocket_session(socket, state.events.subscribe()))
}

async fn websocket_session(mut socket: WebSocket, mut events: broadcast::Receiver<Event>) {
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(event) => if socket.send(WsMessage::Text(serde_json::to_string(&event).unwrap().into())).await.is_err() { break },
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            },
            incoming = socket.recv() => if incoming.is_none() { break },
        }
    }
}

fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}
