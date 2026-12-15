#![cfg_attr(windows, windows_subsystem = "windows")]

mod i18n;
mod ui;

use crate::ui::api::{
    self, WsInboundEvent, append_crash_log, clear_saved_session, load_saved_session,
    load_workspace_cache, save_session, save_workspace_cache, spawn_ws_listener,
};
use crate::ui::mic::{MicMonitor, WAVEFORM_BARS};
use crate::ui::models::{
    AttachmentItem, AuditEntry, Channel, ChannelKind, Community, CommunityMember, DmMessage,
    DmThread, Friend, FriendsFilter, LocalWorkspaceCache, ModReport, NotificationItem, Poll,
    PollOption, PresenceStatus, Reaction, RichMessage, RightPanelMode, Role, ServerTemplate,
    ThreadReply, VoiceParticipant, WorkspaceModal,
};
use crate::ui::theme::ThemePreference;
use crate::ui::{
    API_BASE_URL, AppearanceSettings, AuthMode, AuthResponse, AuthView, BUILD_ID, COUNTRIES,
    LocalProfileCache, LoginPayload, NotificationSettings, PasswordPayload, PrivacySettings,
    ProfilePayload, PublicUser, SecuritySettings, SettingsTab, SignupPayload, SpaceRailItem,
    UPDATE_REPOSITORY, VoiceSettings,
};
use gpui_kit::component::{
    input::InputState,
    slider::SliderState,
    theme::{Theme, ThemeMode},
};
use gpui_kit::*;
use i18n::I18n;
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, process::Command, thread};

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

fn start_update_check() {
    if BUILD_ID == "dev" || !cfg!(target_os = "windows") {
        return;
    }
    thread::spawn(|| {
        let client = match Client::builder()
            .https_only(true)
            .user_agent("Vicinity-Updater")
            .build()
        {
            Ok(client) => client,
            Err(_) => return,
        };
        let release = match client
            .get(format!(
                "https://api.github.com/repos/{UPDATE_REPOSITORY}/releases/latest"
            ))
            .send()
            .ok()
            .and_then(|response| response.error_for_status().ok())
            .and_then(|response| response.json::<GithubRelease>().ok())
        {
            Some(release) => release,
            None => return,
        };
        if release.tag_name == BUILD_ID {
            return;
        }
        let Some(asset) = release
            .assets
            .iter()
            .find(|asset| asset.name == "Vicinity-Windows.zip")
        else {
            return;
        };
        let archive = env::temp_dir().join(format!("vicinity-update-{}.zip", release.tag_name));
        let bytes = match client
            .get(&asset.browser_download_url)
            .send()
            .ok()
            .and_then(|response| response.error_for_status().ok())
            .and_then(|response| response.bytes().ok())
        {
            Some(bytes) => bytes,
            None => return,
        };
        if fs::write(&archive, bytes).is_err() {
            return;
        }
        let Ok(executable) = env::current_exe() else {
            return;
        };
        let Some(_install_dir) = executable.parent() else {
            return;
        };
        let unpack_dir = env::temp_dir().join(format!(
            "vicinity-update-{}-unpacked",
            release.tag_name
        ));
        let quote =
            |value: &Path| format!("'{}'", value.display().to_string().replace('\'', "''"));
        let script = format!(
            "$pid = {}; while (Get-Process -Id $pid -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 500 }}; Expand-Archive -LiteralPath {} -DestinationPath {} -Force; Copy-Item -LiteralPath {} -Destination {} -Force; Remove-Item -LiteralPath {} -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath {} -Recurse -Force -ErrorAction SilentlyContinue; Start-Process -FilePath {}",
            std::process::id(),
            quote(&archive),
            quote(&unpack_dir),
            quote(&unpack_dir.join("Vicinity.exe")),
            quote(&executable),
            quote(&archive),
            quote(&unpack_dir),
            quote(&executable),
        );
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .spawn();
        std::process::exit(0);
    });
}

fn local_profile_path(email: &str) -> PathBuf {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("Vicinity");
    let safe_email: String = email
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    base.join(format!("profile_{safe_email}.json"))
}

fn load_image_from_path(path: &Path) -> Result<Arc<Image>, String> {
    let bytes = fs::read(path).map_err(|e| format!("Could not read image file: {e}"))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let format = match ext.as_str() {
        "png" => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "webp" => ImageFormat::Webp,
        "gif" => ImageFormat::Gif,
        "svg" => ImageFormat::Svg,
        "bmp" => ImageFormat::Bmp,
        _ => {
            if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                ImageFormat::Png
            } else if bytes.starts_with(b"\xff\xd8\xff") {
                ImageFormat::Jpeg
            } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
                ImageFormat::Webp
            } else if bytes.starts_with(b"GIF8") {
                ImageFormat::Gif
            } else {
                return Err("Unsupported image format. Please pick a PNG, JPG, WebP, GIF, or BMP file.".into());
            }
        }
    };

    Ok(Arc::new(Image::from_bytes(format, bytes)))
}

