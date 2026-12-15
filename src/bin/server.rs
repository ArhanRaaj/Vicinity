use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::ws::{Message as WsMessage, WebSocket};
use axum::{
    body::Bytes,
    extract::{Path, Query, State, WebSocketUpgrade},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
    routing::{delete, get, post, put},
    Json, Router,
};
use base64::Engine as _;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    events: broadcast::Sender<Event>,
    db: PgPool,
    jwt_secret: Arc<String>,
    started_at: Instant,
    ws_connections: Arc<AtomicU64>,
    rate_limits: Arc<RwLock<HashMap<Uuid, Vec<u64>>>>,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct ChannelRow {
    id: Uuid,
    community_id: Uuid,
    name: String,
    category: String,
    kind: String,
    topic: String,
    slow_mode_secs: i32,
    is_private: bool,
    is_nsfw: bool,
    position: i32,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct CommunityRow {
    id: Uuid,
    name: String,
    description: String,
    icon_color: String,
    banner_color: String,
    owner_id: Uuid,
    verification_level: String,
    blocked_words: String,
    block_links: bool,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct RoleRow {
    id: Uuid,
    community_id: Uuid,
    name: String,
    color: String,
    position: i32,
    permissions_json: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct MemberRow {
    community_id: Uuid,
    user_id: Uuid,
    display_name: String,
    username: String,
    presence: String,
    role_ids_json: String,
    timed_out_until: i64,
    banned: bool,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct MessageRow {
    id: Uuid,
    channel_id: Uuid,
    community_id: Uuid,
    author_id: Option<Uuid>,
    author: String,
    author_handle: String,
    body: String,
    reply_to_id: Option<Uuid>,
    pinned: bool,
    edited_at: String,
    attachments_json: String,
    reactions_json: String,
    poll_json: String,
    thread_replies_json: String,
    created_at: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct AuditLogRow {
    id: Uuid,
    community_id: Uuid,
    actor: String,
    action: String,
    target: String,
    created_at: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct ReportRow {
    id: Uuid,
    community_id: Uuid,
    reporter_id: Uuid,
    target: String,
    reason: String,
    status: String,
    created_at: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: Uuid,
    device_name: String,
    last_active: String,
    revoked: bool,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct FriendshipRow {
    id: Uuid,
    user_id: Uuid,
    friend_email: String,
    friend_name: String,
    friend_handle: String,
    status: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct DmThreadRow {
    id: Uuid,
    owner_id: Uuid,
    title: String,
    is_group: bool,
    members_json: String,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
struct DmMessageRow {
    id: Uuid,
    thread_id: Uuid,
    author_name: String,
    author_handle: String,
    body: String,
    attachments_json: String,
    read_by_json: String,
    created_at: String,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", content = "data")]
enum Event {
    MessageCreated(MessageRow),
    MessageUpdated(MessageRow),
    MessageDeleted { id: Uuid, channel_id: Uuid },
    ChannelCreated(ChannelRow),
    PresenceUpdated { user_id: Uuid, presence: String, status_message: String },
    TypingStarted { channel_id: Uuid, username: String },
}

#[derive(Deserialize)]
struct CreateMessage {
    #[serde(default)]
    author: String,
    body: String,
    #[serde(default)]
    reply_to_id: Option<Uuid>,
    #[serde(default)]
    attachments_json: String,
    #[serde(default)]
    poll_json: String,
}

#[derive(Deserialize)]
struct EditMessage {
    body: String,
}

#[derive(Deserialize)]
struct ReactRequest {
    emoji: String,
}

#[derive(Deserialize)]
struct VoteRequest {
    option_index: usize,
}

#[derive(Deserialize)]
struct SignupRequest {
    email: String,
    password: String,
    country: String,
    terms_accepted: bool,
    #[serde(default)]
    device_name: String,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
    #[serde(default)]
    device_name: String,
}

#[derive(Deserialize)]
struct PasswordResetRequest {
    email: String,
    new_password: String,
    reset_code: String,
}

#[derive(Deserialize)]
struct VerifyEmailRequest {
    code: String,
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
    email_verified: bool,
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
    email_verified: bool,
    deactivated: bool,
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
struct UpdatePresenceRequest {
    presence: String,
    status_message: String,
}

#[derive(Deserialize)]
struct UpdatePasswordRequest {
    current_password: String,
    new_password: String,
}

#[derive(Deserialize)]
struct CreateCommunityRequest {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    icon_color: String,
    #[serde(default)]
    banner_color: String,
}

#[derive(Deserialize)]
struct UpdateCommunityRequest {
    name: String,
    description: String,
    verification_level: String,
    blocked_words: String,
    block_links: bool,
}

#[derive(Deserialize)]
struct CreateChannelRequest {
    name: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    topic: String,
    #[serde(default)]
    slow_mode_secs: i32,
    #[serde(default)]
    is_private: bool,
    #[serde(default)]
    is_nsfw: bool,
}

#[derive(Deserialize)]
struct CreateRoleRequest {
    name: String,
    color: String,
    permissions_json: String,
    #[serde(default)]
    position: i32,
}

#[derive(Deserialize)]
struct ModerateMemberRequest {
    user_id: Uuid,
    action: String,
    #[serde(default)]
    duration_secs: i64,
    #[serde(default)]
    reason: String,
}

#[derive(Deserialize)]
struct TransferOwnerRequest {
    new_owner_id: Uuid,
}

#[derive(Deserialize)]
struct AssignRolesRequest {
    role_ids_json: String,
}

#[derive(Deserialize)]
struct ThreadReplyRequest {
    body: String,
}

#[derive(Deserialize)]
struct CreateReportRequest {
    community_id: Uuid,
    target: String,
    reason: String,
}

#[derive(Deserialize)]
struct FriendActionRequest {
    email: String,
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct CreateDmRequest {
    title: String,
    is_group: bool,
    members_json: String,
}

#[derive(Deserialize)]
struct CreateDmMessageRequest {
    body: String,
    #[serde(default)]
    attachments_json: String,
}

#[derive(Deserialize)]
struct UploadFileJson {
    filename: String,
    mime_type: String,
    data_base64: String,
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    sid: Option<String>,
    exp: u64,
}

const DEFAULT_COMMUNITY_ID: &str = "00000000-0000-0000-0000-000000000001";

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
    let (events, _) = broadcast::channel(512);
    let state = AppState {
        events,
        db,
        jwt_secret: Arc::new(jwt_secret),
        started_at: Instant::now(),
        ws_connections: Arc::new(AtomicU64::new(0)),
        rate_limits: Arc::new(RwLock::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/", get(home))
        .route("/api/health", get(health))
        .route("/api/metrics", get(metrics))
        .route("/api/auth/signup", post(signup))
        .route("/api/auth/login", post(login))
        .route("/api/auth/password-reset", post(password_reset))
        .route("/api/auth/me", get(me).delete(delete_account))
        .route("/api/auth/me/profile", put(update_profile))
        .route("/api/auth/me/password", put(update_password))
        .route("/api/auth/me/presence", put(update_presence))
        .route("/api/auth/me/verify-email", post(verify_email))
        .route("/api/auth/me/deactivate", post(deactivate_account))
        .route("/api/auth/sessions", get(list_sessions).delete(revoke_other_sessions))
        .route("/api/auth/sessions/:id", delete(revoke_session))
        .route("/api/communities", get(list_communities).post(create_community))
        .route("/api/communities/:id", put(update_community).delete(delete_community))
        .route("/api/communities/:id/join", post(join_community))
        .route("/api/communities/:id/leave", post(leave_community))
        .route("/api/communities/:id/invites", post(create_invite))
        .route("/api/communities/join-invite/:code", post(join_by_invite))
        .route("/api/communities/:id/transfer-owner", post(transfer_ownership))
        .route("/api/communities/:id/members", get(list_members))
        .route("/api/communities/:id/members/:user_id/roles", put(assign_member_roles))
        .route("/api/communities/:id/moderate", post(moderate_member))
        .route("/api/communities/:id/audit-logs", get(list_audit_logs))
        .route("/api/communities/:id/reports", get(list_reports))
        .route("/api/communities/:id/roles", get(list_roles).post(create_role))
        .route("/api/roles/:id", put(update_role).delete(delete_role))
        .route("/api/communities/:id/channels", get(list_community_channels).post(create_channel))
        .route("/api/channels", get(list_channels))
        .route("/api/channels/:id", put(update_channel).delete(delete_channel))
        .route("/api/channels/:channel_id/typing", post(send_typing))
        .route("/api/channels/:channel_id/messages", get(list_messages).post(create_message))
        .route("/api/messages/:id", put(edit_message).delete(delete_message))
        .route("/api/messages/:id/react", post(react_message))
        .route("/api/messages/:id/pin", post(pin_message))
        .route("/api/messages/:id/vote", post(vote_poll))
        .route("/api/messages/:id/thread", post(add_thread_reply))
        .route("/api/search", get(search_messages))
        .route("/api/friends", get(list_friends))
        .route("/api/friends/request", post(request_friend))
        .route("/api/friends/:id/accept", post(accept_friend))
        .route("/api/friends/:id/block", post(block_friend))
        .route("/api/friends/:id", delete(remove_friend))
        .route("/api/dms", get(list_dms).post(create_dm))
        .route("/api/dms/:id/messages", get(list_dm_messages).post(create_dm_message))
        .route("/api/reports", post(create_report))
        .route("/api/files", post(upload_file))
        .route("/api/files/:id", get(download_file))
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
    for stmt in [
        "CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY, email TEXT NOT NULL UNIQUE, password_hash TEXT NOT NULL, country TEXT NOT NULL, display_name TEXT NOT NULL DEFAULT '', username TEXT NOT NULL DEFAULT '', status_message TEXT NOT NULL DEFAULT '', presence TEXT NOT NULL DEFAULT 'online', phone TEXT NOT NULL DEFAULT '', about_me TEXT NOT NULL DEFAULT '', profile_picture_url TEXT NOT NULL DEFAULT '', banner_url TEXT NOT NULL DEFAULT '', email_verified BOOLEAN NOT NULL DEFAULT FALSE, deactivated BOOLEAN NOT NULL DEFAULT FALSE, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS display_name TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS username TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS status_message TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS presence TEXT NOT NULL DEFAULT 'online'",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS phone TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS about_me TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_picture_url TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS banner_url TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS email_verified BOOLEAN NOT NULL DEFAULT FALSE",
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS deactivated BOOLEAN NOT NULL DEFAULT FALSE",
        "CREATE TABLE IF NOT EXISTS sessions (id UUID PRIMARY KEY, user_id UUID NOT NULL, device_name TEXT NOT NULL, last_active TEXT NOT NULL, revoked BOOLEAN NOT NULL DEFAULT FALSE)",
        "CREATE TABLE IF NOT EXISTS communities (id UUID PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', icon_color TEXT NOT NULL DEFAULT '#6366f1', banner_color TEXT NOT NULL DEFAULT '#9b4dff', owner_id UUID NOT NULL, verification_level TEXT NOT NULL DEFAULT 'low', blocked_words TEXT NOT NULL DEFAULT '', block_links BOOLEAN NOT NULL DEFAULT FALSE, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())",
        "CREATE TABLE IF NOT EXISTS community_members (community_id UUID NOT NULL, user_id UUID NOT NULL, role_ids_json TEXT NOT NULL DEFAULT '[]', timed_out_until BIGINT NOT NULL DEFAULT 0, banned BOOLEAN NOT NULL DEFAULT FALSE, PRIMARY KEY (community_id, user_id))",
        "CREATE TABLE IF NOT EXISTS community_invites (code TEXT PRIMARY KEY, community_id UUID NOT NULL, creator_id UUID NOT NULL, uses INT NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS roles (id UUID PRIMARY KEY, community_id UUID NOT NULL, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT '#a855f7', position INT NOT NULL DEFAULT 0, permissions_json TEXT NOT NULL DEFAULT '{}')",
        "CREATE TABLE IF NOT EXISTS channels (id UUID PRIMARY KEY, community_id UUID NOT NULL, name TEXT NOT NULL, category TEXT NOT NULL DEFAULT 'TEXT CHANNELS', kind TEXT NOT NULL DEFAULT 'text', topic TEXT NOT NULL DEFAULT '', slow_mode_secs INT NOT NULL DEFAULT 0, is_private BOOLEAN NOT NULL DEFAULT FALSE, is_nsfw BOOLEAN NOT NULL DEFAULT FALSE, position INT NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS messages (id UUID PRIMARY KEY, channel_id UUID NOT NULL, community_id UUID NOT NULL, author_id UUID, author TEXT NOT NULL, author_handle TEXT NOT NULL DEFAULT '', body TEXT NOT NULL, reply_to_id UUID, pinned BOOLEAN NOT NULL DEFAULT FALSE, edited_at TEXT NOT NULL DEFAULT '', deleted BOOLEAN NOT NULL DEFAULT FALSE, attachments_json TEXT NOT NULL DEFAULT '[]', reactions_json TEXT NOT NULL DEFAULT '[]', poll_json TEXT NOT NULL DEFAULT '', thread_replies_json TEXT NOT NULL DEFAULT '[]', created_at TEXT NOT NULL)",
        "ALTER TABLE messages ADD COLUMN IF NOT EXISTS thread_replies_json TEXT NOT NULL DEFAULT '[]'",
        "CREATE TABLE IF NOT EXISTS audit_logs (id UUID PRIMARY KEY, community_id UUID NOT NULL, actor TEXT NOT NULL, action TEXT NOT NULL, target TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS reports (id UUID PRIMARY KEY, community_id UUID NOT NULL, reporter_id UUID NOT NULL, target TEXT NOT NULL, reason TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'open', created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS friendships (id UUID PRIMARY KEY, user_id UUID NOT NULL, friend_email TEXT NOT NULL, friend_name TEXT NOT NULL, friend_handle TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pending')",
        "CREATE TABLE IF NOT EXISTS dm_threads (id UUID PRIMARY KEY, owner_id UUID NOT NULL, title TEXT NOT NULL, is_group BOOLEAN NOT NULL DEFAULT FALSE, members_json TEXT NOT NULL DEFAULT '[]')",
        "CREATE TABLE IF NOT EXISTS dm_messages (id UUID PRIMARY KEY, thread_id UUID NOT NULL, author_name TEXT NOT NULL, author_handle TEXT NOT NULL, body TEXT NOT NULL, attachments_json TEXT NOT NULL DEFAULT '[]', read_by_json TEXT NOT NULL DEFAULT '[]', created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS attachments (id UUID PRIMARY KEY, uploader_id UUID NOT NULL, filename TEXT NOT NULL, mime_type TEXT NOT NULL, size_bytes INT NOT NULL, data BYTEA NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW())",
    ] {
        sqlx::query(stmt).execute(db).await?;
    }

    // Seed default Vicinity community & core channels if missing
    let default_comm: Uuid = DEFAULT_COMMUNITY_ID.parse().unwrap();
    sqlx::query("INSERT INTO communities (id, name, description, icon_color, banner_color, owner_id) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (id) DO NOTHING")
        .bind(default_comm)
        .bind("Vicinity")
        .bind("Official Victus Cloud community — No Shop. No Orbs. No Nitro. Just community.")
        .bind("#6366f1")
        .bind("#9b4dff")
        .bind(default_comm)
        .execute(db)
        .await?;

    for (idx, (cid, name, cat, kind, topic)) in [
        ("00000000-0000-0000-0000-000000000101", "general", "TEXT CHANNELS", "text", "Everyday community chat and Victus Cloud updates"),
        ("00000000-0000-0000-0000-000000000102", "announcements", "TEXT CHANNELS", "announcement", "Release notes, milestones, and platform news"),
        ("00000000-0000-0000-0000-000000000103", "development", "TEXT CHANNELS", "text", "Engineering discussions, Rust, GPUI, and tooling"),
        ("00000000-0000-0000-0000-000000000201", "Lounge", "VOICE CHANNELS", "voice", "Casual community voice room"),
        ("00000000-0000-0000-0000-000000000202", "Dev Sync", "VOICE CHANNELS", "voice", "Engineering voice sync"),
    ]
    .into_iter()
    .enumerate()
    {
        let ch_id: Uuid = cid.parse().unwrap();
        sqlx::query("INSERT INTO channels (id, community_id, name, category, kind, topic, position) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO NOTHING")
            .bind(ch_id)
            .bind(default_comm)
            .bind(name)
            .bind(cat)
            .bind(kind)
            .bind(topic)
            .bind(idx as i32)
            .execute(db)
            .await?;
    }

    Ok(())
}

async fn authenticate(state: &AppState, headers: &HeaderMap) -> Result<(UserRow, Option<Uuid>), (StatusCode, String)> {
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
    let session_id = claims.sid.as_deref().and_then(|s| Uuid::parse_str(s).ok());
    if let Some(sid) = session_id {
        let revoked: Option<bool> = sqlx::query_scalar("SELECT revoked FROM sessions WHERE id = $1")
            .bind(sid)
            .fetch_optional(&state.db)
            .await
            .map_err(internal_error)?;
        if revoked == Some(true) {
            return Err((StatusCode::UNAUTHORIZED, "Session has been signed out".into()));
        }
    }
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url, email_verified, deactivated FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::UNAUTHORIZED, "User not found".into()))?;
    if user.deactivated {
        return Err((StatusCode::FORBIDDEN, "Account is deactivated".into()));
    }
    Ok((user, session_id))
}

fn to_public(user: &UserRow) -> PublicUser {
    PublicUser {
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
        email_verified: user.email_verified,
    }
}

async fn signup(
    State(state): State<AppState>,
    Json(input): Json<SignupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, String)> {
    let email = input.email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 254 {
        return Err((StatusCode::BAD_REQUEST, "Enter a valid email address".into()));
    }
    if input.password.chars().count() < 8 {
        return Err((StatusCode::BAD_REQUEST, "Password must contain at least 8 characters".into()));
    }
    if input.country.trim().is_empty() || !input.terms_accepted {
        return Err((StatusCode::BAD_REQUEST, "Country and terms acceptance are required".into()));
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
        email_verified: false,
        deactivated: false,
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
            return Err((StatusCode::CONFLICT, "An account with this email already exists".into()));
        }
        return Err(internal_error(error));
    }
    let default_comm: Uuid = DEFAULT_COMMUNITY_ID.parse().unwrap();
    let _ = sqlx::query("INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(default_comm)
        .bind(user.id)
        .execute(&state.db)
        .await;
    let sid = create_session(&state.db, user.id, &input.device_name).await?;
    Ok((StatusCode::CREATED, Json(auth_response(&user, sid, &state.jwt_secret)?)))
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let email = input.email.trim().to_lowercase();
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url, email_verified, deactivated FROM users WHERE email = $1",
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
    if user.deactivated {
        sqlx::query("UPDATE users SET deactivated = FALSE WHERE id = $1")
            .bind(user.id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
    }
    let default_comm: Uuid = DEFAULT_COMMUNITY_ID.parse().unwrap();
    let _ = sqlx::query("INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(default_comm)
        .bind(user.id)
        .execute(&state.db)
        .await;
    let sid = create_session(&state.db, user.id, &input.device_name).await?;
    Ok(Json(auth_response(&user, sid, &state.jwt_secret)?))
}

async fn create_session(db: &PgPool, user_id: Uuid, device_name: &str) -> Result<Uuid, (StatusCode, String)> {
    let sid = Uuid::new_v4();
    let dev = if device_name.trim().is_empty() {
        "Vicinity Desktop"
    } else {
        device_name.trim()
    };
    sqlx::query("INSERT INTO sessions (id, user_id, device_name, last_active) VALUES ($1, $2, $3, $4)")
        .bind(sid)
        .bind(user_id)
        .bind(dev)
        .bind(chrono_now())
        .execute(db)
        .await
        .map_err(internal_error)?;
    Ok(sid)
}

async fn password_reset(
    State(state): State<AppState>,
    Json(input): Json<PasswordResetRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let email = input.email.trim().to_lowercase();
    if input.reset_code.trim().len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Enter the verification reset code".into()));
    }
    if input.new_password.chars().count() < 12 {
        return Err((StatusCode::BAD_REQUEST, "New password must be at least 12 characters".into()));
    }
    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(input.new_password.as_bytes(), &salt)
        .map_err(internal_error)?
        .to_string();
    let updated = sqlx::query("UPDATE users SET password_hash = $1 WHERE email = $2")
        .bind(new_hash)
        .bind(&email)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    if updated.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "No account found for that email".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    Ok(Json(to_public(&user)))
}

async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<UpdateProfileRequest>,
) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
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
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let updated = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url, email_verified, deactivated FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(to_public(&updated)))
}

async fn update_presence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<UpdatePresenceRequest>,
) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let presence = match input.presence.as_str() {
        "online" | "idle" | "dnd" | "invisible" => input.presence.as_str(),
        _ => "online",
    };
    sqlx::query("UPDATE users SET presence = $1, status_message = $2 WHERE id = $3")
        .bind(presence)
        .bind(input.status_message.trim())
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let _ = state.events.send(Event::PresenceUpdated {
        user_id: user.id,
        presence: presence.into(),
        status_message: input.status_message.trim().into(),
    });
    let updated = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url, email_verified, deactivated FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(to_public(&updated)))
}

async fn verify_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<VerifyEmailRequest>,
) -> Result<Json<PublicUser>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    if input.code.trim().len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Enter the 6-digit verification code".into()));
    }
    sqlx::query("UPDATE users SET email_verified = TRUE WHERE id = $1")
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let updated = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, country, display_name, username, status_message, presence, phone, about_me, banner_url, email_verified, deactivated FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(to_public(&updated)))
}

async fn update_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<UpdatePasswordRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    if input.new_password.chars().count() < 12 {
        return Err((StatusCode::BAD_REQUEST, "New password must contain at least 12 characters".into()));
    }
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
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn deactivate_account(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE users SET deactivated = TRUE WHERE id = $1")
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_account(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM sessions WHERE user_id = $1").bind(user.id).execute(&state.db).await.map_err(internal_error)?;
    sqlx::query("DELETE FROM community_members WHERE user_id = $1").bind(user.id).execute(&state.db).await.map_err(internal_error)?;
    sqlx::query("DELETE FROM users WHERE id = $1").bind(user.id).execute(&state.db).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<SessionRow>>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let rows = sqlx::query_as::<_, SessionRow>(
        "SELECT id, user_id, device_name, last_active, revoked FROM sessions WHERE user_id = $1 AND revoked = FALSE",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn revoke_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE sessions SET revoked = TRUE WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn revoke_other_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, current_sid) = authenticate(&state, &headers).await?;
    if let Some(sid) = current_sid {
        sqlx::query("UPDATE sessions SET revoked = TRUE WHERE user_id = $1 AND id <> $2")
            .bind(user.id)
            .bind(sid)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn list_communities(State(state): State<AppState>) -> Result<Json<Vec<CommunityRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, CommunityRow>(
        "SELECT id, name, description, icon_color, banner_color, owner_id, verification_level, blocked_words, block_links FROM communities ORDER BY created_at ASC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_community(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateCommunityRequest>,
) -> Result<(StatusCode, Json<CommunityRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Community name is required".into()));
    }
    let cid = Uuid::new_v4();
    let icon_color = if input.icon_color.is_empty() { "#6366f1" } else { input.icon_color.trim() };
    let banner_color = if input.banner_color.is_empty() { "#9b4dff" } else { input.banner_color.trim() };
    sqlx::query("INSERT INTO communities (id, name, description, icon_color, banner_color, owner_id) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(cid)
        .bind(name)
        .bind(input.description.trim())
        .bind(icon_color)
        .bind(banner_color)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query("INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(cid)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query("INSERT INTO channels (id, community_id, name, category, kind, topic, position) VALUES ($1, $2, 'general', 'TEXT CHANNELS', 'text', 'Welcome to your new community', 0)")
        .bind(Uuid::new_v4())
        .bind(cid)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, cid, &user.username, "community.create", name).await;
    let row = sqlx::query_as::<_, CommunityRow>(
        "SELECT id, name, description, icon_color, banner_color, owner_id, verification_level, blocked_words, block_links FROM communities WHERE id = $1",
    )
    .bind(cid)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_community(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCommunityRequest>,
) -> Result<Json<CommunityRow>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE communities SET name = $1, description = $2, verification_level = $3, blocked_words = $4, block_links = $5 WHERE id = $6")
        .bind(input.name.trim())
        .bind(input.description.trim())
        .bind(input.verification_level.trim())
        .bind(input.blocked_words.trim())
        .bind(input.block_links)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, id, &user.username, "community.update", input.name.trim()).await;
    let row = sqlx::query_as::<_, CommunityRow>(
        "SELECT id, name, description, icon_color, banner_color, owner_id, verification_level, blocked_words, block_links FROM communities WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(row))
}

async fn delete_community(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM communities WHERE id = $1").bind(id).execute(&state.db).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn join_community(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, id, &user.username, "member.join", &user.username).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn leave_community(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM community_members WHERE community_id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let code = format!("VIC-{}", &Uuid::new_v4().to_string()[..6].to_uppercase());
    sqlx::query("INSERT INTO community_invites (code, community_id, creator_id) VALUES ($1, $2, $3)")
        .bind(&code)
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, id, &user.username, "invite.create", &code).await;
    Ok(Json(serde_json::json!({ "code": code, "community_id": id })))
}

async fn join_by_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<CommunityRow>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let cid: Uuid = sqlx::query_scalar("SELECT community_id FROM community_invites WHERE code = $1")
        .bind(code.trim())
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Invalid invite code".into()))?;
    sqlx::query("UPDATE community_invites SET uses = uses + 1 WHERE code = $1")
        .bind(code.trim())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query("INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(cid)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, CommunityRow>(
        "SELECT id, name, description, icon_color, banner_color, owner_id, verification_level, blocked_words, block_links FROM communities WHERE id = $1",
    )
    .bind(cid)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(row))
}

async fn transfer_ownership(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferOwnerRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (actor, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE communities SET owner_id = $1 WHERE id = $2")
        .bind(input.new_owner_id)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(
        &state.db,
        id,
        &actor.username,
        "community.transfer_owner",
        &input.new_owner_id.to_string(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

async fn assign_member_roles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((community_id, user_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<AssignRolesRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (actor, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE community_members SET role_ids_json = $1 WHERE community_id = $2 AND user_id = $3")
        .bind(input.role_ids_json.trim())
        .bind(community_id)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, community_id, &actor.username, "member.roles", &user_id.to_string()).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_members(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<MemberRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, MemberRow>(
        "SELECT m.community_id, m.user_id, u.display_name, u.username, u.presence, m.role_ids_json, m.timed_out_until, m.banned FROM community_members m JOIN users u ON u.id = m.user_id WHERE m.community_id = $1",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn moderate_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<ModerateMemberRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (actor, _) = authenticate(&state, &headers).await?;
    match input.action.as_str() {
        "kick" => {
            sqlx::query("DELETE FROM community_members WHERE community_id = $1 AND user_id = $2")
                .bind(id)
                .bind(input.user_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        "ban" => {
            sqlx::query("UPDATE community_members SET banned = TRUE WHERE community_id = $1 AND user_id = $2")
                .bind(id)
                .bind(input.user_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        "unban" => {
            sqlx::query("UPDATE community_members SET banned = FALSE WHERE community_id = $1 AND user_id = $2")
                .bind(id)
                .bind(input.user_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        "timeout" => {
            let until = now_secs() + input.duration_secs.max(60) as u64;
            sqlx::query("UPDATE community_members SET timed_out_until = $1 WHERE community_id = $2 AND user_id = $3")
                .bind(until as i64)
                .bind(id)
                .bind(input.user_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        _ => return Err((StatusCode::BAD_REQUEST, "Unknown moderation action".into())),
    }
    record_audit(
        &state.db,
        id,
        &actor.username,
        &format!("member.{}", input.action),
        &format!("{} ({})", input.user_id, input.reason.trim()),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_audit_logs(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<AuditLogRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, AuditLogRow>(
        "SELECT id, community_id, actor, action, target, created_at FROM audit_logs WHERE community_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn list_roles(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<RoleRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, RoleRow>(
        "SELECT id, community_id, name, color, position, permissions_json FROM roles WHERE community_id = $1 ORDER BY position ASC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateRoleRequest>,
) -> Result<(StatusCode, Json<RoleRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let rid = Uuid::new_v4();
    sqlx::query("INSERT INTO roles (id, community_id, name, color, position, permissions_json) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(rid)
        .bind(id)
        .bind(input.name.trim())
        .bind(input.color.trim())
        .bind(input.position)
        .bind(input.permissions_json.trim())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, id, &user.username, "role.create", input.name.trim()).await;
    let row = sqlx::query_as::<_, RoleRow>(
        "SELECT id, community_id, name, color, position, permissions_json FROM roles WHERE id = $1",
    )
    .bind(rid)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateRoleRequest>,
) -> Result<Json<RoleRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE roles SET name = $1, color = $2, position = $3, permissions_json = $4 WHERE id = $5")
        .bind(input.name.trim())
        .bind(input.color.trim())
        .bind(input.position)
        .bind(input.permissions_json.trim())
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, RoleRow>(
        "SELECT id, community_id, name, color, position, permissions_json FROM roles WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(row))
}

async fn delete_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM roles WHERE id = $1").bind(id).execute(&state.db).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_channels(State(state): State<AppState>) -> Result<Json<Vec<ChannelRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw, position FROM channels ORDER BY position ASC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn list_community_channels(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<ChannelRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw, position FROM channels WHERE community_id = $1 ORDER BY position ASC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(community_id): Path<Uuid>,
    Json(input): Json<CreateChannelRequest>,
) -> Result<(StatusCode, Json<ChannelRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Channel name is required".into()));
    }
    let id = Uuid::new_v4();
    let category = if input.category.trim().is_empty() { "TEXT CHANNELS" } else { input.category.trim() };
    let kind = if input.kind.trim().is_empty() { "text" } else { input.kind.trim() };
    sqlx::query("INSERT INTO channels (id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)")
        .bind(id)
        .bind(community_id)
        .bind(name)
        .bind(category)
        .bind(kind)
        .bind(input.topic.trim())
        .bind(input.slow_mode_secs)
        .bind(input.is_private)
        .bind(input.is_nsfw)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, community_id, &user.username, "channel.create", name).await;
    let row = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw, position FROM channels WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::ChannelCreated(row.clone()));
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateChannelRequest>,
) -> Result<Json<ChannelRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE channels SET name = $1, topic = $2, slow_mode_secs = $3, is_private = $4, is_nsfw = $5 WHERE id = $6")
        .bind(input.name.trim())
        .bind(input.topic.trim())
        .bind(input.slow_mode_secs)
        .bind(input.is_private)
        .bind(input.is_nsfw)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw, position FROM channels WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(row))
}

async fn delete_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM channels WHERE id = $1").bind(id).execute(&state.db).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_messages(
    State(state): State<AppState>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<Vec<MessageRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE channel_id = $1 AND deleted = FALSE ORDER BY created_at ASC LIMIT 200",
    )
    .bind(channel_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<Uuid>,
    Json(input): Json<CreateMessage>,
) -> Result<(StatusCode, Json<MessageRow>), (StatusCode, String)> {
    let body = input.body.trim();
    if (body.is_empty() && input.attachments_json.is_empty() && input.poll_json.is_empty()) || body.len() > 4_000 {
        return Err((StatusCode::BAD_REQUEST, "Message must contain 1–4000 characters".into()));
    }
    let ch = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, community_id, name, category, kind, topic, slow_mode_secs, is_private, is_nsfw, position FROM channels WHERE id = $1",
    )
    .bind(channel_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::NOT_FOUND, "Channel not found".into()))?;

    let (author_id, author_name, author_handle) = if let Ok((user, _)) = authenticate(&state, &headers).await {
        // Basic per-user rate limit (max 10 msgs / 10s)
        let now = now_secs();
        let mut limits = state.rate_limits.write().await;
        let stamps = limits.entry(user.id).or_default();
        stamps.retain(|&t| now.saturating_sub(t) < 10);
        if stamps.len() >= 10 {
            return Err((StatusCode::TOO_MANY_REQUESTS, "Slow down — rate limit reached".into()));
        }
        stamps.push(now);
        (Some(user.id), user.display_name, format!("@{}", user.username))
    } else {
        (None, input.author.trim().to_owned(), "@member".into())
    };

    // Auto-mod word & link filters
    if let Ok(comm) = sqlx::query_as::<_, CommunityRow>(
        "SELECT id, name, description, icon_color, banner_color, owner_id, verification_level, blocked_words, block_links FROM communities WHERE id = $1",
    )
    .bind(ch.community_id)
    .fetch_one(&state.db)
    .await
    {
        let lower = body.to_lowercase();
        if comm.block_links && (lower.contains("http://") || lower.contains("https://")) {
            return Err((StatusCode::BAD_REQUEST, "Links are blocked by community AutoMod".into()));
        }
        for w in comm.blocked_words.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            if lower.contains(&w.to_lowercase()) {
                return Err((StatusCode::BAD_REQUEST, format!("Message blocked by AutoMod filter ({w})")));
            }
        }
    }

    let msg_id = Uuid::new_v4();
    let attachments = if input.attachments_json.is_empty() { "[]" } else { &input.attachments_json };
    sqlx::query("INSERT INTO messages (id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, attachments_json, reactions_json, poll_json, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, '[]', $10, $11)")
        .bind(msg_id)
        .bind(channel_id)
        .bind(ch.community_id)
        .bind(author_id)
        .bind(&author_name)
        .bind(&author_handle)
        .bind(body)
        .bind(input.reply_to_id)
        .bind(attachments)
        .bind(input.poll_json.trim())
        .bind(chrono_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;

    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(msg_id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageCreated(msg.clone()));
    Ok((StatusCode::CREATED, Json(msg)))
}

async fn edit_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<EditMessage>,
) -> Result<Json<MessageRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE messages SET body = $1, edited_at = $2 WHERE id = $3")
        .bind(input.body.trim())
        .bind(chrono_now())
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageUpdated(msg.clone()));
    Ok(Json(msg))
}

async fn delete_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    let channel_id: Uuid = sqlx::query_scalar("UPDATE messages SET deleted = TRUE WHERE id = $1 RETURNING channel_id")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageDeleted { id, channel_id });
    Ok(StatusCode::NO_CONTENT)
}

async fn react_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<ReactRequest>,
) -> Result<Json<MessageRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    let raw: String = sqlx::query_scalar("SELECT reactions_json FROM messages WHERE id = $1")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let mut reactions: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap_or_default();
    if let Some(found) = reactions.iter_mut().find(|r| r.get("emoji").and_then(|v| v.as_str()) == Some(input.emoji.as_str())) {
        let count = found.get("count").and_then(|v| v.as_u64()).unwrap_or(1) + 1;
        *found = serde_json::json!({ "emoji": input.emoji, "count": count });
    } else {
        reactions.push(serde_json::json!({ "emoji": input.emoji, "count": 1 }));
    }
    sqlx::query("UPDATE messages SET reactions_json = $1 WHERE id = $2")
        .bind(serde_json::to_string(&reactions).unwrap_or_else(|_| "[]".into()))
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageUpdated(msg.clone()));
    Ok(Json(msg))
}

async fn pin_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<MessageRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE messages SET pinned = NOT pinned WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageUpdated(msg.clone()));
    Ok(Json(msg))
}

async fn vote_poll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<VoteRequest>,
) -> Result<Json<MessageRow>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    let raw: String = sqlx::query_scalar("SELECT poll_json FROM messages WHERE id = $1")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let mut poll: serde_json::Value = serde_json::from_str(&raw).map_err(|_| (StatusCode::BAD_REQUEST, "No poll on message".into()))?;
    if let Some(opts) = poll.get_mut("options").and_then(|v| v.as_array_mut()) {
        if let Some(opt) = opts.get_mut(input.option_index) {
            let votes = opt.get("votes").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
            if let Some(obj) = opt.as_object_mut() {
                obj.insert("votes".into(), serde_json::json!(votes));
            }
        }
    }
    sqlx::query("UPDATE messages SET poll_json = $1 WHERE id = $2")
        .bind(serde_json::to_string(&poll).unwrap_or_default())
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageUpdated(msg.clone()));
    Ok(Json(msg))
}

