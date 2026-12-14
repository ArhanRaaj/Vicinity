#![cfg_attr(windows, windows_subsystem = "windows")]

mod i18n;

use gpui_kit::component::Disableable;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputState},
};
use gpui_kit::*;
use i18n::I18n;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};
use std::{env, fs, process::Command, thread};

const UPDATE_REPOSITORY: &str = "ArhanRaaj/Vicinity";
const BUILD_ID: &str = match option_env!("VICINITY_BUILD_ID") {
    Some(value) => value,
    None => "dev",
};

// The EXE talks to the configured API endpoint. It never contains PostgreSQL
// credentials and never connects directly to the database.
const API_BASE_URL: &str = match option_env!("VICINITY_API_URL") {
    Some(value) => value,
    None => "http://paid5.victuscloud.com:25578",
};

const PURPLE: u32 = 0x5b2acb;
const PURPLE_DARK: u32 = 0x39208d;
const LAVENDER: u32 = 0xf7f4ff;
const INK: u32 = 0x211b2d;
const MUTED: u32 = 0x746d80;
const LINE: u32 = 0xe9e3f2;
const WHITE: u32 = 0xffffff;
const GREEN: u32 = 0x228b69;
const RED: u32 = 0xb14355;

fn embedded_png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

fn vicinity_mark() -> Arc<Image> {
    static MARK: OnceLock<Arc<Image>> = OnceLock::new();
    MARK.get_or_init(|| embedded_png(include_bytes!("../assets/vicinity-new-mark.png")))
        .clone()
}

fn auth_background() -> Arc<Image> {
    static BACKGROUND: OnceLock<Arc<Image>> = OnceLock::new();
    BACKGROUND
        .get_or_init(|| embedded_png(include_bytes!("../assets/vicinity-auth-background.png")))
        .clone()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Login,
    Signup,
}

#[derive(Clone, Serialize)]
struct SignupPayload {
    email: String,
    password: String,
    country: String,
    terms_accepted: bool,
}

#[derive(Clone, Serialize)]
struct LoginPayload {
    email: String,
    password: String,
}

#[derive(Clone, Serialize)]
struct ProfilePayload {
    display_name: String,
    username: String,
    phone: String,
    about_me: String,
    banner_url: String,
}

#[derive(Clone, Deserialize)]
struct PublicUser {
    id: String,
    email: String,
    country: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    status_message: String,
    #[serde(default = "default_presence")]
    presence: String,
    #[serde(default)]
    phone: String,
    #[serde(default)]
    about_me: String,
    #[serde(default)]
    banner_url: String,
}