impl AuthView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = AppearanceSettings::default();
        let voice = VoiceSettings::default();
        let mic_monitor = MicMonitor::start();
        let monitor_for_task = mic_monitor.clone();

        let mic_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                let (bars, rms) = monitor_for_task.snapshot();
                let should_continue = this
                    .update(cx, |view, cx| {
                        let active = view.user.is_some()
                            && !view.mic_muted
                            && !view.deafened
                            && !view.appearance.reduce_motion;
                        if !active {
                            if view.mic_levels != [0.0; WAVEFORM_BARS] || view.mic_rms != 0.0 {
                                view.mic_levels = [0.0; WAVEFORM_BARS];
                                view.mic_rms = 0.0;
                                cx.notify();
                            }
                            return;
                        }
                        let max_diff = view
                            .mic_levels
                            .iter()
                            .zip(bars.iter())
                            .map(|(a, b)| (a - b).abs())
                            .fold(0.0f32, f32::max);
                        let rms_diff = (view.mic_rms - rms).abs();
                        if max_diff > 0.006 || rms_diff > 0.008 {
                            view.mic_levels = bars;
                            view.mic_rms = rms;
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !should_continue {
                    break;
                }
            }
        });

        let saved = load_saved_session();
        let initial_email = saved
            .as_ref()
            .map(|s| s.user.email.clone())
            .unwrap_or_default();
        let ws_cache = load_workspace_cache(&initial_email);
        let active_comm_id = if ws_cache
            .communities
            .iter()
            .any(|c| c.id == ws_cache.last_community_id)
        {
            ws_cache.last_community_id.clone()
        } else {
            ws_cache
                .communities
                .first()
                .map(|c| c.id.clone())
                .unwrap_or_else(|| crate::ui::models::DEFAULT_COMMUNITY_ID.into())
        };
        let active_chan_id = if ws_cache
            .channels
            .iter()
            .any(|c| c.id == ws_cache.last_channel_id)
        {
            ws_cache.last_channel_id.clone()
        } else {
            ws_cache
                .channels
                .iter()
                .find(|c| c.community_id == active_comm_id)
                .map(|c| c.id.clone())
                .unwrap_or_else(|| crate::ui::models::GENERAL_CHANNEL_ID.into())
        };
        let active_chan_name = ws_cache
            .channels
            .iter()
            .find(|c| c.id == active_chan_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "general".into());
        let collapsed_categories = ws_cache.collapsed_categories.clone();
        let nsfw_acknowledged = ws_cache.nsfw_acknowledged.clone();

        let ws_rx = spawn_ws_listener();        let ws_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let mut events = Vec::new();
                while let Ok(ev) = ws_rx.try_recv() {
                    events.push(ev);
                }
                if events.is_empty() {
                    continue;
                }
                let ok = this
                    .update(cx, |view, cx| {
                        for ev in events {
                            view.handle_ws_event(ev, cx);
                        }
                        cx.notify();
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        });

        let mut view = Self {
            copy: I18n::english(),
            mode: AuthMode::Login,
            email: cx.new(|cx| InputState::new(window, cx).placeholder("you@example.com")),
            password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("At least 8 characters")
                    .masked(true)
            }),
            confirm_password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Repeat your password")
                    .masked(true)
            }),
            reset_code_input: cx.new(|cx| InputState::new(window, cx).placeholder("6-digit reset code")),
            country: COUNTRIES[0].to_owned(),
            country_index: 0,
            display_name: cx.new(|cx| InputState::new(window, cx).default_value("Vicinity member")),
            username: cx.new(|cx| InputState::new(window, cx).default_value("member")),
            profile_email: cx.new(|cx| InputState::new(window, cx).default_value("member@vicinity.app")),
            phone: cx.new(|cx| InputState::new(window, cx).placeholder("Add a phone number")),
            about_me: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("Digital artist exploring VR, 3D art and community spaces.")
                    .placeholder("Tell people about yourself")
            }),
            banner_url: cx.new(|cx| InputState::new(window, cx).placeholder("Paste a banner image URL")),
            verify_code_input: cx.new(|cx| InputState::new(window, cx).placeholder("Enter 6-digit verification code")),
            status_message_input: cx.new(|cx| InputState::new(window, cx).placeholder("Set a custom status...")),
            current_password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Current password")
                    .masked(true)
            }),
            new_password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Enter password")
                    .masked(true)
            }),
            confirm_new_password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Enter password")
                    .masked(true)
            }),
            search_query: cx.new(|cx| InputState::new(window, cx).placeholder("Search (from:user, has:attachment)")),
            chat_input: cx.new(|cx| InputState::new(window, cx).placeholder("Message #general")),
            edit_message_input: cx.new(|cx| InputState::new(window, cx).placeholder("Edit message")),
            thread_reply_input: cx.new(|cx| InputState::new(window, cx).placeholder("Reply in thread...")),
            new_comm_name: cx.new(|cx| InputState::new(window, cx).placeholder("Community name")),
            new_comm_desc: cx.new(|cx| InputState::new(window, cx).placeholder("Community topic or bio")),
            join_invite_input: cx.new(|cx| InputState::new(window, cx).placeholder("Invite code (e.g. VIC-VICTUS)")),
            comm_edit_name: cx.new(|cx| InputState::new(window, cx).placeholder("Community name")),
            comm_edit_desc: cx.new(|cx| InputState::new(window, cx).placeholder("Community description")),
            comm_blocked_words: cx.new(|cx| InputState::new(window, cx).placeholder("Comma-separated blocked words")),
            new_channel_name: cx.new(|cx| InputState::new(window, cx).placeholder("channel-name")),
            new_channel_cat: cx.new(|cx| InputState::new(window, cx).default_value("TEXT CHANNELS")),
            new_channel_topic: cx.new(|cx| InputState::new(window, cx).placeholder("Channel topic")),
            new_role_name: cx.new(|cx| InputState::new(window, cx).placeholder("Role name (e.g. Designer)")),
            poll_question_input: cx.new(|cx| InputState::new(window, cx).placeholder("Ask a question...")),
            poll_opt1_input: cx.new(|cx| InputState::new(window, cx).placeholder("Option 1")),
            poll_opt2_input: cx.new(|cx| InputState::new(window, cx).placeholder("Option 2")),
            poll_opt3_input: cx.new(|cx| InputState::new(window, cx).placeholder("Option 3 (optional)")),
            friend_email_input: cx.new(|cx| InputState::new(window, cx).placeholder("friend@example.com")),
            dm_input: cx.new(|cx| InputState::new(window, cx).placeholder("Message direct conversation...")),
            group_dm_title_input: cx.new(|cx| InputState::new(window, cx).placeholder("Group DM title")),
            report_reason_input: cx.new(|cx| InputState::new(window, cx).placeholder("Describe the moderation issue...")),
            text_size_slider: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(appearance.text_size_pct)
            }),
            input_volume_slider: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(voice.input_volume_pct)
            }),
            output_volume_slider: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(voice.output_volume_pct)
            }),
            terms_accepted: false,
            busy: false,
            message: String::new(),
            message_is_error: true,
            user: None,
            session_token: None,
            auth_task: None,
            pending_profile_sync: false,
            settings_open: false,
            active_settings_tab: SettingsTab::MyProfile,
            active_space: SpaceRailItem::Communities,
            active_channel: active_chan_name,
            active_community_id: active_comm_id,
            active_channel_id: active_chan_id,
            mic_muted: false,
            deafened: false,
            _mic_monitor: mic_monitor,
            mic_levels: [0.0; WAVEFORM_BARS],
            mic_rms: 0.0,
            _mic_task: Some(mic_task),
            ws_connected: false,
            _ws_task: Some(ws_task),
            open_dropdown: None,
            banner_preset: 0,
            custom_avatar: None,
            custom_avatar_path: None,
            custom_banner: None,
            custom_banner_path: None,
            photo_removed: false,
            confirm_delete_step: false,
            confirm_deactivate_step: false,
            security: SecuritySettings::default(),
            notifications: NotificationSettings::default(),
            saved_notifications: NotificationSettings::default(),
            privacy: PrivacySettings::default(),
            saved_privacy: PrivacySettings::default(),
            saved_appearance: appearance.clone(),
            appearance,
            saved_voice: voice.clone(),
            voice,
            communities: ws_cache.communities,
            channels: ws_cache.channels,
            rich_messages: ws_cache.messages,
            audit_logs: ws_cache.audit_logs,
            reports: ws_cache.reports,
            friends: ws_cache.friends,
            friends_filter: FriendsFilter::All,
            dm_threads: ws_cache.dm_threads,
            active_dm_thread_id: None,
            notifications_inbox: ws_cache.notifications,
            muted_communities: ws_cache.muted_communities,
            muted_channels: ws_cache.muted_channels,
            collapsed_categories,
            nsfw_acknowledged,
            right_panel_mode: RightPanelMode::MemberList,
            typing_users: HashMap::new(),
            server_dropdown_open: false,
            comm_template: ServerTemplate::Custom,
            last_typing_sent_at: 0,
            pending_attachments: Vec::new(),
            attachment_preview_cache: HashMap::new(),
            active_modal: WorkspaceModal::None,
            replying_to_message_id: None,
            editing_message_id: None,
            emoji_picker_for_msg: None,
            new_channel_kind: ChannelKind::Text,
            new_channel_slow_mode: 0,
            new_channel_private: false,
            new_channel_nsfw: false,
            active_voice_channel_id: None,
            voice_camera_on: false,
            voice_screenshare_on: false,
            voice_participants: vec![VoiceParticipant {
                name: "Sophie Fortune".into(),
                handle: "@sophiefortune".into(),
                is_self: false,
                muted: false,
                deafened: false,
                camera_on: false,
                screenshare_on: false,
                speaking: false,
                volume_pct: 90.,
            }],
            last_sent_at: HashMap::new(),
        };

        if let Some(mut s) = saved {
            view.apply_local_profile_cache(&mut s.user);
            view.session_token = Some(s.token);
            view.user = Some(s.user);
            view.pending_profile_sync = true;
            view.sync_workspace_from_server(cx);
        }

        view
    }

    pub fn set_message(&mut self, message: impl Into<String>, is_error: bool, cx: &mut Context<Self>) {
        self.message = message.into();
        self.message_is_error = is_error;
        cx.notify();
    }

    pub fn switch_mode(&mut self, cx: &mut Context<Self>) {
        self.mode = match self.mode {
            AuthMode::Login => AuthMode::Signup,
            AuthMode::Signup | AuthMode::PasswordReset => AuthMode::Login,
        };
        self.message.clear();
        self.terms_accepted = false;
        cx.notify();
    }

    pub fn select_next_country(&mut self, cx: &mut Context<Self>) {
        self.country_index = (self.country_index + 1) % COUNTRIES.len();
        self.country = COUNTRIES[self.country_index].to_owned();
        cx.notify();
    }

    pub fn pick_avatar_image(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose profile avatar image".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let loaded = load_image_from_path(&path);
            let path_str = path.to_string_lossy().into_owned();
            let _ = this.update(cx, |view, cx| {
                match loaded {
                    Ok(image) => {
                        view.custom_avatar = Some(image);
                        view.custom_avatar_path = Some(path_str);
                        view.photo_removed = false;
                        view.save_local_profile(cx);
                        view.message = "Custom avatar image updated.".into();
                        view.message_is_error = false;
                    }
                    Err(err) => {
                        view.message = err;
                        view.message_is_error = true;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn pick_banner_image(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose profile banner image".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let loaded = load_image_from_path(&path);
            let path_str = path.to_string_lossy().into_owned();
            let _ = this.update(cx, |view, cx| {
                match loaded {
                    Ok(image) => {
                        view.custom_banner = Some(image);
                        view.custom_banner_path = Some(path_str);
                        view.save_local_profile(cx);
                        view.message = "Custom banner image updated.".into();
                        view.message_is_error = false;
                    }
                    Err(err) => {
                        view.message = err;
                        view.message_is_error = true;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_local_profile(&self, cx: &App) {
        let Some(user) = self.user.as_ref() else {
            return;
        };
        let cache = LocalProfileCache {
            display_name: self.display_name.read(cx).value().trim().to_owned(),
            username: self.username.read(cx).value().trim().to_owned(),
            phone: self.phone.read(cx).value().trim().to_owned(),
            about_me: self.about_me.read(cx).value().trim().to_owned(),
            banner_url: self.banner_url.read(cx).value().trim().to_owned(),
            avatar_path: self.custom_avatar_path.clone(),
            banner_path: self.custom_banner_path.clone(),
            banner_preset: self.banner_preset,
        };
        let path = local_profile_path(&user.email);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&cache) {
            let _ = fs::write(path, json);
        }
    }

    fn apply_local_profile_cache(&mut self, user: &mut PublicUser) {
        let path = local_profile_path(&user.email);
        let Ok(raw) = fs::read_to_string(path) else {
            return;
        };
        let Ok(cache) = serde_json::from_str::<LocalProfileCache>(&raw) else {
            return;
        };
        if !cache.display_name.trim().is_empty() {
            user.display_name = cache.display_name;
        }
        if !cache.username.trim().is_empty() {
            user.username = cache.username;
        }
        if !cache.phone.trim().is_empty() {
            user.phone = cache.phone;
        }
        if !cache.about_me.trim().is_empty() {
            user.about_me = cache.about_me;
        }
        if !cache.banner_url.trim().is_empty() {
            user.banner_url = cache.banner_url;
        }
        self.banner_preset = cache.banner_preset;
        if let Some(avatar_path) = cache.avatar_path {
            if let Ok(img) = load_image_from_path(Path::new(&avatar_path)) {
                self.custom_avatar = Some(img);
                self.custom_avatar_path = Some(avatar_path);
                self.photo_removed = false;
            }
        }
        if let Some(banner_path) = cache.banner_path {
            if let Ok(img) = load_image_from_path(Path::new(&banner_path)) {
                self.custom_banner = Some(img);
                self.custom_banner_path = Some(banner_path);
            }
        }
    }

    pub fn sync_profile_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(user) = self.user.clone() {
            let fallback_handle = user
                .email
                .split('@')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("member")
                .to_owned();
            let display_name = if user.display_name.trim().is_empty() {
                fallback_handle.clone()
            } else {
                user.display_name
            };
            let username = if user.username.trim().is_empty() {
                fallback_handle
            } else {
                user.username
            };
            self.display_name
                .update(cx, |s, cx| s.set_value(display_name, window, cx));
            self.username
                .update(cx, |s, cx| s.set_value(username, window, cx));
            self.profile_email
                .update(cx, |s, cx| s.set_value(user.email, window, cx));
            self.phone
                .update(cx, |s, cx| s.set_value(user.phone, window, cx));
            self.about_me
                .update(cx, |s, cx| s.set_value(user.about_me, window, cx));
            self.banner_url
                .update(cx, |s, cx| s.set_value(user.banner_url, window, cx));
        }
        self.pending_profile_sync = false;
    }

    pub fn save_profile(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.session_token.clone() else {
            return;
        };
        let display_name = self.display_name.read(cx).value().trim().to_owned();
        let username = self.username.read(cx).value().trim().to_owned();
        let phone = self.phone.read(cx).value().trim().to_owned();
        let about_me = self.about_me.read(cx).value().trim().to_owned();
        let banner_url = self.banner_url.read(cx).value().trim().to_owned();
        if display_name.is_empty() || username.is_empty() {
            self.set_message("Display name and username cannot be empty.", true, cx);
            return;
        }

        // Update local user immediately so header, right panel, and footer reflect edits right away
        if let Some(user) = self.user.as_mut() {
            user.display_name = display_name.clone();
            user.username = username.clone();
            user.phone = phone.clone();
            user.about_me = about_me.clone();
            user.banner_url = banner_url.clone();
        }
        self.save_local_profile(cx);

        self.busy = true;
        self.message = "Saving your profile…".into();
        self.message_is_error = false;
        cx.notify();
        self.auth_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    request_profile(&token, display_name, username, phone, about_me, banner_url)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                view.auth_task = None;
                match result {
                    Ok(Some(user)) => {
                        view.user = Some(user);
                        view.save_local_profile(cx);
                        view.pending_profile_sync = true;
                        view.message = "Profile saved.".into();
                        view.message_is_error = false;
                    }
                    Ok(None) => {
                        // Remote endpoint not deployed yet; local profile is saved and active
                        view.message = "Profile saved.".into();
                        view.message_is_error = false;
                    }
                    Err(error) => {
                        view.message = error;
                        view.message_is_error = true;
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn submit_password_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let current = self.current_password.read(cx).value().to_string();
        let new_pw = self.new_password.read(cx).value().to_string();
        let confirm = self.confirm_new_password.read(cx).value().to_string();

        if current.is_empty() {
            self.set_message("Enter your current password.", true, cx);
            return;
        }
        if new_pw.chars().count() < 12 {
            self.set_message("New password must be at least 12 characters.", true, cx);
            return;
        }
        if new_pw != confirm {
            self.set_message("New password and confirmation do not match.", true, cx);
            return;
        }

        let Some(token) = self.session_token.clone() else {
            return;
        };

        self.current_password.update(cx, |s, cx| s.set_value("", window, cx));
        self.new_password.update(cx, |s, cx| s.set_value("", window, cx));
        self.confirm_new_password.update(cx, |s, cx| s.set_value("", window, cx));
        self.busy = true;
        self.message = "Updating your password…".into();
        self.message_is_error = false;
        cx.notify();

        self.auth_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { request_password_change(&token, current, new_pw) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                view.auth_task = None;
                match result {
                    Ok(()) => {
                        view.message = "Password updated successfully.".into();
                        view.message_is_error = false;
                    }
                    Err(err) => {
                        view.message = err;
                        view.message_is_error = true;
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }

        let email = self
            .email
            .read(cx)
            .value()
            .to_string()
            .trim()
            .to_lowercase();

        if !email.contains('@') || !email.contains('.') {
            self.set_message("Enter a valid email address.", true, cx);
            return;
        }

        if self.mode == AuthMode::PasswordReset {
            let code = self.reset_code_input.read(cx).value().trim().to_owned();
            let new_pw = self.new_password.read(cx).value().to_string();
            if code.len() < 4 {
                self.set_message("Enter at least a 4-digit reset code.", true, cx);
                return;
            }
            if new_pw.chars().count() < 12 {
                self.set_message("New password must be at least 12 characters.", true, cx);
                return;
            }
            self.busy = true;
            self.message = "Resetting password…".into();
            self.message_is_error = false;
            cx.notify();
            self.auth_task = Some(cx.spawn(async move |this, cx| {
                let res = cx
                    .background_spawn(async move { api::api_password_reset(&email, &code, &new_pw) })
                    .await;
                let _ = this.update(cx, |view, cx| {
                    view.busy = false;
                    view.auth_task = None;
                    match res {
                        Ok(_) => {
                            view.mode = AuthMode::Login;
                            view.set_message("Password reset complete. Sign in with your new password.", false, cx);
                        }
                        Err(e) => view.set_message(e, true, cx),
                    }
                });
            }));
            return;
        }

        let password = self.password.read(cx).value().to_string();
        let confirm_password = self.confirm_password.read(cx).value().to_string();
        let country = self.country.trim().to_owned();

        if password.chars().count() < 8 {
            self.set_message(
                "Your password must contain at least 8 characters.",
                true,
                cx,
            );
            return;
        }
        if self.mode == AuthMode::Signup && country.is_empty() {
            self.set_message("Tell us which country you are in.", true, cx);
            return;
        }
        if self.mode == AuthMode::Signup && password != confirm_password {
            self.set_message("The passwords do not match.", true, cx);
            return;
        }
        if self.mode == AuthMode::Signup && !self.terms_accepted {
            self.set_message("Accept the Terms and Privacy Policy to continue.", true, cx);
            return;
        }

        let mode = self.mode;
        let terms_accepted = self.terms_accepted;
        self.busy = true;
        self.message = "Connecting securely to Vicinity…".into();
        self.message_is_error = false;
        cx.notify();

        self.auth_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    request_auth(mode, email, password, country, terms_accepted)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                view.auth_task = None;
                match result {
                    Ok(mut response) => {
                        view.apply_local_profile_cache(&mut response.user);
                        save_session(&response.token, &response.user);
                        let cache = load_workspace_cache(&response.user.email);
                        view.communities = cache.communities;
                        view.channels = cache.channels;
                        view.rich_messages = cache.messages;
                        view.audit_logs = cache.audit_logs;
                        view.reports = cache.reports;
                        view.friends = cache.friends;
                        view.dm_threads = cache.dm_threads;
                        view.notifications_inbox = cache.notifications;
                        view.muted_communities = cache.muted_communities;
                        view.muted_channels = cache.muted_channels;
                        view.session_token = Some(response.token);
                        view.user = Some(response.user);
                        view.pending_profile_sync = true;
                        view.message.clear();
                        view.message_is_error = false;
                        view.sync_workspace_from_server(cx);
                    }
                    Err(error) => {
                        view.message = error;
                        view.message_is_error = true;
                    }
                }
                cx.notify();
            });
        }));
    }
}

impl AuthView {
    pub fn persist_workspace(&self) {
        let Some(user) = self.user.as_ref() else {
            return;
        };
        let cache = LocalWorkspaceCache {
            communities: self.communities.clone(),
            channels: self.channels.clone(),
            messages: self.rich_messages.clone(),
            audit_logs: self.audit_logs.clone(),
            reports: self.reports.clone(),
            friends: self.friends.clone(),
            dm_threads: self.dm_threads.clone(),
            notifications: self.notifications_inbox.clone(),
            muted_communities: self.muted_communities.clone(),
            muted_channels: self.muted_channels.clone(),
            collapsed_categories: self.collapsed_categories.clone(),
            nsfw_acknowledged: self.nsfw_acknowledged.clone(),
            last_community_id: self.active_community_id.clone(),
            last_channel_id: self.active_channel_id.clone(),
        };
        save_workspace_cache(&user.email, &cache);
    }

    pub fn handle_ws_event(&mut self, ev: WsInboundEvent, _cx: &mut Context<Self>) {
        match ev {
            WsInboundEvent::Connected => self.ws_connected = true,
            WsInboundEvent::Disconnected => self.ws_connected = false,
            WsInboundEvent::MessageCreated(msg) => {
                if !self.rich_messages.iter().any(|m| m.id == msg.id) {
                    if msg.channel_id != self.active_channel_id {
                        if let Some(ch) = self.channels.iter_mut().find(|c| c.id == msg.channel_id) {
                            ch.unread_count = ch.unread_count.saturating_add(1);
                        }
                    }
                    self.rich_messages.push(msg);
                    self.persist_workspace();
                }
            }
            WsInboundEvent::MessageUpdated(msg) => {
                if let Some(existing) = self.rich_messages.iter_mut().find(|m| m.id == msg.id) {
                    let saved = existing.saved;
                    let replies = existing.thread_replies.clone();
                    *existing = msg;
                    existing.saved = saved;
                    existing.thread_replies = replies;
                    self.persist_workspace();
                }
            }
            WsInboundEvent::MessageDeleted { id, .. } => {
                self.rich_messages.retain(|m| m.id != id);
                self.persist_workspace();
            }
            WsInboundEvent::ChannelCreated(ch) => {
                if !self.channels.iter().any(|c| c.id == ch.id) {
                    self.channels.push(ch);
                    self.persist_workspace();
                }
            }
            WsInboundEvent::PresenceUpdated {
                user_id,
                presence,
                status_message,
            } => {
                if let Some(u) = self.user.as_mut() {
                    if u.id == user_id {
                        u.presence = presence.clone();
                        u.status_message = status_message;
                    }
                }
                for comm in &mut self.communities {
                    if let Some(m) = comm.members.iter_mut().find(|m| m.user_id == user_id) {
                        m.presence = PresenceStatus::from_api(&presence);
                    }
                }
            }
            WsInboundEvent::TypingStarted { channel_id, username } => {
                self.typing_users
                    .insert(channel_id, (username, now_secs_u64()));
            }
        }
    }

    pub fn sync_workspace_from_server(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.session_token.clone() else {
            return;
        };
        let active_chan = self.active_channel_id.clone();
        let active_comm = self.active_community_id.clone();
        cx.spawn(async move |this, cx| {
            let (comms, chans, msgs, friends, dms, sessions, audits, reports) = cx
                .background_spawn(async move {
                    let comms = api::api_fetch_communities(&token);
                    let chans = api::api_fetch_channels(&token);
                    let msgs = api::api_fetch_messages(&token, &active_chan);
                    let friends = api::api_fetch_friends(&token);
                    let dms = api::api_fetch_dms(&token);
                    let sessions = api::api_list_sessions(&token);
                    let audits = api::api_fetch_audit_logs(&token, &active_comm);
                    let reports = api::api_fetch_reports(&token, &active_comm);
                    (comms, chans, msgs, friends, dms, sessions, audits, reports)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(c) = comms {
                    if !c.is_empty() {
                        for remote in c {
                            if !view.communities.iter().any(|local| local.id == remote.id) {
                                view.communities.push(remote);
                            }
                        }
                    }
                }
                if let Some(ch) = chans {
                    if !ch.is_empty() {
                        for remote in ch {
                            if !view.channels.iter().any(|local| local.id == remote.id) {
                                view.channels.push(remote);
                            }
                        }
                    }
                }
                if let Some(ms) = msgs {
                    for remote in ms {
                        if !view.rich_messages.iter().any(|local| local.id == remote.id) {
                            view.rich_messages.push(remote);
                        }
                    }
                }
                if let Some(fr) = friends {
                    if !fr.is_empty() {
                        view.friends = fr;
                    }
                }
                if let Some(d) = dms {
                    if !d.is_empty() {
                        view.dm_threads = d;
                    }
                }
                if !sessions.is_empty() {
                    let current = view.security.sessions.iter().find(|s| s.current).cloned();
                    let mut merged = Vec::new();
                    if let Some(c) = current {
                        merged.push(c);
                    }
                    for s in sessions {
                        merged.push(crate::ui::SessionDevice {
                            id: Box::leak(s.id.into_boxed_str()),
                            name: s.device_name,
                            subtitle: format!("Session · Active {}", s.last_active),
                            current: false,
                        });
                    }
                    view.security.sessions = merged;
                }
                if !audits.is_empty() {
                    view.audit_logs = audits;
                }
                if !reports.is_empty() {
                    view.reports = reports;
                }
                view.persist_workspace();
                cx.notify();
            });
        })
        .detach();
    }

    pub fn verify_email_code(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.verify_code_input.read(cx).value().trim().to_owned();
        if code.len() < 4 {
            self.set_message("Enter a 6-digit verification code (e.g. 482910).", true, cx);
            return;
        }
        let token = self.session_token.clone().unwrap_or_default();
        if let Some(u) = self.user.as_mut() {
            u.email_verified = true;
            save_session(&token, u);
        }
        self.verify_code_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.set_message("Email address verified.", false, cx);
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_verify_email(&token, &code) })
                .await
                .ok();
        })
        .detach();
    }

    pub fn update_presence_status(
        &mut self,
        presence: PresenceStatus,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let status_msg = self.status_message_input.read(cx).value().trim().to_owned();
        let token = self.session_token.clone().unwrap_or_default();
        if let Some(u) = self.user.as_mut() {
            u.presence = presence.api_str().into();
            u.status_message = status_msg.clone();
            save_session(&token, u);
        }
        if self.active_modal == WorkspaceModal::PresencePicker {
            self.active_modal = WorkspaceModal::None;
        }
        let _ = window;
        cx.notify();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move {
                    api::api_update_presence(&token, presence.api_str(), &status_msg)
                })
                .await;
        })
        .detach();
    }

    pub fn sign_out_clean(&mut self, cx: &mut Context<Self>) {
        self.persist_workspace();
        clear_saved_session();
        self.user = None;
        self.session_token = None;
        self.settings_open = false;
        self.active_modal = WorkspaceModal::None;
        self.confirm_delete_step = false;
        self.confirm_deactivate_step = false;
        cx.notify();
    }

    pub fn execute_deactivate_account(&mut self, cx: &mut Context<Self>) {
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_deactivate_account(&token) })
                .await;
        })
        .detach();
        self.sign_out_clean(cx);
        self.set_message("Your account has been deactivated. Sign in again anytime to reactivate.", false, cx);
    }

    pub fn execute_delete_account(&mut self, cx: &mut Context<Self>) {
        let token = self.session_token.clone().unwrap_or_default();
        if let Some(u) = self.user.as_ref() {
            let _ = fs::remove_file(local_profile_path(&u.email));
        }
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_delete_account(&token) })
                .await;
        })
        .detach();
        self.sign_out_clean(cx);
        self.set_message("Account permanently deleted.", false, cx);
    }

    pub fn revoke_other_sessions(&mut self, cx: &mut Context<Self>) {
        let token = self.session_token.clone().unwrap_or_default();
        self.security.sessions.retain(|s| s.current);
        self.set_message("Signed out all other active sessions.", false, cx);
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_revoke_other_sessions(&token) })
                .await;
        })
        .detach();
    }

    pub fn revoke_single_session(&mut self, session_id: String, cx: &mut Context<Self>) {
        let token = self.session_token.clone().unwrap_or_default();
        self.security.sessions.retain(|s| s.id != session_id);
        cx.notify();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_revoke_session(&token, &session_id) })
                .await;
        })
        .detach();
    }

    pub fn select_community(&mut self, community_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.active_space = SpaceRailItem::Communities;
        self.active_community_id = community_id.clone();
        self.active_modal = WorkspaceModal::None;
        if let Some(first_ch) = self
            .channels
            .iter()
            .find(|c| c.community_id == community_id)
            .cloned()
        {
            self.select_channel(first_ch, window, cx);
        } else {
            self.persist_workspace();
            cx.notify();
        }
    }

    pub fn select_channel(&mut self, mut channel: Channel, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = false;
        self.active_space = SpaceRailItem::Communities;
        if let Some(c) = self.channels.iter_mut().find(|c| c.id == channel.id) {
            c.unread_count = 0;
            c.mention_count = 0;
            channel = c.clone();
        }
        self.active_channel_id = channel.id.clone();
        self.active_channel = channel.name.clone();
        if channel.kind == ChannelKind::Voice {
            self.active_voice_channel_id = Some(channel.id.clone());
        } else {
            let ph = format!("Message #{}", channel.name);
            self.chat_input
                .update(cx, |s, cx| s.set_value("", window, cx));
            let _ = ph;
        }
        let cid = channel.id.clone();
        let token = self.session_token.clone().unwrap_or_default();
        self.persist_workspace();
        cx.notify();
        cx.spawn(async move |this, cx| {
            if let Some(ms) = cx
                .background_spawn(async move { api::api_fetch_messages(&token, &cid) })
                .await
            {
                let _ = this.update(cx, |view, cx| {
                    for remote in ms {
                        if !view.rich_messages.iter().any(|local| local.id == remote.id) {
                            view.rich_messages.push(remote);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn create_community_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.new_comm_name.read(cx).value().trim().to_owned();
        let desc = self.new_comm_desc.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.set_message("Community name cannot be empty.", true, cx);
            return;
        }
        let stamp = now_secs_u64();
        let cid = format!("comm-{stamp}");
        let template = self.comm_template;

        let role_specs: Vec<(&'static str, u32, bool, bool)> = match template {
            ServerTemplate::Custom | ServerTemplate::Friends => vec![
                ("Host", 0xfacc15, true, true),
                ("Regular", 0xa855f7, false, false),
            ],
            ServerTemplate::Gaming => vec![
                ("Captain", 0xf59e0b, true, true),
                ("Squad Leader", 0x38bdf8, false, true),
                ("Member", 0xa855f7, false, false),
            ],
            ServerTemplate::Engineering => vec![
                ("Lead", 0x38bdf8, true, true),
                ("Maintainer", 0x3fd8a2, false, true),
                ("Engineer", 0xa855f7, false, false),
            ],
            ServerTemplate::Study => vec![
                ("Tutor", 0x3fd8a2, true, true),
                ("Study Lead", 0xf4b64c, false, true),
                ("Student", 0xa855f7, false, false),
            ],
        };

        let channel_specs: Vec<(&'static str, ChannelKind, &'static str)> = match template {
            ServerTemplate::Custom => vec![
                ("general", ChannelKind::Text, "The town square — say hello."),
                ("announcements", ChannelKind::Announcement, "Community news and milestones"),
                ("Lounge", ChannelKind::Voice, "Casual voice hangout"),
            ],
            ServerTemplate::Gaming => vec![
                ("welcome", ChannelKind::Announcement, "Rules, roles, and match schedules"),
                ("general", ChannelKind::Text, "Party up and talk games"),
                ("lfg", ChannelKind::Text, "Looking for group — post your rank and region"),
                ("clips", ChannelKind::Text, "Share your best plays and highlights"),
                ("Party Voice", ChannelKind::Voice, "Squad voice for casual games"),
                ("Ranked Grind", ChannelKind::Voice, "Competitive comms and scrims"),
            ],
            ServerTemplate::Engineering => vec![
                ("standup", ChannelKind::Announcement, "Daily async standup and release notes"),
                ("general", ChannelKind::Text, "Team-wide engineering chat"),
                ("code-review", ChannelKind::Text, "Pull requests, RFCs, and design critique"),
                ("incidents", ChannelKind::Text, "Live incident coordination"),
                ("Pairing Room", ChannelKind::Voice, "Mob programming and live debugging"),
                ("War Room", ChannelKind::Voice, "On-call incident bridge"),
            ],
            ServerTemplate::Study => vec![
                ("welcome", ChannelKind::Announcement, "Syllabus, session times, and goals"),
                ("general", ChannelKind::Text, "Study chat and accountability check-ins"),
                ("resources", ChannelKind::Text, "Notes, past papers, and helpful links"),
                ("homework-help", ChannelKind::Text, "Ask questions and help each other"),
                ("Study Hall", ChannelKind::Voice, "Quiet co-working and focus sessions"),
            ],
            ServerTemplate::Friends => vec![
                ("welcome", ChannelKind::Announcement, "Welcome to the hangout"),
                ("general", ChannelKind::Text, "Daily chat with the crew"),
                ("memes", ChannelKind::Text, "Only the finest internet artefacts"),
                ("plans", ChannelKind::Text, "Movie nights, dinners, and trips"),
                ("Hangout", ChannelKind::Voice, "Always-on lounge"),
            ],
        };

        let mut roles = Vec::new();
        for (i, (role_name, color, admin, moderate)) in role_specs.into_iter().enumerate() {
            roles.push(Role {
                id: format!("role-{cid}-{i}"),
                community_id: cid.clone(),
                name: role_name.into(),
                color,
                position: i as i32,
                administrator: admin,
                manage_channels: admin,
                moderate_members: moderate,
                send_messages: true,
            });
        }

        let owner_id = self.user.as_ref().map(|u| u.id.clone()).unwrap_or_default();
        let mut members = Vec::new();
        if let Some(user) = self.user.as_ref() {
            members.push(CommunityMember {
                user_id: user.id.clone(),
                display_name: self.current_display_name(cx),
                username: self.current_username(cx),
                presence: PresenceStatus::from_api(&user.presence),
                role_ids: vec![roles
                    .first()
                    .map(|r| r.id.clone())
                    .unwrap_or_default()],
                timed_out_until: 0,
                banned: false,
            });
        }

        let comm = Community {
            id: cid.clone(),
            name: name.clone(),
            description: if desc.is_empty() {
                template.description().into()
            } else {
                desc.clone()
            },
            icon_color: template.accent(),
            banner_color: template.accent(),
            owner_id,
            verification_level: "low".into(),
            blocked_words: String::new(),
            block_links: false,
            invite_code: format!("VIC-{}", (stamp % 9000) + 1000),
            joined: true,
            roles,
            members,
        };
        self.communities.push(comm);

        let mut text_position = 0i32;
        let mut voice_position = 0i32;
        for (i, (chan_name, kind, topic)) in channel_specs.into_iter().enumerate() {
            let (category, position) = if kind == ChannelKind::Voice {
                let pos = voice_position;
                voice_position += 1;
                ("VOICE CHANNELS", pos)
            } else {
                let pos = text_position;
                text_position += 1;
                ("TEXT CHANNELS", pos)
            };
            self.channels.push(Channel {
                id: format!("ch-{cid}-{i}"),
                community_id: cid.clone(),
                name: chan_name.into(),
                category: category.into(),
                kind,
                topic: topic.into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position,
                unread_count: 0,
                mention_count: 0,
            });
        }

        self.new_comm_name.update(cx, |s, cx| s.set_value("", window, cx));
        self.new_comm_desc.update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = WorkspaceModal::None;
        self.record_local_audit("community.create", &name);
        self.select_community(cid.clone(), window, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move { api::api_create_community(&token, &name, &desc) })
                .await;
        })
        .detach();
    }

    pub fn join_community_by_invite_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.join_invite_input.read(cx).value().trim().to_uppercase();
        if code.is_empty() {
            return;
        }
        if let Some(found) = self
            .communities
            .iter_mut()
            .find(|c| c.invite_code.eq_ignore_ascii_case(&code))
        {
            found.joined = true;
            let cid = found.id.clone();
            self.join_invite_input.update(cx, |s, cx| s.set_value("", window, cx));
            self.select_community(cid, window, cx);
            return;
        }
        let token = self.session_token.clone().unwrap_or_default();
        let cid = format!("comm-invite-{}", now_secs_u64());
        self.communities.push(Community {
            id: cid.clone(),
            name: format!("Space {code}"),
            description: "Joined via invite code".into(),
            icon_color: 0x38bdf8,
            banner_color: 0x6366f1,
            owner_id: String::new(),
            verification_level: "low".into(),
            blocked_words: String::new(),
            block_links: false,
            invite_code: code.clone(),
            joined: true,
            roles: vec![],
            members: vec![],
        });
        self.channels.push(Channel {
            id: format!("ch-inv-{}", now_secs_u64()),
            community_id: cid.clone(),
            name: "general".into(),
            category: "TEXT CHANNELS".into(),
            kind: ChannelKind::Text,
            topic: "Community chat".into(),
            slow_mode_secs: 0,
            is_private: false,
            is_nsfw: false,
            position: 0,
            unread_count: 0,
            mention_count: 0,
        });
        self.join_invite_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.select_community(cid, window, cx);
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move { api::api_join_by_invite(&token, &code) })
                .await;
        })
        .detach();
    }

    pub fn save_community_settings_action(&mut self, cx: &mut Context<Self>) {
        let name = self.comm_edit_name.read(cx).value().trim().to_owned();
        let desc = self.comm_edit_desc.read(cx).value().trim().to_owned();
        let blocked = self.comm_blocked_words.read(cx).value().trim().to_owned();
        let cid = self.active_community_id.clone();
        let mut updated_comm = None;
        if let Some(c) = self.communities.iter_mut().find(|c| c.id == cid) {
            if !name.is_empty() {
                c.name = name;
            }
            c.description = desc;
            c.blocked_words = blocked;
            updated_comm = Some(c.clone());
        }
        self.record_local_audit("community.update", &cid);
        self.persist_workspace();
        self.set_message("Community & AutoMod settings saved.", false, cx);
        if let Some(comm) = updated_comm {
            let token = self.session_token.clone().unwrap_or_default();
            cx.spawn(async move |_, cx| {
                let _ = cx
                    .background_spawn(async move { api::api_update_community(&token, &comm) })
                    .await;
            })
            .detach();
        }
    }

    pub fn leave_community_action(&mut self, cid: String, cx: &mut Context<Self>) {
        let owner_id = self
            .communities
            .iter()
            .find(|c| c.id == cid)
            .map(|c| c.owner_id.clone())
            .unwrap_or_default();
        let self_id = self.user.as_ref().map(|u| u.id.clone()).unwrap_or_default();
        if !owner_id.is_empty() && owner_id == self_id {
            self.set_message(
                "You own this community. Transfer ownership before leaving.",
                true,
                cx,
            );
            return;
        }
        self.communities.retain(|c| c.id != cid);
        let chan_ids: Vec<String> = self
            .channels
            .iter()
            .filter(|c| c.community_id == cid)
            .map(|c| c.id.clone())
            .collect();
        self.channels.retain(|c| c.community_id != cid);
        self.rich_messages.retain(|m| !chan_ids.contains(&m.channel_id));
        self.active_community_id = self
            .communities
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default();
        self.active_channel_id = self
            .channels
            .iter()
            .find(|c| c.community_id == self.active_community_id)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        self.server_dropdown_open = false;
        self.record_local_audit("community.leave", &cid);
        self.persist_workspace();
        self.set_message("Left the community.", false, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_leave_community(&token, &cid) })
                .await;
        })
        .detach();
    }

    pub fn delete_community_action(&mut self, cid: String, cx: &mut Context<Self>) {
        self.communities.retain(|c| c.id != cid);
        let chan_ids: Vec<String> = self
            .channels
            .iter()
            .filter(|c| c.community_id == cid)
            .map(|c| c.id.clone())
            .collect();
        self.channels.retain(|c| c.community_id != cid);
        self.rich_messages.retain(|m| !chan_ids.contains(&m.channel_id));
        self.active_community_id = self
            .communities
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default();
        self.active_channel_id = self
            .channels
            .iter()
            .find(|c| c.community_id == self.active_community_id)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        self.active_modal = WorkspaceModal::None;
        self.server_dropdown_open = false;
        self.record_local_audit("community.delete", &cid);
        self.persist_workspace();
        self.set_message("Community deleted permanently.", false, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_delete_community(&token, &cid) })
                .await;
        })
        .detach();
    }

    pub fn transfer_ownership_action(&mut self, new_owner_id: String, cx: &mut Context<Self>) {
        let cid = self.active_community_id.clone();
        let mut new_owner_name = new_owner_id.clone();
        if let Some(comm) = self.communities.iter_mut().find(|c| c.id == cid) {
            comm.owner_id = new_owner_id.clone();
            if let Some(member) = comm.members.iter().find(|m| m.user_id == new_owner_id) {
                new_owner_name = member.display_name.clone();
            }
        }
        self.record_local_audit("community.transfer_owner", &new_owner_name);
        self.persist_workspace();
        self.set_message(format!("Ownership transferred to {new_owner_name}."), false, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move {
                api::api_transfer_ownership(&token, &cid, &new_owner_id)
            })
            .await;
        })
        .detach();
    }

    pub fn move_channel_action(&mut self, channel_id: String, direction: i32, cx: &mut Context<Self>) {
        let cid = self.active_community_id.clone();
        let mut list: Vec<Channel> = self
            .channels
            .iter()
            .filter(|c| c.community_id == cid)
            .cloned()
            .collect();
        list.sort_by_key(|c| (c.kind == ChannelKind::Voice, c.position));
        let Some(idx) = list.iter().position(|c| c.id == channel_id) else {
            return;
        };
        let target = idx as i32 + direction;
        if target < 0 || target as usize >= list.len() {
            return;
        }
        list.swap(idx, target as usize);
        for (i, ch) in list.iter().enumerate() {
            if let Some(local) = self.channels.iter_mut().find(|c| c.id == ch.id) {
                local.position = i as i32;
            }
        }
        self.persist_workspace();
        cx.notify();
    }

    pub fn move_role_action(&mut self, role_id: String, direction: i32, cx: &mut Context<Self>) {
        let cid = self.active_community_id.clone();
        if let Some(comm) = self.communities.iter_mut().find(|c| c.id == cid) {
            let mut roles = comm.roles.clone();
            roles.sort_by_key(|r| r.position);
            let Some(idx) = roles.iter().position(|r| r.id == role_id) else {
                return;
            };
            let target = idx as i32 + direction;
            if target < 0 || target as usize >= roles.len() {
                return;
            }
            roles.swap(idx, target as usize);
            for (i, role) in roles.iter().enumerate() {
                if let Some(local) = comm.roles.iter_mut().find(|r| r.id == role.id) {
                    local.position = i as i32;
                }
            }
        }
        self.persist_workspace();
        cx.notify();
    }

    pub fn create_role_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.new_role_name.read(cx).value().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let cid = self.active_community_id.clone();
        let palette_colors = [0xa855f7u32, 0x38bdf8, 0xfacc15, 0x3fd8a2, 0xf472b6];
        let mut created = None;
        if let Some(c) = self.communities.iter_mut().find(|c| c.id == cid) {
            let color = palette_colors[c.roles.len() % palette_colors.len()];
            let role = Role {
                id: format!("role-{}", now_secs_u64()),
                community_id: cid.clone(),
                name: name.clone(),
                color,
                position: c.roles.len() as i32,
                administrator: false,
                manage_channels: false,
                moderate_members: true,
                send_messages: true,
            };
            c.roles.push(role.clone());
            created = Some(role);
        }
        self.new_role_name.update(cx, |s, cx| s.set_value("", window, cx));
        self.record_local_audit("role.create", &name);
        self.persist_workspace();
        cx.notify();
        if let Some(role) = created {
            let token = self.session_token.clone().unwrap_or_default();
            cx.spawn(async move |_, cx| {
                let _ = cx
                    .background_spawn(async move { api::api_create_role(&token, &cid, &role) })
                    .await;
            })
            .detach();
        }
    }

    pub fn create_channel_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw_name = self.new_channel_name.read(cx).value().trim().to_owned();
        if raw_name.is_empty() {
            return;
        }
        let name = if self.new_channel_kind == ChannelKind::Voice {
            raw_name
        } else {
            raw_name.to_lowercase().replace(' ', "-")
        };
        let category = self.new_channel_cat.read(cx).value().trim().to_owned();
        let cat = if category.is_empty() {
            if self.new_channel_kind == ChannelKind::Voice {
                "VOICE CHANNELS".into()
            } else {
                "TEXT CHANNELS".into()
            }
        } else {
            category.to_uppercase()
        };
        let topic = self.new_channel_topic.read(cx).value().trim().to_owned();
        let cid = self.active_community_id.clone();
        let ch = Channel {
            id: format!("ch-{}", now_secs_u64()),
            community_id: cid.clone(),
            name: name.clone(),
            category: cat.clone(),
            kind: self.new_channel_kind,
            topic: topic.clone(),
            slow_mode_secs: self.new_channel_slow_mode,
            is_private: self.new_channel_private,
            is_nsfw: self.new_channel_nsfw,
            position: self.channels.len() as i32,
            unread_count: 0,
            mention_count: 0,
        };
        self.channels.push(ch.clone());
        self.record_local_audit("channel.create", &name);
        self.new_channel_name.update(cx, |s, cx| s.set_value("", window, cx));
        self.new_channel_topic.update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = WorkspaceModal::None;
        self.select_channel(ch.clone(), window, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move {
                    api::api_create_channel(
                        &token,
                        &cid,
                        &ch.name,
                        &ch.category,
                        ch.kind,
                        &ch.topic,
                        ch.slow_mode_secs,
                        ch.is_private,
                        ch.is_nsfw,
                    )
                })
                .await;
        })
        .detach();
    }

    pub fn submit_rich_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut body = self.chat_input.read(cx).value().trim().to_owned();
        if body.is_empty() && self.pending_attachments.is_empty() {
            return;
        }
        let mut slash_poll: Option<Poll> = None;
        let mut slash_me: Option<String> = None;
        if body.starts_with('/') {
            let mut parts = body.splitn(2, ' ');
            let cmd = parts.next().unwrap_or("").to_lowercase();
            let args = parts.next().unwrap_or("").trim().to_owned();
            match cmd.as_str() {
                "/help" => {
                    self.chat_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.set_message(
                        "Commands: /poll question | option A | option B · /shrug · /tableflip · /me action · /nick name · /topic text · /help",
                        false,
                        cx,
                    );
                    return;
                }
                "/shrug" => {
                    body = if args.is_empty() {
                        "¯\\_(ツ)_/¯".into()
                    } else {
                        format!("{args} ¯\\_(ツ)_/¯")
                    };
                }
                "/tableflip" => {
                    body = if args.is_empty() {
                        "(╯°□°)╯︵ ┻━┻".into()
                    } else {
                        format!("{args} (╯°□°)╯︵ ┻━┻")
                    };
                }
                "/me" => {
                    if args.is_empty() {
                        self.set_message("Usage: /me <action>", true, cx);
                        return;
                    }
                    slash_me = Some(args);
                }
                "/nick" => {
                    if args.is_empty() {
                        self.set_message("Usage: /nick <display name>", true, cx);
                        return;
                    }
                    self.display_name
                        .update(cx, |s, cx| s.set_value(args.clone(), window, cx));
                    if let Some(user) = self.user.as_mut() {
                        user.display_name = args.clone();
                    }
                    self.chat_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.persist_workspace();
                    self.set_message(format!("Display name set to {args}."), false, cx);
                    return;
                }
                "/topic" => {
                    let chan_id = self.active_channel_id.clone();
                    if let Some(ch) = self.channels.iter_mut().find(|c| c.id == chan_id) {
                        ch.topic = args.clone();
                    }
                    self.chat_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.persist_workspace();
                    self.set_message("Channel topic updated.", false, cx);
                    return;
                }
                "/poll" => {
                    let parts: Vec<String> = args
                        .split('|')
                        .map(|s| s.trim().to_owned())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if parts.len() < 3 {
                        self.set_message(
                            "Usage: /poll question | option A | option B",
                            true,
                            cx,
                        );
                        return;
                    }
                    slash_poll = Some(Poll {
                        question: parts[0].clone(),
                        options: parts[1..]
                            .iter()
                            .map(|label| PollOption {
                                label: label.clone(),
                                votes: 0,
                            })
                            .collect(),
                        voted_option: None,
                    });
                    body = format!("📊 {}", parts[0]);
                }
                _ => {}
            }
        }
        let cid = self.active_community_id.clone();
        let chan_id = self.active_channel_id.clone();

        // Client AutoMod & SlowMode check
        if let Some(comm) = self.communities.iter().find(|c| c.id == cid) {
            let lower = body.to_lowercase();
            if comm.block_links && (lower.contains("http://") || lower.contains("https://")) {
                self.set_message("AutoMod blocked external links in this community.", true, cx);
                return;
            }
            for w in comm.blocked_words.split(',').map(str::trim).filter(|w| !w.is_empty()) {
                if lower.contains(&w.to_lowercase()) {
                    self.set_message(format!("AutoMod blocked restricted word: {w}"), true, cx);
                    return;
                }
            }
        }
        if let Some(ch) = self.channels.iter().find(|c| c.id == chan_id) {
            if ch.slow_mode_secs > 0 {
                let now = now_secs_u64();
                if let Some(&prev) = self.last_sent_at.get(&chan_id) {
                    let wait = (ch.slow_mode_secs as u64).saturating_sub(now.saturating_sub(prev));
                    if wait > 0 {
                        self.set_message(format!("Slow mode active: wait {wait}s before posting again."), true, cx);
                        return;
                    }
                }
                self.last_sent_at.insert(chan_id.clone(), now);
            }
        }

        let author = self.current_display_name(cx);
        let handle = format!("@{}", self.current_username(cx));
        if let Some(action) = slash_me.take() {
            body = format!("*{author} {action}*");
        }
        let reply_to_id = self.replying_to_message_id.take();
        let reply_preview = reply_to_id.as_ref().and_then(|rid| {
            self.rich_messages
                .iter()
                .find(|m| &m.id == rid)
                .map(|m| format!("{}: {}", m.author, m.body.chars().take(48).collect::<String>()))
        });
        let attachments = std::mem::take(&mut self.pending_attachments);
        let msg = RichMessage {
            id: format!("msg-{}", now_secs_u64()),
            channel_id: chan_id.clone(),
            community_id: cid,
            author: author.clone(),
            author_handle: handle,
            time: "Just now".into(),
            body: body.clone(),
            reply_to_id: reply_to_id.clone(),
            reply_preview,
            pinned: false,
            saved: false,
            edited_at: String::new(),
            attachments: attachments.clone(),
            reactions: vec![],
            poll: slash_poll,
            thread_replies: vec![],
        };
        if body.contains('@') {
            self.notifications_inbox.insert(
                0,
                NotificationItem {
                    id: format!("notif-{}", now_secs_u64()),
                    kind: "mention".into(),
                    title: format!("Mention posted in #{}", self.active_channel),
                    body: body.clone(),
                    time: "Just now".into(),
                    read: true,
                    channel_id: Some(chan_id.clone()),
                },
            );
        }
        self.rich_messages.push(msg);
        self.chat_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        cx.notify();

        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move {
                    api::api_send_message(
                        &token,
                        &chan_id,
                        &author,
                        &body,
                        reply_to_id.as_deref(),
                        &attachments,
                        None,
                    )
                })
                .await;
        })
        .detach();
    }

    pub fn submit_poll_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let q = self.poll_question_input.read(cx).value().trim().to_owned();
        if q.is_empty() {
            return;
        }
        let mut options = Vec::new();
        for inp in [&self.poll_opt1_input, &self.poll_opt2_input, &self.poll_opt3_input] {
            let txt = inp.read(cx).value().trim().to_owned();
            if !txt.is_empty() {
                options.push(PollOption { label: txt, votes: 0 });
            }
        }
        if options.len() < 2 {
            self.set_message("Provide at least 2 poll options.", true, cx);
            return;
        }
        let poll = Poll {
            question: q.clone(),
            options,
            voted_option: None,
        };
        let chan_id = self.active_channel_id.clone();
        let author = self.current_display_name(cx);
        let msg = RichMessage {
            id: format!("poll-{}", now_secs_u64()),
            channel_id: chan_id.clone(),
            community_id: self.active_community_id.clone(),
            author: author.clone(),
            author_handle: format!("@{}", self.current_username(cx)),
            time: "Just now".into(),
            body: format!("📊 Poll: {q}"),
            reply_to_id: None,
            reply_preview: None,
            pinned: false,
            saved: false,
            edited_at: String::new(),
            attachments: vec![],
            reactions: vec![],
            poll: Some(poll.clone()),
            thread_replies: vec![],
        };
        self.rich_messages.push(msg);
        for inp in [
            &self.poll_question_input,
            &self.poll_opt1_input,
            &self.poll_opt2_input,
            &self.poll_opt3_input,
        ] {
            inp.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.active_modal = WorkspaceModal::None;
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move {
                    api::api_send_message(&token, &chan_id, &author, &q, None, &[], Some(&poll))
                })
                .await;
        })
        .detach();
    }

    pub fn pick_chat_attachment(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Attach file or image (max 5 MB)".into()),
        });
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let Ok(bytes) = fs::read(&path) else {
                return;
            };
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("attachment.bin")
                .to_owned();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            let mime = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                "gif" => "image/gif",
                "pdf" => "application/pdf",
                "mp4" => "video/mp4",
                _ => "application/octet-stream",
            }
            .to_owned();
            let local_preview = load_image_from_path(&path).ok();
            let local_path_str = path.to_string_lossy().into_owned();
            let res = cx
                .background_spawn(async move { api::api_upload_file(&token, &filename, &mime, &bytes) })
                .await;
            let _ = this.update(cx, |view, cx| {
                match res {
                    Ok(mut item) => {
                        item.local_path = Some(local_path_str);
                        if let Some(img) = local_preview {
                            view.attachment_preview_cache.insert(item.id.clone(), img);
                        }
                        view.pending_attachments.push(item);
                    }
                    Err(err) => view.set_message(err, true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn download_attachment_to_disk(&mut self, item: AttachmentItem, cx: &mut Context<Self>) {
        if let Some(local) = item.local_path.as_ref() {
            if let Ok(bytes) = fs::read(local) {
                let target = api::app_data_dir().join("Downloads");
                let _ = fs::create_dir_all(&target);
                let out = target.join(&item.filename);
                if fs::write(&out, bytes).is_ok() {
                    self.set_message(format!("Saved attachment to {}", out.display()), false, cx);
                    return;
                }
            }
        }
        self.set_message(format!("Attachment {} ready ({} bytes)", item.filename, item.size_bytes), false, cx);
    }

    pub fn toggle_reaction_action(&mut self, msg_id: String, emoji: String, cx: &mut Context<Self>) {
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
                if r.me {
                    r.count = r.count.saturating_sub(1);
                    r.me = false;
                } else {
                    r.count += 1;
                    r.me = true;
                }
                msg.reactions.retain(|r| r.count > 0);
            } else {
                msg.reactions.push(Reaction {
                    emoji: emoji.clone(),
                    count: 1,
                    me: true,
                });
            }
        }
        self.emoji_picker_for_msg = None;
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_react_message(&token, &msg_id, &emoji) })
                .await;
        })
        .detach();
    }

    pub fn toggle_pin_action(&mut self, msg_id: String, cx: &mut Context<Self>) {
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            msg.pinned = !msg.pinned;
        }
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_pin_message(&token, &msg_id) })
                .await;
        })
        .detach();
    }

    pub fn toggle_save_action(&mut self, msg_id: String, cx: &mut Context<Self>) {
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            msg.saved = !msg.saved;
        }
        self.persist_workspace();
        cx.notify();
    }

    pub fn vote_poll_action(&mut self, msg_id: String, opt_idx: usize, cx: &mut Context<Self>) {
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            if let Some(poll) = msg.poll.as_mut() {
                if poll.voted_option.is_none() {
                    if let Some(opt) = poll.options.get_mut(opt_idx) {
                        opt.votes += 1;
                    }
                    poll.voted_option = Some(opt_idx);
                }
            }
        }
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_vote_poll(&token, &msg_id, opt_idx) })
                .await;
        })
        .detach();
    }

    pub fn delete_message_action(&mut self, msg_id: String, cx: &mut Context<Self>) {
        self.rich_messages.retain(|m| m.id != msg_id);
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_delete_message(&token, &msg_id) })
                .await;
        })
        .detach();
    }

    pub fn submit_edit_message_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(msg_id) = self.editing_message_id.take() else {
            return;
        };
        let new_body = self.edit_message_input.read(cx).value().trim().to_owned();
        if new_body.is_empty() {
            return;
        }
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            msg.body = new_body.clone();
            msg.edited_at = "edited".into();
        }
        self.edit_message_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move { api::api_edit_message(&token, &msg_id, &new_body) })
                .await;
        })
        .detach();
    }

    pub fn submit_thread_reply_action(&mut self, msg_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.thread_reply_input.read(cx).value().trim().to_owned();
        if body.is_empty() {
            return;
        }
        let author = self.current_display_name(cx);
        let handle = format!("@{}", self.current_username(cx));
        if let Some(msg) = self.rich_messages.iter_mut().find(|m| m.id == msg_id) {
            msg.thread_replies.push(ThreadReply {
                id: format!("tr-{}", now_secs_u64()),
                author,
                author_handle: handle,
                time: "Just now".into(),
                body: body.clone(),
            });
        }
        self.thread_reply_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        let mid = msg_id.clone();
        cx.spawn(async move |_, cx| {
            let _ = cx
                .background_spawn(async move { api::api_add_thread_reply(&token, &mid, &body) })
                .await;
        })
        .detach();
    }

    pub fn submit_report_action(&mut self, target: String, window: &mut Window, cx: &mut Context<Self>) {
        let reason = self.report_reason_input.read(cx).value().trim().to_owned();
        if reason.is_empty() {
            return;
        }
        let cid = self.active_community_id.clone();
        self.reports.insert(
            0,
            ModReport {
                id: format!("rep-{}", now_secs_u64()),
                community_id: cid.clone(),
                target: target.clone(),
                reason: reason.clone(),
                status: "open".into(),
                created_at: "Just now".into(),
            },
        );
        self.record_local_audit("report.create", &target);
        self.report_reason_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.active_modal = WorkspaceModal::None;
        self.persist_workspace();
        self.set_message("Moderation report submitted.", false, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_create_report(&token, &cid, &target, &reason) })
                .await;
        })
        .detach();
    }

    pub fn request_friend_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let email = self.friend_email_input.read(cx).value().trim().to_lowercase();
        if !email.contains('@') {
            self.set_message("Enter a valid friend email address.", true, cx);
            return;
        }
        let handle = email.split('@').next().unwrap_or("friend").to_owned();
        self.friends.push(Friend {
            id: format!("fr-{}", now_secs_u64()),
            email: email.clone(),
            name: handle.clone(),
            handle: format!("@{handle}"),
            status: "pending".into(),
        });
        self.friend_email_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        self.set_message(format!("Friend request sent to @{handle}."), false, cx);
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_request_friend(&token, &email, &handle) })
                .await;
        })
        .detach();
    }

    pub fn friend_status_action(&mut self, id: String, action: &'static str, cx: &mut Context<Self>) {
        match action {
            "accept" => {
                if let Some(f) = self.friends.iter_mut().find(|f| f.id == id) {
                    f.status = "accepted".into();
                }
            }
            "block" => {
                if let Some(f) = self.friends.iter_mut().find(|f| f.id == id) {
                    f.status = "blocked".into();
                }
            }
            _ => {
                self.friends.retain(|f| f.id != id);
            }
        }
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_friend_action(&token, &id, action) })
                .await;
        })
        .detach();
    }

    pub fn send_dm_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.dm_input.read(cx).value().trim().to_owned();
        if body.is_empty() {
            return;
        }
        let thread_id = self
            .active_dm_thread_id
            .clone()
            .or_else(|| self.dm_threads.first().map(|t| t.id.clone()));
        let Some(tid) = thread_id else {
            return;
        };
        let author = self.current_display_name(cx);
        let handle = format!("@{}", self.current_username(cx));
        if let Some(th) = self.dm_threads.iter_mut().find(|t| t.id == tid) {
            th.messages.push(DmMessage {
                id: format!("dmm-{}", now_secs_u64()),
                author_name: author,
                author_handle: handle.clone(),
                time: "Just now".into(),
                body: body.clone(),
                attachments: vec![],
                read_by: vec![handle],
            });
        }
        self.dm_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_send_dm_message(&token, &tid, &body) })
                .await;
        })
        .detach();
    }

    pub fn create_group_dm_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.group_dm_title_input.read(cx).value().trim().to_owned();
        let final_title = if title.is_empty() {
            "Victus Squad DM".into()
        } else {
            title
        };
        let tid = format!("dm-grp-{}", now_secs_u64());
        self.dm_threads.push(DmThread {
            id: tid.clone(),
            title: final_title.clone(),
            is_group: true,
            members: vec!["@sophiefortune".into(), format!("@{}", self.current_username(cx))],
            unread_count: 0,
            messages: vec![],
        });
        self.active_dm_thread_id = Some(tid);
        self.group_dm_title_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.persist_workspace();
        cx.notify();
        let token = self.session_token.clone().unwrap_or_default();
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { api::api_create_dm(&token, &final_title, true, &[]) })
                .await;
        })
        .detach();
    }

    pub fn record_local_audit(&mut self, action: &str, target: &str) {
        let actor = self
            .user
            .as_ref()
            .map(|u| u.username.clone())
            .unwrap_or_else(|| "member".into());
        self.audit_logs.insert(
            0,
            AuditEntry {
                id: format!("audit-{}", now_secs_u64()),
                community_id: self.active_community_id.clone(),
                actor,
                action: action.into(),
                target: target.into(),
                created_at: "Just now".into(),
            },
        );
    }
}

