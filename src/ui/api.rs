use crate::ui::models::{
    AttachmentItem, AuditEntry, Channel, ChannelKind, Community, DmMessage, DmThread, Friend,
    LocalWorkspaceCache, ModReport, Poll, Reaction, RichMessage, Role, ThreadReply,
};
use crate::ui::{API_BASE_URL, PublicUser};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedSession {
    pub token: String,
    pub user: PublicUser,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiSessionRow {
    pub id: String,
    pub device_name: String,
    pub last_active: String,
    pub revoked: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiCommunityRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon_color: String,
    pub banner_color: String,
    pub owner_id: String,
    pub verification_level: String,
    pub blocked_words: String,
    pub block_links: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiChannelRow {
    pub id: String,
    pub community_id: String,
    pub name: String,
    pub category: String,
    pub kind: String,
    pub topic: String,
    pub slow_mode_secs: i32,
    pub is_private: bool,
    pub is_nsfw: bool,
    pub position: i32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiMessageRow {
    pub id: String,
    pub channel_id: String,
    pub community_id: String,
    pub author: String,
    pub author_handle: String,
    pub body: String,
    pub reply_to_id: Option<String>,
    pub pinned: bool,
    pub edited_at: String,
    pub attachments_json: String,
    pub reactions_json: String,
    pub poll_json: String,
    #[serde(default)]
    pub thread_replies_json: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiRoleRow {
    pub id: String,
    pub community_id: String,
    pub name: String,
    pub color: String,
    pub position: i32,
    pub permissions_json: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiAuditRow {
    pub id: String,
    pub community_id: String,
    pub actor: String,
    pub action: String,
    pub target: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiReportRow {
    pub id: String,
    pub community_id: String,
    pub target: String,
    pub reason: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiFriendRow {
    pub id: String,
    pub friend_email: String,
    pub friend_name: String,
    pub friend_handle: String,
    pub status: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiDmThreadRow {
    pub id: String,
    pub title: String,
    pub is_group: bool,
    pub members_json: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiDmMessageRow {
    pub id: String,
    pub thread_id: String,
    pub author_name: String,
    pub author_handle: String,
    pub body: String,
    pub attachments_json: String,
    pub read_by_json: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum WsInboundEvent {
    Connected,
    Disconnected,
    MessageCreated(RichMessage),
    MessageUpdated(RichMessage),
    MessageDeleted { id: String, channel_id: String },
    ChannelCreated(Channel),
    PresenceUpdated { user_id: String, presence: String, status_message: String },
    TypingStarted { channel_id: String, username: String },
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Vicinity");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn append_crash_log(context: &str, details: &str) {
    let path = app_data_dir().join("crash.log");
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("[{ts}] {context}: {details}\n");
    if let Ok(mut existing) = fs::read_to_string(&path) {
        existing.push_str(&line);
        let _ = fs::write(&path, existing);
    } else {
        let _ = fs::write(&path, line);
    }
}

pub fn session_path() -> PathBuf {
    app_data_dir().join("session.json")
}

pub fn load_saved_session() -> Option<SavedSession> {
    let text = fs::read_to_string(session_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_session(token: &str, user: &PublicUser) {
    let payload = SavedSession {
        token: token.to_owned(),
        user: user.clone(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&payload) {
        let _ = fs::write(session_path(), json);
    }
}

pub fn clear_saved_session() {
    let _ = fs::remove_file(session_path());
}

fn workspace_cache_path(email: &str) -> PathBuf {
    let safe = email
        .trim()
        .to_lowercase()
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_");
    app_data_dir().join(format!("workspace_{safe}.json"))
}

pub fn load_workspace_cache(email: &str) -> LocalWorkspaceCache {
    if !email.trim().is_empty() {
        if let Ok(text) = fs::read_to_string(workspace_cache_path(email)) {
            if let Ok(parsed) = serde_json::from_str::<LocalWorkspaceCache>(&text) {
                return parsed;
            }
        }
    }
    LocalWorkspaceCache::default()
}

pub fn save_workspace_cache(email: &str, cache: &LocalWorkspaceCache) {
    if email.trim().is_empty() {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(cache) {
        let _ = fs::write(workspace_cache_path(email), json);
    }
}

pub fn parse_hex_color(raw: &str, fallback: u32) -> u32 {
    let cleaned = raw.trim().trim_start_matches('#');
    u32::from_str_radix(cleaned, 16).unwrap_or(fallback)
}

pub fn convert_channel(row: ApiChannelRow) -> Channel {
    Channel {
        id: row.id,
        community_id: row.community_id,
        name: row.name,
        category: if row.category.is_empty() {
            "TEXT CHANNELS".into()
        } else {
            row.category
        },
        kind: ChannelKind::from_api(&row.kind),
        topic: row.topic,
        slow_mode_secs: row.slow_mode_secs.max(0) as u32,
        is_private: row.is_private,
        is_nsfw: row.is_nsfw,
        position: row.position,
        unread_count: 0,
        mention_count: 0,
    }
}

pub fn convert_message(row: ApiMessageRow) -> RichMessage {
    let attachments: Vec<AttachmentItem> =
        serde_json::from_str(&row.attachments_json).unwrap_or_default();
    let reactions: Vec<Reaction> = serde_json::from_str(&row.reactions_json).unwrap_or_default();
    let poll: Option<Poll> = if row.poll_json.trim().is_empty() {
        None
    } else {
        serde_json::from_str(&row.poll_json).ok()
    };
    let thread_replies: Vec<ThreadReply> = if row.thread_replies_json.trim().is_empty() {
        vec![]
    } else {
        serde_json::from_str(&row.thread_replies_json).unwrap_or_default()
    };
    RichMessage {
        id: row.id,
        channel_id: row.channel_id,
        community_id: row.community_id,
        author: if row.author.is_empty() {
            "Member".into()
        } else {
            row.author
        },
        author_handle: if row.author_handle.is_empty() {
            "@member".into()
        } else {
            row.author_handle
        },
        time: if row.created_at.is_empty() {
            "Just now".into()
        } else {
            "Synced".into()
        },
        body: row.body,
        reply_to_id: row.reply_to_id,
        reply_preview: None,
        pinned: row.pinned,
        saved: false,
        edited_at: row.edited_at,
        attachments,
        reactions,
        poll,
        thread_replies,
    }
}

pub fn convert_community(row: ApiCommunityRow) -> Community {
    Community {
        id: row.id,
        name: row.name,
        description: row.description,
        icon_color: parse_hex_color(&row.icon_color, 0x6366f1),
        banner_color: parse_hex_color(&row.banner_color, 0x9b4dff),
        owner_id: row.owner_id,
        verification_level: row.verification_level,
        blocked_words: row.blocked_words,
        block_links: row.block_links,
        invite_code: String::new(),
        joined: true,
        roles: vec![],
        members: vec![],
    }
}

fn http_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}

fn send_req(
    method: reqwest::Method,
    path: &str,
    token: &str,
    json_body: Option<serde_json::Value>,
) -> Result<Option<reqwest::blocking::Response>, String> {
    let mut req = http_client().request(method, format!("{API_BASE_URL}{path}"));
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    if let Some(body) = json_body {
        req = req.json(&body);
    }
    let resp = match req.send() {
        Ok(r) => r,
        Err(_) => return Ok(None), // offline graceful fallback
    };
    let status = resp.status();
    if status.as_u16() == 404 {
        return Ok(None); // older server deployment fallback
    }
    if !status.is_success() {
        let msg = resp.text().unwrap_or_default();
        return Err(if msg.trim().is_empty() {
            format!("Server returned HTTP {}", status.as_u16())
        } else {
            msg
        });
    }
    Ok(Some(resp))
}

fn req_json<T: for<'de> Deserialize<'de>>(
    method: reqwest::Method,
    path: &str,
    token: &str,
    json_body: Option<serde_json::Value>,
) -> Result<Option<T>, String> {
    match send_req(method, path, token, json_body)? {
        Some(resp) => Ok(resp.json::<T>().ok()),
        None => Ok(None),
    }
}

pub fn api_password_reset(email: &str, reset_code: &str, new_password: &str) -> Result<bool, String> {
    let payload = serde_json::json!({
        "email": email,
        "reset_code": reset_code,
        "new_password": new_password,
    });
    match send_req(reqwest::Method::POST, "/api/auth/password-reset", "", Some(payload))? {
        Some(_) => Ok(true),
        None => Ok(false),
    }
}

pub fn api_verify_email(token: &str, code: &str) -> Result<Option<PublicUser>, String> {
    req_json(
        reqwest::Method::POST,
        "/api/auth/me/verify-email",
        token,
        Some(serde_json::json!({ "code": code })),
    )
}

pub fn api_update_presence(
    token: &str,
    presence: &str,
    status_message: &str,
) -> Result<Option<PublicUser>, String> {
    req_json(
        reqwest::Method::PUT,
        "/api/auth/me/presence",
        token,
        Some(serde_json::json!({ "presence": presence, "status_message": status_message })),
    )
}

pub fn api_list_sessions(token: &str) -> Vec<ApiSessionRow> {
    req_json(reqwest::Method::GET, "/api/auth/sessions", token, None)
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub fn api_revoke_session(token: &str, id: &str) {
    let _ = send_req(reqwest::Method::DELETE, &format!("/api/auth/sessions/{id}"), token, None);
}

pub fn api_revoke_other_sessions(token: &str) {
    let _ = send_req(reqwest::Method::DELETE, "/api/auth/sessions", token, None);
}

pub fn api_deactivate_account(token: &str) {
    let _ = send_req(reqwest::Method::POST, "/api/auth/me/deactivate", token, None);
}

pub fn api_delete_account(token: &str) {
    let _ = send_req(reqwest::Method::DELETE, "/api/auth/me", token, None);
}

pub fn api_fetch_communities(token: &str) -> Option<Vec<Community>> {
    let rows: Vec<ApiCommunityRow> =
        req_json(reqwest::Method::GET, "/api/communities", token, None)
            .ok()
            .flatten()?;
    Some(rows.into_iter().map(convert_community).collect())
}

pub fn api_fetch_channels(token: &str) -> Option<Vec<Channel>> {
    let rows: Vec<ApiChannelRow> = req_json(reqwest::Method::GET, "/api/channels", token, None)
        .ok()
        .flatten()?;
    Some(rows.into_iter().map(convert_channel).collect())
}

pub fn api_fetch_messages(token: &str, channel_id: &str) -> Option<Vec<RichMessage>> {
    let rows: Vec<ApiMessageRow> = req_json(
        reqwest::Method::GET,
        &format!("/api/channels/{channel_id}/messages"),
        token,
        None,
    )
    .ok()
    .flatten()?;
    Some(rows.into_iter().map(convert_message).collect())
}

pub fn api_create_community(
    token: &str,
    name: &str,
    description: &str,
) -> Result<Option<Community>, String> {
    let payload = serde_json::json!({
        "name": name,
        "description": description,
        "icon_color": "#6366f1",
        "banner_color": "#9b4dff"
    });
    let row: Option<ApiCommunityRow> =
        req_json(reqwest::Method::POST, "/api/communities", token, Some(payload))?;
    Ok(row.map(convert_community))
}

pub fn api_update_community(token: &str, community: &Community) -> Result<(), String> {
    let payload = serde_json::json!({
        "name": community.name,
        "description": community.description,
        "verification_level": community.verification_level,
        "blocked_words": community.blocked_words,
        "block_links": community.block_links,
    });
    let _ = send_req(
        reqwest::Method::PUT,
        &format!("/api/communities/{}", community.id),
        token,
        Some(payload),
    )?;
    Ok(())
}

pub fn api_create_channel(
    token: &str,
    community_id: &str,
    name: &str,
    category: &str,
    kind: ChannelKind,
    topic: &str,
    slow_mode_secs: u32,
    is_private: bool,
    is_nsfw: bool,
) -> Result<Option<Channel>, String> {
    let payload = serde_json::json!({
        "name": name,
        "category": category,
        "kind": kind.api_str(),
        "topic": topic,
        "slow_mode_secs": slow_mode_secs as i32,
        "is_private": is_private,
        "is_nsfw": is_nsfw,
    });
    let row: Option<ApiChannelRow> = req_json(
        reqwest::Method::POST,
        &format!("/api/communities/{community_id}/channels"),
        token,
        Some(payload),
    )?;
    Ok(row.map(convert_channel))
}

pub fn api_join_by_invite(token: &str, code: &str) -> Result<Option<String>, String> {
    let v: Option<serde_json::Value> = req_json(
        reqwest::Method::POST,
        &format!("/api/communities/join-invite/{code}"),
        token,
        None,
    )?;
    Ok(v.and_then(|j| j.get("community_id").and_then(|c| c.as_str()).map(ToOwned::to_owned)))
}

pub fn api_create_role(
    token: &str,
    community_id: &str,
    role: &Role,
) -> Result<Option<Role>, String> {
    let perms = serde_json::json!({
        "administrator": role.administrator,
        "manage_channels": role.manage_channels,
        "moderate_members": role.moderate_members,
        "send_messages": role.send_messages,
    });
    let payload = serde_json::json!({
        "name": role.name,
        "color": format!("#{:06x}", role.color),
        "position": role.position,
        "permissions_json": perms.to_string(),
    });
    let row: Option<ApiRoleRow> = req_json(
        reqwest::Method::POST,
        &format!("/api/communities/{community_id}/roles"),
        token,
        Some(payload),
    )?;
    Ok(row.map(|r| Role {
        id: r.id,
        community_id: r.community_id,
        name: r.name,
        color: parse_hex_color(&r.color, role.color),
        position: r.position,
        administrator: role.administrator,
        manage_channels: role.manage_channels,
        moderate_members: role.moderate_members,
        send_messages: role.send_messages,
    }))
}

pub fn api_fetch_audit_logs(token: &str, community_id: &str) -> Vec<AuditEntry> {
    let rows: Vec<ApiAuditRow> = req_json(
        reqwest::Method::GET,
        &format!("/api/communities/{community_id}/audit-logs"),
        token,
        None,
    )
    .ok()
    .flatten()
    .unwrap_or_default();
    rows.into_iter()
        .map(|a| AuditEntry {
            id: a.id,
            community_id: a.community_id,
            actor: a.actor,
            action: a.action,
            target: a.target,
            created_at: a.created_at,
        })
        .collect()
}

pub fn api_create_report(token: &str, community_id: &str, target: &str, reason: &str) -> Option<ModReport> {
    let payload = serde_json::json!({
        "community_id": community_id,
        "target": target,
        "reason": reason,
    });
    let row: ApiReportRow = req_json(reqwest::Method::POST, "/api/reports", token, Some(payload))
        .ok()
        .flatten()?;
    Some(ModReport {
        id: row.id,
        community_id: row.community_id,
        target: row.target,
        reason: row.reason,
        status: row.status,
        created_at: row.created_at,
    })
}

pub fn api_fetch_reports(token: &str, community_id: &str) -> Vec<ModReport> {
    let rows: Vec<ApiReportRow> = req_json(
        reqwest::Method::GET,
        &format!("/api/communities/{community_id}/reports"),
        token,
        None,
    )
    .ok()
    .flatten()
    .unwrap_or_default();
    rows.into_iter()
        .map(|r| ModReport {
            id: r.id,
            community_id: r.community_id,
            target: r.target,
            reason: r.reason,
            status: r.status,
            created_at: r.created_at,
        })
        .collect()
}

pub fn api_send_message(
    token: &str,
    channel_id: &str,
    author: &str,
    body: &str,
    reply_to_id: Option<&str>,
    attachments: &[AttachmentItem],
    poll: Option<&Poll>,
) -> Result<Option<RichMessage>, String> {
    let payload = serde_json::json!({
        "author": author,
        "body": body,
        "reply_to_id": reply_to_id,
        "attachments_json": serde_json::to_string(attachments).unwrap_or_else(|_| "[]".into()),
        "poll_json": poll.map(|p| serde_json::to_string(p).unwrap_or_default()).unwrap_or_default(),
    });
    let row: Option<ApiMessageRow> = req_json(
        reqwest::Method::POST,
        &format!("/api/channels/{channel_id}/messages"),
        token,
        Some(payload),
    )?;
    Ok(row.map(convert_message))
}

pub fn api_edit_message(token: &str, msg_id: &str, body: &str) -> Result<(), String> {
    let _ = send_req(
        reqwest::Method::PUT,
        &format!("/api/messages/{msg_id}"),
        token,
        Some(serde_json::json!({ "body": body })),
    )?;
    Ok(())
}

pub fn api_delete_message(token: &str, msg_id: &str) {
    let _ = send_req(reqwest::Method::DELETE, &format!("/api/messages/{msg_id}"), token, None);
}

pub fn api_react_message(token: &str, msg_id: &str, emoji: &str) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/messages/{msg_id}/react"),
        token,
        Some(serde_json::json!({ "emoji": emoji })),
    );
}

pub fn api_pin_message(token: &str, msg_id: &str) {
    let _ = send_req(reqwest::Method::POST, &format!("/api/messages/{msg_id}/pin"), token, None);
}

pub fn api_vote_poll(token: &str, msg_id: &str, option_index: usize) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/messages/{msg_id}/vote"),
        token,
        Some(serde_json::json!({ "option_index": option_index })),
    );
}

pub fn api_fetch_friends(token: &str) -> Option<Vec<Friend>> {
    let rows: Vec<ApiFriendRow> = req_json(reqwest::Method::GET, "/api/friends", token, None)
        .ok()
        .flatten()?;
    Some(
        rows.into_iter()
            .map(|f| Friend {
                id: f.id,
                email: f.friend_email,
                name: f.friend_name,
                handle: f.friend_handle,
                status: f.status,
            })
            .collect(),
    )
}

pub fn api_request_friend(token: &str, email: &str, name: &str) -> Option<Friend> {
    let f: ApiFriendRow = req_json(
        reqwest::Method::POST,
        "/api/friends/request",
        token,
        Some(serde_json::json!({ "email": email, "name": name })),
    )
    .ok()
    .flatten()?;
    Some(Friend {
        id: f.id,
        email: f.friend_email,
        name: f.friend_name,
        handle: f.friend_handle,
        status: f.status,
    })
}

pub fn api_friend_action(token: &str, friend_id: &str, action: &str) {
    match action {
        "accept" => {
            let _ = send_req(
                reqwest::Method::POST,
                &format!("/api/friends/{friend_id}/accept"),
                token,
                None,
            );
        }
        "block" => {
            let _ = send_req(
                reqwest::Method::POST,
                &format!("/api/friends/{friend_id}/block"),
                token,
                None,
            );
        }
        _ => {
            let _ = send_req(reqwest::Method::DELETE, &format!("/api/friends/{friend_id}"), token, None);
        }
    }
}

pub fn api_fetch_dms(token: &str) -> Option<Vec<DmThread>> {
    let rows: Vec<ApiDmThreadRow> = req_json(reqwest::Method::GET, "/api/dms", token, None)
        .ok()
        .flatten()?;
    let mut threads = Vec::new();
    for r in rows {
        let msgs: Vec<ApiDmMessageRow> = req_json(
            reqwest::Method::GET,
            &format!("/api/dms/{}/messages", r.id),
            token,
            None,
        )
        .ok()
        .flatten()
        .unwrap_or_default();
        threads.push(DmThread {
            id: r.id,
            title: r.title,
            is_group: r.is_group,
            members: serde_json::from_str(&r.members_json).unwrap_or_default(),
            unread_count: 0,
            messages: msgs
                .into_iter()
                .map(|m| DmMessage {
                    id: m.id,
                    author_name: m.author_name,
                    author_handle: m.author_handle,
                    time: m.created_at,
                    body: m.body,
                    attachments: serde_json::from_str(&m.attachments_json).unwrap_or_default(),
                    read_by: serde_json::from_str(&m.read_by_json).unwrap_or_default(),
                })
                .collect(),
        });
    }
    Some(threads)
}

pub fn api_create_dm(token: &str, title: &str, is_group: bool, members: &[String]) -> Option<DmThread> {
    let payload = serde_json::json!({
        "title": title,
        "is_group": is_group,
        "members_json": serde_json::to_string(members).unwrap_or_else(|_| "[]".into()),
    });
    let r: ApiDmThreadRow = req_json(reqwest::Method::POST, "/api/dms", token, Some(payload))
        .ok()
        .flatten()?;
    Some(DmThread {
        id: r.id,
        title: r.title,
        is_group: r.is_group,
        members: serde_json::from_str(&r.members_json).unwrap_or_default(),
        unread_count: 0,
        messages: vec![],
    })
}

pub fn api_send_dm_message(token: &str, thread_id: &str, body: &str) -> Option<DmMessage> {
    let payload = serde_json::json!({
        "body": body,
        "attachments_json": "[]"
    });
    let m: ApiDmMessageRow = req_json(
        reqwest::Method::POST,
        &format!("/api/dms/{thread_id}/messages"),
        token,
        Some(payload),
    )
    .ok()
    .flatten()?;
    Some(DmMessage {
        id: m.id,
        author_name: m.author_name,
        author_handle: m.author_handle,
        time: m.created_at,
        body: m.body,
        attachments: vec![],
        read_by: vec![],
    })
}

pub fn api_upload_file(
    token: &str,
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<AttachmentItem, String> {
    if bytes.len() > 5 * 1024 * 1024 {
        return Err("Attachment exceeds the 5 MB upload limit.".into());
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let payload = serde_json::json!({
        "filename": filename,
        "mime_type": mime_type,
        "data_base64": encoded,
    });
    let res: Option<serde_json::Value> =
        req_json(reqwest::Method::POST, "/api/files", token, Some(payload))?;
    if let Some(v) = res {
        Ok(AttachmentItem {
            id: v.get("id").and_then(|s| s.as_str()).unwrap_or("att-local").into(),
            filename: filename.to_owned(),
            mime_type: mime_type.to_owned(),
            size_bytes: bytes.len(),
            url: v.get("url").and_then(|s| s.as_str()).unwrap_or_default().into(),
            local_path: None,
        })
    } else {
        Ok(AttachmentItem {
            id: format!("local-{}", bytes.len()),
            filename: filename.to_owned(),
            mime_type: mime_type.to_owned(),
            size_bytes: bytes.len(),
            url: String::new(),
            local_path: None,
        })
    }
}

pub fn api_send_typing(token: &str, channel_id: &str) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/channels/{channel_id}/typing"),
        token,
        None,
    );
}

pub fn api_add_thread_reply(token: &str, msg_id: &str, body: &str) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/messages/{msg_id}/thread"),
        token,
        Some(serde_json::json!({ "body": body })),
    );
}

pub fn api_transfer_ownership(token: &str, community_id: &str, new_owner_id: &str) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/communities/{community_id}/transfer-owner"),
        token,
        Some(serde_json::json!({ "new_owner_id": new_owner_id })),
    );
}

pub fn api_assign_member_roles(token: &str, community_id: &str, user_id: &str, role_ids: &[String]) {
    let _ = send_req(
        reqwest::Method::PUT,
        &format!("/api/communities/{community_id}/members/{user_id}/roles"),
        token,
        Some(serde_json::json!({
            "role_ids_json": serde_json::to_string(role_ids).unwrap_or_else(|_| "[]".into())
        })),
    );
}

pub fn api_leave_community(token: &str, community_id: &str) {
    let _ = send_req(
        reqwest::Method::POST,
        &format!("/api/communities/{community_id}/leave"),
        token,
        None,
    );
}

pub fn api_delete_community(token: &str, community_id: &str) {
    let _ = send_req(
        reqwest::Method::DELETE,
        &format!("/api/communities/{community_id}"),
        token,
        None,
    );
}

pub fn spawn_ws_listener() -> mpsc::Receiver<WsInboundEvent> {
    let (tx, rx) = mpsc::channel();
    let ws_url = API_BASE_URL
        .replacen("https://", "wss://", 1)
        .replacen("http://", "ws://", 1)
        + "/ws";

    std::thread::spawn(move || {
        loop {
            match tungstenite::connect(&ws_url) {
                Ok((mut socket, _)) => {
                    let _ = tx.send(WsInboundEvent::Connected);
                    while let Ok(msg) = socket.read() {
                        if let tungstenite::Message::Text(text) = msg {
                            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                                let kind = val.get("type").and_then(|v| v.as_str()).unwrap_or("");
                                let data = val.get("data");
                                match kind {
                                    "MessageCreated" => {
                                        if let Some(Ok(row)) =
                                            data.cloned().map(serde_json::from_value::<ApiMessageRow>)
                                        {
                                            let _ = tx.send(WsInboundEvent::MessageCreated(
                                                convert_message(row),
                                            ));
                                        }
                                    }
                                    "MessageUpdated" => {
                                        if let Some(Ok(row)) =
                                            data.cloned().map(serde_json::from_value::<ApiMessageRow>)
                                        {
                                            let _ = tx.send(WsInboundEvent::MessageUpdated(
                                                convert_message(row),
                                            ));
                                        }
                                    }
                                    "MessageDeleted" => {
                                        if let Some(d) = data {
                                            let id = d.get("id").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                                            let channel_id = d.get("channel_id").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                                            if !id.is_empty() {
                                                let _ = tx.send(WsInboundEvent::MessageDeleted { id, channel_id });
                                            }
                                        }
                                    }
                                    "ChannelCreated" => {
                                        if let Some(Ok(row)) =
                                            data.cloned().map(serde_json::from_value::<ApiChannelRow>)
                                        {
                                            let _ = tx.send(WsInboundEvent::ChannelCreated(
                                                convert_channel(row),
                                            ));
                                        }
                                    }
                                    "PresenceUpdated" => {
                                        if let Some(d) = data {
                                            let user_id = d.get("user_id").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                                            let presence = d.get("presence").and_then(|v| v.as_str()).unwrap_or("online").to_owned();
                                            let status_message = d.get("status_message").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                                            let _ = tx.send(WsInboundEvent::PresenceUpdated {
                                                user_id,
                                                presence,
                                                status_message,
                                            });
                                        }
                                    }
                                    "TypingStarted" => {
                                        if let Some(d) = data {
                                            let channel_id = d.get("channel_id").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                                            let username = d.get("username").and_then(|v| v.as_str()).unwrap_or("Someone").to_owned();
                                            if !channel_id.is_empty() {
                                                let _ = tx.send(WsInboundEvent::TypingStarted {
                                                    channel_id,
                                                    username,
                                                });
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    let _ = tx.send(WsInboundEvent::Disconnected);
                }
                Err(_) => {
                    let _ = tx.send(WsInboundEvent::Disconnected);
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(6));
        }
    });

    rx
}