async fn send_typing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(channel_id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let _ = state.events.send(Event::TypingStarted {
        channel_id,
        username: user.display_name,
    });
    Ok(StatusCode::NO_CONTENT)
}

async fn add_thread_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<ThreadReplyRequest>,
) -> Result<Json<MessageRow>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let body = input.body.trim();
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Thread reply cannot be empty".into()));
    }
    let raw: String = sqlx::query_scalar("SELECT thread_replies_json FROM messages WHERE id = $1")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let mut replies: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap_or_default();
    replies.push(serde_json::json!({
        "id": Uuid::new_v4().to_string(),
        "author": user.display_name,
        "author_handle": format!("@{}", user.username),
        "time": chrono_now(),
        "body": body,
    }));
    sqlx::query("UPDATE messages SET thread_replies_json = $1 WHERE id = $2")
        .bind(serde_json::to_string(&replies).unwrap_or_else(|_| "[]".into()))
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let msg = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    let _ = state.events.send(Event::MessageUpdated(msg.clone()));
    Ok(Json(msg))
}

async fn search_messages(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<MessageRow>>, (StatusCode, String)> {
    let pattern = format!("%{}%", query.q.trim());
    let rows = sqlx::query_as::<_, MessageRow>(
        "SELECT id, channel_id, community_id, author_id, author, author_handle, body, reply_to_id, pinned, edited_at, attachments_json, reactions_json, poll_json, thread_replies_json, created_at FROM messages WHERE deleted = FALSE AND (body ILIKE $1 OR author ILIKE $1) ORDER BY created_at DESC LIMIT 50",
    )
    .bind(pattern)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn list_friends(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<FriendshipRow>>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let rows = sqlx::query_as::<_, FriendshipRow>(
        "SELECT id, user_id, friend_email, friend_name, friend_handle, status FROM friendships WHERE user_id = $1",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn request_friend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<FriendActionRequest>,
) -> Result<(StatusCode, Json<FriendshipRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let fid = Uuid::new_v4();
    let email = input.email.trim().to_lowercase();
    let handle = email.split('@').next().unwrap_or("friend").to_owned();
    let name = if input.name.trim().is_empty() { handle.clone() } else { input.name.trim().to_owned() };
    sqlx::query("INSERT INTO friendships (id, user_id, friend_email, friend_name, friend_handle, status) VALUES ($1, $2, $3, $4, $5, 'pending')")
        .bind(fid)
        .bind(user.id)
        .bind(&email)
        .bind(&name)
        .bind(format!("@{handle}"))
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, FriendshipRow>(
        "SELECT id, user_id, friend_email, friend_name, friend_handle, status FROM friendships WHERE id = $1",
    )
    .bind(fid)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn accept_friend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE friendships SET status = 'accepted' WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn block_friend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("UPDATE friendships SET status = 'blocked' WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_friend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    sqlx::query("DELETE FROM friendships WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_dms(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<DmThreadRow>>, (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let rows = sqlx::query_as::<_, DmThreadRow>(
        "SELECT id, owner_id, title, is_group, members_json FROM dm_threads WHERE owner_id = $1",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_dm(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateDmRequest>,
) -> Result<(StatusCode, Json<DmThreadRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO dm_threads (id, owner_id, title, is_group, members_json) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(user.id)
        .bind(input.title.trim())
        .bind(input.is_group)
        .bind(input.members_json.trim())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, DmThreadRow>(
        "SELECT id, owner_id, title, is_group, members_json FROM dm_threads WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn list_dm_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(thread_id): Path<Uuid>,
) -> Result<Json<Vec<DmMessageRow>>, (StatusCode, String)> {
    let _ = authenticate(&state, &headers).await?;
    let rows = sqlx::query_as::<_, DmMessageRow>(
        "SELECT id, thread_id, author_name, author_handle, body, attachments_json, read_by_json, created_at FROM dm_messages WHERE thread_id = $1 ORDER BY created_at ASC LIMIT 200",
    )
    .bind(thread_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn create_dm_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(thread_id): Path<Uuid>,
    Json(input): Json<CreateDmMessageRequest>,
) -> Result<(StatusCode, Json<DmMessageRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let id = Uuid::new_v4();
    let att = if input.attachments_json.is_empty() { "[]" } else { &input.attachments_json };
    sqlx::query("INSERT INTO dm_messages (id, thread_id, author_name, author_handle, body, attachments_json, read_by_json, created_at) VALUES ($1, $2, $3, $4, $5, $6, '[]', $7)")
        .bind(id)
        .bind(thread_id)
        .bind(&user.display_name)
        .bind(format!("@{}", user.username))
        .bind(input.body.trim())
        .bind(att)
        .bind(chrono_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let row = sqlx::query_as::<_, DmMessageRow>(
        "SELECT id, thread_id, author_name, author_handle, body, attachments_json, read_by_json, created_at FROM dm_messages WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn create_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateReportRequest>,
) -> Result<(StatusCode, Json<ReportRow>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO reports (id, community_id, reporter_id, target, reason, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(id)
        .bind(input.community_id)
        .bind(user.id)
        .bind(input.target.trim())
        .bind(input.reason.trim())
        .bind(chrono_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    record_audit(&state.db, input.community_id, &user.username, "report.create", input.target.trim()).await;
    let row = sqlx::query_as::<_, ReportRow>(
        "SELECT id, community_id, reporter_id, target, reason, status, created_at FROM reports WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn list_reports(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<ReportRow>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, ReportRow>(
        "SELECT id, community_id, reporter_id, target, reason, status, created_at FROM reports WHERE community_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn upload_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<UploadFileJson>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let (user, _) = authenticate(&state, &headers).await?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data_base64.trim())
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid base64 file payload".into()))?;
    if bytes.len() > 5 * 1024 * 1024 {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "File exceeds 5 MB limit".into()));
    }
    let id = Uuid::new_v4();
    let size = bytes.len() as i32;
    sqlx::query("INSERT INTO attachments (id, uploader_id, filename, mime_type, size_bytes, data) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(id)
        .bind(user.id)
        .bind(input.filename.trim())
        .bind(input.mime_type.trim())
        .bind(size)
        .bind(bytes)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": id,
            "filename": input.filename.trim(),
            "mime_type": input.mime_type.trim(),
            "size_bytes": size,
            "url": format!("/api/files/{id}")
        })),
    ))
}

async fn download_file(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let row: (String, String, Vec<u8>) = sqlx::query_as("SELECT filename, mime_type, data FROM attachments WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "File not found".into()))?;
    Ok((
        [
            ("content-type", row.1),
            ("content-disposition", format!("inline; filename=\"{}\"", row.0.replace('"', ""))),
        ],
        Bytes::from(row.2),
    ))
}

async fn record_audit(db: &PgPool, community_id: Uuid, actor: &str, action: &str, target: &str) {
    let _ = sqlx::query("INSERT INTO audit_logs (id, community_id, actor, action, target, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(Uuid::new_v4())
        .bind(community_id)
        .bind(actor)
        .bind(action)
        .bind(target)
        .bind(chrono_now())
        .execute(db)
        .await;
}

fn auth_response(user: &UserRow, session_id: Uuid, secret: &str) -> Result<AuthResponse, (StatusCode, String)> {
    let exp = now_secs() + 60 * 60 * 24 * 30;
    let token = encode(
        &Header::default(),
        &Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            sid: Some(session_id.to_string()),
            exp,
        },
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(internal_error)?;
    Ok(AuthResponse {
        token,
        user: to_public(user),
    })
}

fn internal_error<E: std::fmt::Display>(error: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("Server error: {error}"))
}

async fn home() -> Html<&'static str> {
    Html("<!doctype html><html><head><meta charset='utf-8'><title>Vicinity Server</title><style>body{font-family:system-ui;margin:4rem;color:#17131f;background:#f5f1ff}main{max-width:640px;margin:auto;background:white;padding:2rem;border-radius:20px;border:1px solid #e8e1f2}code{color:#5b2acb}</style></head><body><main><h1>Vicinity server is running</h1><p>Realtime backend online. Try <code>/api/health</code>, <code>/api/metrics</code>, or <code>/api/channels</code>.</p></main></body></html>")
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "vicinity",
        "status": "ok",
        "features": ["auth", "communities", "roles", "channels", "messages", "dms", "files", "moderation", "realtime"]
    }))
}

async fn metrics(State(state): State<AppState>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users").fetch_one(&state.db).await.unwrap_or(0);
    let communities: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM communities").fetch_one(&state.db).await.unwrap_or(0);
    let messages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM messages WHERE deleted = FALSE").fetch_one(&state.db).await.unwrap_or(0);
    Ok(Json(serde_json::json!({
        "uptime_secs": state.started_at.elapsed().as_secs(),
        "ws_connections": state.ws_connections.load(Ordering::Relaxed),
        "users": users,
        "communities": communities,
        "messages": messages,
    })))
}

async fn websocket(State(state): State<AppState>, upgrade: WebSocketUpgrade) -> impl IntoResponse {
    upgrade.on_upgrade(move |socket| websocket_session(socket, state))
}

async fn websocket_session(mut socket: WebSocket, state: AppState) {
    state.ws_connections.fetch_add(1, Ordering::Relaxed);
    let mut events = state.events.subscribe();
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
    state.ws_connections.fetch_sub(1, Ordering::Relaxed);
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn chrono_now() -> String {
    now_secs().to_string()
}