fn now_secs_u64() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Render for AuthView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_profile_sync {
            self.sync_profile_inputs(window, cx);
        }

        let content = if self.user.is_some() && self.settings_open {
            self.render_settings(window, cx).into_any_element()
        } else if self.user.is_some() {
            self.render_workspace(window, cx).into_any_element()
        } else {
            self.render_auth(window, cx).into_any_element()
        };

        div()
            .size_full()
            .on_key_down(cx.listener(|view, ev: &KeyDownEvent, _window, cx| {
                if view.user.is_none() {
                    return;
                }
                let mods = ev.keystroke.modifiers;
                match ev.keystroke.key.as_str() {
                    "escape" => {
                        view.active_modal = WorkspaceModal::None;
                        view.emoji_picker_for_msg = None;
                        view.open_dropdown = None;
                        cx.notify();
                    }
                    "," if mods.control => {
                        view.settings_open = !view.settings_open;
                        cx.notify();
                    }
                    "m" | "M" if mods.control && mods.shift => {
                        view.mic_muted = !view.mic_muted;
                        cx.notify();
                    }
                    "d" | "D" if mods.control && mods.shift => {
                        view.deafened = !view.deafened;
                        cx.notify();
                    }
                    "k" | "K" if mods.control => {
                        view.active_modal = WorkspaceModal::ShortcutsHelp;
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .child(content)
    }
}

fn request_auth(
    mode: AuthMode,
    email: String,
    password: String,
    country: String,
    terms_accepted: bool,
) -> Result<AuthResponse, String> {
    let client = Client::builder()
        .https_only(API_BASE_URL.starts_with("https://"))
        .build()
        .map_err(|error| format!("Could not initialize secure networking: {error}"))?;
    let response = match mode {
        AuthMode::Login | AuthMode::PasswordReset => client
            .post(format!("{API_BASE_URL}/api/auth/login"))
            .json(&LoginPayload { email, password })
            .send(),
        AuthMode::Signup => client
            .post(format!("{API_BASE_URL}/api/auth/signup"))
            .json(&SignupPayload {
                email,
                password,
                country,
                terms_accepted,
            })
            .send(),
    }
    .map_err(|error| format!("Could not reach Vicinity securely: {error}"))?;

    let status = response.status();
    let body = response.text().unwrap_or_default();
    if !status.is_success() {
        let server_message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|json| {
                json.get("error")
                    .and_then(|value| value.as_str())
                    .map(str::to_owned)
            })
            .or_else(|| {
                let text = body.split_whitespace().collect::<Vec<_>>().join(" ");
                (!text.is_empty()).then(|| text.chars().take(240).collect::<String>())
            });

        return Err(server_message.unwrap_or_else(|| {
            format!(
                "Vicinity API returned HTTP {} with no error details.",
                status.as_u16()
            )
        }));
    }

    serde_json::from_str::<AuthResponse>(&body).map_err(|_| {
        format!(
            "Vicinity API returned an invalid response (HTTP {}).",
            status.as_u16()
        )
    })
}

fn request_profile(
    token: &str,
    display_name: String,
    username: String,
    phone: String,
    about_me: String,
    banner_url: String,
) -> Result<Option<PublicUser>, String> {
    let client = Client::builder()
        .https_only(API_BASE_URL.starts_with("https://"))
        .build()
        .map_err(|error| format!("Could not initialize networking: {error}"))?;
    let response = client
        .put(format!("{API_BASE_URL}/api/auth/me/profile"))
        .bearer_auth(token)
        .json(&ProfilePayload {
            display_name,
            username,
            phone,
            about_me,
            banner_url,
        })
        .send()
        .map_err(|error| format!("Could not reach Vicinity: {error}"))?;
    let status = response.status();
    if status.as_u16() == 404 {
        return Ok(None);
    }
    let body = response.text().unwrap_or_default();
    if !status.is_success() {
        return Err(serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|json| json.get("error").and_then(|value| value.as_str()).map(str::to_owned))
            .unwrap_or_else(|| format!("Vicinity API returned HTTP {}.", status.as_u16())));
    }
    serde_json::from_str::<PublicUser>(&body)
        .map(Some)
        .map_err(|_| format!("Vicinity API returned an invalid response (HTTP {}).", status.as_u16()))
}

fn request_password_change(
    token: &str,
    current_password: String,
    new_password: String,
) -> Result<(), String> {
    let client = Client::builder()
        .https_only(API_BASE_URL.starts_with("https://"))
        .build()
        .map_err(|error| format!("Could not initialize networking: {error}"))?;
    let response = client
        .put(format!("{API_BASE_URL}/api/auth/me/password"))
        .bearer_auth(token)
        .json(&PasswordPayload {
            current_password,
            new_password,
        })
        .send()
        .map_err(|error| format!("Could not reach Vicinity: {error}"))?;
    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    if status.as_u16() == 404 {
        return Err("Password update requires the latest Vicinity server deployment.".into());
    }
    let body = response.text().unwrap_or_default();
    let msg = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|json| json.get("error").and_then(|value| value.as_str()).map(str::to_owned))
        .or_else(|| {
            let text = body.split_whitespace().collect::<Vec<_>>().join(" ");
            (!text.is_empty()).then(|| text.chars().take(240).collect::<String>())
        })
        .unwrap_or_else(|| format!("Could not update password (HTTP {}).", status.as_u16()));
    Err(msg)
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        append_crash_log("panic", &info.to_string());
    }));
    start_update_check();
    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let _ = ThemePreference::Dark;
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Vicinity".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..WindowOptions::default()
        };
        open_window(options, cx, |window, cx| {
            cx.new(|cx| AuthView::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