fn default_presence() -> String {
    "online".into()
}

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
        let client = match Client::builder().https_only(true).user_agent("Vicinity-Updater").build() {
            Ok(client) => client,
            Err(_) => return,
        };
        let release = match client
            .get(format!("https://api.github.com/repos/{UPDATE_REPOSITORY}/releases/latest"))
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
        let Some(asset) = release.assets.iter().find(|asset| asset.name == "Vicinity-Windows.zip") else {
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
        let Ok(executable) = env::current_exe() else { return; };
        let Some(_install_dir) = executable.parent() else { return; };
        let unpack_dir = env::temp_dir().join(format!("vicinity-update-{}-unpacked", release.tag_name));
        let quote = |value: &std::path::Path| format!("'{}'", value.display().to_string().replace('\'', "''"));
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

#[derive(Clone, Deserialize)]
struct AuthResponse {
    token: String,
    user: PublicUser,
}

struct AuthView {
    copy: I18n,
    mode: AuthMode,
    email: Entity<InputState>,
    password: Entity<InputState>,
    confirm_password: Entity<InputState>,
    country: String,
    country_index: usize,
    display_name: Entity<InputState>,
    username: Entity<InputState>,
    phone: Entity<InputState>,
    about_me: Entity<InputState>,
    banner_url: Entity<InputState>,
    terms_accepted: bool,
    busy: bool,
    message: String,
    message_is_error: bool,
    user: Option<PublicUser>,
    session_token: Option<String>,
    settings_open: bool,
    auth_task: Option<Task<()>>,
}

impl AuthView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            copy: I18n::english(),
            mode: AuthMode::Login,
            email: cx.new(|cx| InputState::new(window, cx).placeholder("you@example.com")),
            password: cx.new(|cx| InputState::new(window, cx).placeholder("At least 8 characters")),
            confirm_password: cx
                .new(|cx| InputState::new(window, cx).placeholder("Repeat your password")),
            country: COUNTRIES[0].to_owned(),
            country_index: 0,
            display_name: cx.new(|cx| InputState::new(window, cx).default_value("Vicinity member")),
            username: cx.new(|cx| InputState::new(window, cx).default_value("member")),
            phone: cx.new(|cx| InputState::new(window, cx).placeholder("Add a phone number")),
            about_me: cx.new(|cx| InputState::new(window, cx).placeholder("Tell people about yourself")),
            banner_url: cx.new(|cx| InputState::new(window, cx).placeholder("Paste a banner image URL")),
            terms_accepted: false,
            busy: false,
            message: String::new(),
            message_is_error: true,
            user: None,
            session_token: None,
            settings_open: false,
            auth_task: None,
        }
    }

    fn field(label: String, state: &Entity<InputState>, password: bool) -> impl IntoElement {
        let input = Input::new(state).appearance(false).bordered(false).w_full();
        let input = if password { input.mask_toggle() } else { input };

        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_sm().text_color(rgb(INK)).child(label))
            .child(
                div()
                    .w_full()
                    .h(px(48.))
                    .px_3()
                    .flex()
                    .items_center()
                    .bg(rgb(WHITE))
                    .border_1()
                    .border_color(rgb(LINE))
                    .rounded_lg()
                    .child(input),
            )
    }

    fn settings_field(label: &str, state: &Entity<InputState>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_xs().text_color(rgb(0xbcb9d0)).child(label.to_owned()))
            .child(
                div()
                    .h(px(38.))
                    .px_3()
                    .flex()
                    .items_center()
                    .bg(rgb(0x171932))
                    .border_1()
                    .border_color(rgb(0x3a3d5e))
                    .rounded_md()
                    .child(Input::new(state).appearance(false).bordered(false).w_full()),
            )
    }

    fn set_message(&mut self, message: impl Into<String>, is_error: bool, cx: &mut Context<Self>) {
        self.message = message.into();
        self.message_is_error = is_error;
        cx.notify();
    }

    fn switch_mode(&mut self, cx: &mut Context<Self>) {
        self.mode = match self.mode {
            AuthMode::Login => AuthMode::Signup,
            AuthMode::Signup => AuthMode::Login,
        };
        self.message.clear();
        self.terms_accepted = false;
        cx.notify();
    }

    fn select_next_country(&mut self, cx: &mut Context<Self>) {
        self.country_index = (self.country_index + 1) % COUNTRIES.len();
        self.country = COUNTRIES[self.country_index].to_owned();
        cx.notify();
    }

    fn save_profile(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.session_token.clone() else { return; };
        let display_name = self.display_name.read(cx).value().to_string().trim().to_owned();
        let username = self.username.read(cx).value().to_string().trim().to_owned();
        let phone = self.phone.read(cx).value().to_string().trim().to_owned();
        let about_me = self.about_me.read(cx).value().to_string().trim().to_owned();
        let banner_url = self.banner_url.read(cx).value().to_string().trim().to_owned();
        self.busy = true;
        self.message = "Saving your profile…".into();
        self.message_is_error = false;
        cx.notify();
        self.auth_task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move {
                request_profile(&token, display_name, username, phone, about_me, banner_url)
            }).await;
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                match result {
                    Ok(user) => { view.user = Some(user); view.message = "Profile saved.".into(); view.message_is_error = false; }
                    Err(error) => { view.message = error; view.message_is_error = true; }
                }
                cx.notify();
            });
        }));
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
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
                        view.message = "You’re signed in. Welcome to Vicinity.".into();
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

    fn render_auth(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_signup = self.mode == AuthMode::Signup;
        let heading = if is_signup {
            self.copy.text("auth-signup-heading")
        } else {
            self.copy.text("auth-login-heading")
        };
        let subtitle = if is_signup {
            self.copy.text("auth-signup-subtitle")
        } else {
            self.copy.text("auth-login-subtitle")
        };
        let action_label = if self.busy {
            self.copy.text("auth-connecting")
        } else if is_signup {
            self.copy.text("auth-create-account")
        } else {
            self.copy.text("auth-sign-in")
        };
        let switch_label = if is_signup {
            self.copy.text("auth-signup-switch")
        } else {
            self.copy.text("auth-login-switch")
        };

        div()
            .size_full()
            .flex()
            .relative()
            .bg(rgb(LAVENDER))
            .child(
                img(auth_background())
                    .absolute()
                    .inset_0()
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .w(px(390.))
                    .h_full()
                    .p(px(44.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .bg(rgb(PURPLE_DARK))
                    .text_color(rgb(WHITE))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                img(vicinity_mark())
                                    .w(px(58.))
                                    .h(px(58.))
                                    .object_fit(ObjectFit::Contain)
                                    .rounded_xl(),
                            )
                            .child(div().text_size(px(30.)).font_weight(FontWeight::BOLD).child("Vicinity")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(div().text_size(px(32.)).font_weight(FontWeight::BOLD).child("Your people.\nYour place.\nYour vicinity."))
                            .child(div().text_size(px(16.)).text_color(rgb(0xe6ddff)).child("A community space built around belonging, conversation, and the Victus Cloud journey."))
                            .child(
                                div()
                                    .mt_4()
                                    .px_3()
                                    .py_2()
                                    .w(px(270.))
                                    .bg(rgb(0x4d2fa7))
                                    .rounded_lg()
                                    .text_sm()
                                    .text_color(rgb(0xffdf7b))
                                    .child("No Shop. No Orbs. No Nitro. Just community."),
                            ),
                    )
                    .child(div().text_sm().text_color(rgb(0xcfc2f4)).child("© 2026 Victus Cloud · Vicinity")),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(32.))
                    .child(
                        div()
                            .w(px(520.))
                            .max_w_full()
                            .p(px(44.))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .bg(rgb(WHITE))
                            .border_1()
                            .border_color(rgb(LINE))
                            .rounded_xl()
                            .child(div().text_size(px(30.)).font_weight(FontWeight::BOLD).text_color(rgb(INK)).child(heading))
                            .child(div().text_size(px(15.)).text_color(rgb(MUTED)).child(subtitle))
                            .child(div().h(px(8.)))
                            .child(Self::field(self.copy.text("auth-email"), &self.email, false))
                            .child(Self::field(self.copy.text("auth-password"), &self.password, true))
                            .children(if is_signup {
                                Some(Self::field(self.copy.text("auth-confirm-password"), &self.confirm_password, true))
                            } else {
                                None
                            })
                            .children(if is_signup {
                                Some(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().text_sm().text_color(rgb(INK)).child(self.copy.text("auth-country")))
                                        .child(
                                            Button::new("country-select")
                                                .text()
                                                .label(format!("{}  ▾", COUNTRIES[self.country_index]))
                                                .w_full()
                                                .h(px(48.))
                                                .on_click(cx.listener(|view, _, _, cx| view.select_next_country(cx))),
                                        ),
                                )
                            } else {
                                None
                            })
                            .children(if is_signup {
                                Some(
                                    Checkbox::new("terms")
                                        .label(self.copy.text("auth-terms"))
                                        .checked(self.terms_accepted)
                                        .on_change(cx.listener(|view, checked, _, cx| {
                                            view.terms_accepted = *checked;
                                            cx.notify();
                                        })),
                                )
                            } else {
                                None
                            })
                            .children(if self.message.is_empty() {
                                None
                            } else {
                                Some(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(if self.message_is_error { RED } else { GREEN }))
                                        .child(self.message.clone()),
                                )
                            })
                            .child(
                                Button::new("submit-auth")
                                    .primary()
                                    .label(action_label)
                                    .disabled(self.busy)
                                    .w_full()
                                    .h(px(46.))
                                    .on_click(cx.listener(|view, _, _, cx| view.submit(cx))),
                            )
                            .child(
                                Button::new("switch-auth")
                                    .text()
                                    .label(switch_label)
                                    .w_full()
                                    .on_click(cx.listener(|view, _, _, cx| view.switch_mode(cx))),
                            )
                            .child(div().text_xs().text_color(rgb(MUTED)).child(format!("{} · {}", self.copy.text("auth-secure-connection"), API_BASE_URL))),
                    ),
            )
    }

    fn render_workspace(&mut self, _cx: &mut Context<Self>) -> impl IntoElement {
        let user = self.user.as_ref();
        let email = user
            .map(|user| user.email.clone())
            .unwrap_or_else(|| "member".into());
        let country = user
            .map(|user| user.country.clone())
            .unwrap_or_else(|| "Unknown".into());
        let display_name = user
            .map(|user| user.display_name.clone())
            .unwrap_or_else(|| "Vicinity member".into());
        let username = user
            .map(|user| user.username.clone())
            .unwrap_or_else(|| "member".into());
        let presence = user
            .map(|user| user.presence.clone())
            .unwrap_or_else(|| "online".into());

        div()
            .size_full()
            .flex()
            .bg(rgb(WHITE))
            .child(
                div()
                    .w(px(78.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py(px(22.))
                    .bg(rgb(PURPLE_DARK))
                    .child(
                        img(vicinity_mark())
                            .w(px(42.))
                            .h(px(42.))
                            .object_fit(ObjectFit::Contain)
                            .rounded_xl(),
                    )
                    .child(div().h(px(1.)).w(px(36.)).bg(rgb(0x6247b6)))
                    .children(["⌂", "⚙", "+"].into_iter().map(|icon| {
                        let is_settings = icon == "⚙";
                        Button::new(format!("nav-{icon}"))
                            .text()
                            .label(icon)
                            .w(px(42.))
                            .h(px(42.))
                            .on_click(_cx.listener(move |view, _, _, cx| {
                                if is_settings {
                                    view.settings_open = true;
                                    cx.notify();
                                }
                            }))
                    })),
            )
            .child(
                div()
                    .w(px(245.))
                    .h_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .bg(rgb(LAVENDER))
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(INK))
                            .child("Vicinity"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(MUTED))
                            .child("TEXT CHANNELS"),
                    )
                    .children(
                        ["general", "announcements", "development"]
                            .into_iter()
                            .map(|name| {
                                div()
                                    .w_full()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .text_color(rgb(if name == "general" { PURPLE } else { MUTED }))
                                    .bg(rgb(if name == "general" {
                                        0xebe4ff
                                    } else {
                                        LAVENDER
                                    }))
                                    .child(format!("#  {name}"))
                            }),
                    )
                    .child(
                        div()
                            .mt_auto()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(INK))
                                    .child(display_name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(MUTED))
                                    .child(format!("@{username} · {presence} · {country}")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .p(px(32.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(INK))
                            .child("Welcome to Vicinity"),
                    )
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child("Your account is connected to the Vicinity service."),
                    )
                    .child(
                        div()
                            .mt_4()
                            .p(px(24.))
                            .bg(rgb(LAVENDER))
                            .rounded_xl()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(INK))
                                    .child(format!("Your community starts here · {email}")),
                            ),
                    )
                    .child(
                        div()
                            .p(px(24.))
                            .bg(rgb(0xfaf8ff))
                            .border_1()
                            .border_color(rgb(LINE))
                            .rounded_xl()
                            .child(div().text_size(px(18.)).font_weight(FontWeight::BOLD).text_color(rgb(INK)).child("Profile"))
                            .child(div().mt_2().text_color(rgb(MUTED)).child(format!("Display name: {display_name}  ·  Username: @{username}")))
                            .child(div().mt_1().text_color(rgb(MUTED)).child(format!("Status: {}  ·  Presence: {presence}", user.map(|u| u.status_message.clone()).unwrap_or_default()))),
                    ),
            )
    }

    fn render_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let user = self.user.as_ref();
        let display_name = user.map(|u| u.display_name.clone()).unwrap_or_else(|| "Vicinity member".into());
        let username = user.map(|u| u.username.clone()).unwrap_or_else(|| "member".into());

        div()
            .size_full()
            .flex()
            .bg(rgb(0x1f2140))
            .child(
                div()
                    .w(px(78.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py(px(22.))
                    .bg(rgb(PURPLE_DARK))
                    .child(img(vicinity_mark()).w(px(42.)).h(px(42.)).object_fit(ObjectFit::Contain).rounded_xl())
                    .child(div().h(px(1.)).w(px(36.)).bg(rgb(0x6247b6)))
                    .child(
                        Button::new("settings-home")
                            .text()
                            .label("⌂")
                            .w(px(42.))
                            .h(px(42.))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.settings_open = false;
                                cx.notify();
                            })),
                    )
                    .child(div().w(px(42.)).h(px(42.)).flex().items_center().justify_center().bg(rgb(0x4d2fa7)).rounded_xl().text_size(px(18.)).text_color(rgb(WHITE)).child("⚙"))
                    .child(div().mt_auto().h(px(80.)).w(px(58.)).bg(rgb(0x5c408f)).rounded_md().child(div().p(px(8.)).text_color(rgb(0xf2dcff)).child("〰〰〰")))
                    .child(div().flex().items_center().gap_2().child(img(vicinity_mark()).w(px(30.)).h(px(30.)).object_fit(ObjectFit::Contain).rounded_lg()).child(div().text_xs().text_color(rgb(WHITE)).child(username.clone()))),
            )
            .child(
                div()
                    .w(px(210.))
                    .h_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .bg(rgb(0x62518d))
                    .child(div().text_size(px(20.)).font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Settings"))
                    .child(div().mt_3().text_xs().font_weight(FontWeight::BOLD).text_color(rgb(0xd8d1ea)).child("ACCOUNT"))
                    .children(["My Profile", "Security", "Notifications", "Privacy", "Appearance", "Voice & Audio"].into_iter().enumerate().map(|(index, label)| {
                        div()
                            .w_full()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .text_color(rgb(if index == 0 { WHITE } else { 0xe7e2f3 }))
                            .bg(rgb(if index == 0 { 0x392b68 } else { 0x62518d }))
                            .child(label)
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .p(px(30.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Account Settings"))
                    .child(div().text_sm().text_color(rgb(0xbcb9d0)).child("Manage your profile, sign-in details and account."))
                    .child(
                        div()
                            .h(px(115.))
                            .w_full()
                            .rounded_xl()
                            .bg(rgb(0x1dbee0))
                            .child(div().p(px(20.)).text_color(rgb(WHITE)).text_size(px(19.)).font_weight(FontWeight::BOLD).child("Make Vicinity feel like you"))
                            .child(Button::new("edit-banner").secondary().label("Edit banner").on_click(cx.listener(|view, _, _, cx| { view.message = "Enter a banner image URL below, then save changes.".into(); view.message_is_error = false; cx.notify(); }))),
                    )
                    .child(
                        div()
                            .p(px(20.))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .bg(rgb(0x292b49))
                            .border_1()
                            .border_color(rgb(0x3e4165))
                            .rounded_xl()
                            .child(div().flex().items_center().gap_3().child(img(vicinity_mark()).w(px(56.)).h(px(56.)).object_fit(ObjectFit::Contain).rounded_xl()).child(div().flex().flex_col().gap_1().child(div().font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child(display_name.clone())).child(div().text_sm().text_color(rgb(0xbcb9d0)).child(format!("@{username}")))).child(Button::new("change-photo").primary().label("Change photo")).child(Button::new("remove-photo").secondary().label("Remove")))
                            .child(div().flex().gap_3().children([Self::settings_field("Display name", &self.display_name), Self::settings_field("Username", &self.username)]))
                            .child(div().flex().gap_3().children([Self::settings_field("Email", &self.email), Self::settings_field("Phone", &self.phone)]))
                            .child(Self::settings_field("About me", &self.about_me))
                            .child(Self::settings_field("Banner image URL", &self.banner_url))
                            .child(Button::new("save-profile").primary().label(if self.busy { "Saving…" } else { "Save changes" }).on_click(cx.listener(|view, _, _, cx| view.save_profile(cx)))),
                    )
                    .child(
                        div()
                            .p(px(20.))
                            .bg(rgb(0x292b49))
                            .border_1()
                            .border_color(rgb(0x3e4165))
                            .rounded_xl()
                            .child(div().text_size(px(18.)).font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Password"))
                            .child(div().mt_2().text_sm().text_color(rgb(0xbcb9d0)).child("Use at least 12 characters you don’t use elsewhere"))
                            .child(Button::new("change-password").secondary().label("Change password").mt_3()),
                    )
                    .child(
                        div()
                            .p(px(20.))
                            .bg(rgb(0x292b49))
                            .border_1()
                            .border_color(rgb(0xf2d9de))
                            .rounded_xl()
                            .child(div().text_size(px(18.)).font_weight(FontWeight::BOLD).text_color(rgb(RED)).child("Delete account"))
                            .child(div().mt_2().text_sm().text_color(rgb(0xbcb9d0)).child("Permanently removes your profile and data."))
                            .child(Button::new("delete-account").text().label("Delete account").mt_3()),
                    ),
            )
            .child(
                div()
                    .w(px(220.))
                    .h_full()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .bg(rgb(0x2a2c49))
                    .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(rgb(MUTED)).child("ACCOUNT STATUS"))
                    .child(div().p(px(16.)).bg(rgb(0x3b3e5d)).rounded_md().child(div().font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Email")).child(div().mt_1().text_sm().text_color(rgb(0x5ce0b1)).child("Verified")))
                    .child(div().p(px(16.)).bg(rgb(0x3b3e5d)).rounded_md().child(div().font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Two-factor")).child(div().mt_1().text_sm().text_color(rgb(0x5ce0b1)).child("On")))
                    .child(div().p(px(16.)).bg(rgb(0x3b3e5d)).rounded_md().child(div().font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Phone")).child(div().mt_1().text_sm().text_color(rgb(0xffc05a)).child("Not added")))
                    .child(div().p(px(16.)).bg(rgb(0x3b3e5d)).rounded_md().child(div().font_weight(FontWeight::BOLD).text_color(rgb(WHITE)).child("Active sessions")).child(div().mt_1().text_sm().text_color(rgb(WHITE)).child("1 device")))
                    .child(div().mt_auto().text_xs().text_color(rgb(MUTED)).child("Connected accounts"))
                    .child(div().p(px(16.)).bg(rgb(0x3b3e5d)).rounded_md().text_color(rgb(WHITE)).child("◎  @vicinity"))
                    .child(div().mt_auto().text_xs().text_color(rgb(MUTED)).child("Vicinity · Victus Cloud")),
            )
    }
}

const COUNTRIES: &[&str] = &[
    "India", "United States", "United Kingdom", "Canada", "Australia", "Germany",
    "France", "Singapore", "United Arab Emirates", "Japan", "Brazil", "Other",
];

impl Render for AuthView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.user.is_some() && self.settings_open {
            self.render_settings(cx).into_any_element()
        } else if self.user.is_some() {
            self.render_workspace(cx).into_any_element()
        } else {
            self.render_auth(cx).into_any_element()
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
        .json(&ProfilePayload { display_name, username, phone, about_me, banner_url })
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

fn main() {
    start_update_check();
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| AuthView::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
