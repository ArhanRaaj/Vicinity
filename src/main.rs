#![cfg_attr(windows, windows_subsystem = "windows")]

mod i18n;
mod ui;

use crate::ui::theme::{ThemePreference};
use crate::ui::{
    API_BASE_URL, AppearanceSettings, AuthMode, AuthResponse, AuthView, BUILD_ID, COUNTRIES,
    ChatMessage, LoginPayload, NotificationSettings, PasswordPayload, PrivacySettings,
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
            |value: &std::path::Path| format!("'{}'", value.display().to_string().replace('\'', "''"));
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

impl AuthView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = AppearanceSettings::default();
        let voice = VoiceSettings::default();

        Self {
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
            country: COUNTRIES[0].to_owned(),
            country_index: 0,
            display_name: cx.new(|cx| InputState::new(window, cx).default_value("Sophie Fortune")),
            username: cx.new(|cx| InputState::new(window, cx).default_value("sophiefortune")),
            profile_email: cx.new(|cx| InputState::new(window, cx).default_value("sophie@example.com")),
            phone: cx.new(|cx| InputState::new(window, cx).placeholder("Add a phone number")),
            about_me: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("Digital artist exploring VR, 3D art and community spaces.")
                    .placeholder("Tell people about yourself")
            }),
            banner_url: cx.new(|cx| InputState::new(window, cx).placeholder("Paste a banner image URL")),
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
            search_query: cx.new(|cx| InputState::new(window, cx).placeholder("Search settings")),
            chat_input: cx.new(|cx| InputState::new(window, cx).placeholder("Message #general")),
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
            active_space: SpaceRailItem::Home,
            active_channel: "general",
            mic_muted: false,
            deafened: false,
            open_dropdown: None,
            banner_preset: 0,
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
            messages: vec![
                ChatMessage {
                    author: "Vicinity".into(),
                    handle: "@vicinity".into(),
                    time: "Today".into(),
                    channel: "general".into(),
                    body: "Welcome to the updated Vicinity desktop experience. Customize your profile, security, notifications, privacy, and appearance anytime from Settings.".into(),
                },
                ChatMessage {
                    author: "Victus Cloud".into(),
                    handle: "@victuscloud".into(),
                    time: "Today".into(),
                    channel: "announcements".into(),
                    body: "Vicinity Desktop now ships with the new unified dark-violet workspace, Security Center, Notifications matrix, Privacy controls, and live Theme & Accent customization.".into(),
                },
                ChatMessage {
                    author: "Engineering".into(),
                    handle: "@dev".into(),
                    time: "Today".into(),
                    channel: "development".into(),
                    body: "Built in Rust with GPUI Kit. Share feedback or open Settings -> Appearance to preview Dark, Light, and custom accent palettes.".into(),
                },
            ],
        }
    }

    pub fn set_message(&mut self, message: impl Into<String>, is_error: bool, cx: &mut Context<Self>) {
        self.message = message.into();
        self.message_is_error = is_error;
        cx.notify();
    }

    pub fn switch_mode(&mut self, cx: &mut Context<Self>) {
        self.mode = match self.mode {
            AuthMode::Login => AuthMode::Signup,
            AuthMode::Signup => AuthMode::Login,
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

    pub fn sync_profile_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(user) = self.user.clone() {
            let display_name = if user.display_name.trim().is_empty() {
                "Vicinity member".to_owned()
            } else {
                user.display_name
            };
            let username = if user.username.trim().is_empty() {
                "member".to_owned()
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
                    Ok(user) => {
                        view.user = Some(user);
                        view.pending_profile_sync = true;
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
        let password = self.password.read(cx).value().to_string();
        let confirm_password = self.confirm_password.read(cx).value().to_string();
        let country = self.country.trim().to_owned();

        if !email.contains('@') || !email.contains('.') {
            self.set_message("Enter a valid email address.", true, cx);
            return;
        }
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
                    Ok(response) => {
                        view.session_token = Some(response.token);
                        view.user = Some(response.user);
                        view.pending_profile_sync = true;
                        view.message.clear();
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
}

impl Render for AuthView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_profile_sync {
            self.sync_profile_inputs(window, cx);
        }

        if self.user.is_some() && self.settings_open {
            self.render_settings(window, cx).into_any_element()
        } else if self.user.is_some() {
            self.render_workspace(window, cx).into_any_element()
        } else {
            self.render_auth(window, cx).into_any_element()
        }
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
        AuthMode::Login => client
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
) -> Result<PublicUser, String> {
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
    let body = response.text().unwrap_or_default();
    if !status.is_success() {
        return Err(serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|json| json.get("error").and_then(|value| value.as_str()).map(str::to_owned))
            .unwrap_or_else(|| format!("Vicinity API returned HTTP {}.", status.as_u16())));
    }
    serde_json::from_str::<PublicUser>(&body)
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
    start_update_check();
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let _ = ThemePreference::Dark;
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| AuthView::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
