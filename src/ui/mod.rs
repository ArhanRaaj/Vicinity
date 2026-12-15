pub mod api;
pub mod auth;
pub mod components;
pub mod mic;
pub mod modals;
pub mod models;
pub mod settings;
pub mod shell;
pub mod theme;
pub mod workspace;

use crate::i18n::I18n;
use gpui_kit::component::{input::InputState, slider::SliderState};
use gpui_kit::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use theme::{AccentColor, MessageDensity, Palette, ThemePreference};

pub const UPDATE_REPOSITORY: &str = "ArhanRaaj/Vicinity";
pub const BUILD_ID: &str = match option_env!("VICINITY_BUILD_ID") {
    Some(value) => value,
    None => "dev",
};

pub const API_BASE_URL: &str = match option_env!("VICINITY_API_URL") {
    Some(value) => value,
    None => "http://paid5.victuscloud.com:25578",
};

pub const COUNTRIES: &[&str] = &[
    "India",
    "United States",
    "United Kingdom",
    "Canada",
    "Australia",
    "Germany",
    "France",
    "Singapore",
    "United Arab Emirates",
    "Japan",
    "Brazil",
    "Other",
];

pub fn embedded_png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

pub fn embedded_svg(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}

pub fn figma_logo_top() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/logo-top.svg")))
        .clone()
}

pub fn figma_orb1() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_png(include_bytes!("../../assets/figma/orb1.png")))
        .clone()
}

pub fn figma_orb2() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_png(include_bytes!("../../assets/figma/orb2.png")))
        .clone()
}

pub fn figma_orb3() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_png(include_bytes!("../../assets/figma/orb3.png")))
        .clone()
}

pub fn figma_explore() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/explore.svg")))
        .clone()
}

pub fn figma_logo_add() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/logo-add.svg")))
        .clone()
}

pub fn figma_selected_effects() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/selected-effects.svg")))
        .clone()
}

pub fn figma_selected_pill() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/selected-pill.svg")))
        .clone()
}

pub fn figma_mic_hex() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_svg(include_bytes!("../../assets/figma/mic-hex.svg")))
        .clone()
}

pub fn figma_profile_hex() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    IMG.get_or_init(|| embedded_png(include_bytes!("../../assets/figma/profile-hex.png")))
        .clone()
}

pub fn vicinity_mark() -> Arc<Image> {
    static MARK: OnceLock<Arc<Image>> = OnceLock::new();
    MARK.get_or_init(|| embedded_png(include_bytes!("../../assets/vicinity-new-mark.png")))
        .clone()
}

pub fn auth_background() -> Arc<Image> {
    static BACKGROUND: OnceLock<Arc<Image>> = OnceLock::new();
    BACKGROUND
        .get_or_init(|| embedded_png(include_bytes!("../../assets/vicinity-auth-background.png")))
        .clone()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    Login,
    Signup,
    PasswordReset,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    MyProfile,
    Security,
    Notifications,
    Privacy,
    Appearance,
    VoiceAndAudio,
}

impl SettingsTab {
    pub const ALL: [Self; 6] = [
        Self::MyProfile,
        Self::Security,
        Self::Notifications,
        Self::Privacy,
        Self::Appearance,
        Self::VoiceAndAudio,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::MyProfile => "My Profile",
            Self::Security => "Security",
            Self::Notifications => "Notifications",
            Self::Privacy => "Privacy",
            Self::Appearance => "Appearance",
            Self::VoiceAndAudio => "Voice & Audio",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpaceRailItem {
    Home,
    Communities,
    Media,
    Settings,
}

#[derive(Clone, Serialize)]
pub struct SignupPayload {
    pub email: String,
    pub password: String,
    pub country: String,
    pub terms_accepted: bool,
}

#[derive(Clone, Serialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Serialize)]
pub struct ProfilePayload {
    pub display_name: String,
    pub username: String,
    pub phone: String,
    pub about_me: String,
    pub banner_url: String,
}

#[derive(Clone, Serialize)]
pub struct PasswordPayload {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct PublicUser {
    pub id: String,
    pub email: String,
    pub country: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub status_message: String,
    #[serde(default = "default_presence")]
    pub presence: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub about_me: String,
    #[serde(default)]
    pub banner_url: String,
    #[serde(default)]
    pub email_verified: bool,
}

fn default_presence() -> String {
    "online".into()
}

#[derive(Clone, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: PublicUser,
}

#[derive(Clone)]
pub struct SessionDevice {
    pub id: &'static str,
    pub name: String,
    pub subtitle: String,
    pub current: bool,
}

#[derive(Clone)]
pub struct BlockedPerson {
    pub name: String,
    pub handle: String,
}

#[derive(Clone)]
pub struct SecuritySettings {
    pub authenticator_app: bool,
    pub sms_codes: bool,
    pub backup_codes_saved: bool,
    pub show_backup_codes: bool,
    pub sessions: Vec<SessionDevice>,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        let device_name = if cfg!(target_os = "windows") {
            "Vicinity for Windows"
        } else if cfg!(target_os = "macos") {
            "Vicinity for Mac"
        } else {
            "Vicinity for Linux"
        };
        Self {
            authenticator_app: true,
            sms_codes: false,
            backup_codes_saved: false,
            show_backup_codes: false,
            sessions: vec![
                SessionDevice {
                    id: "current",
                    name: device_name.into(),
                    subtitle: "This device · Active now".into(),
                    current: true,
                },
                SessionDevice {
                    id: "android",
                    name: "Vicinity for Android".into(),
                    subtitle: "Last active 2 days ago".into(),
                    current: false,
                },
            ],
        }
    }
}

#[derive(Clone)]
pub struct NotificationSettings {
    pub dm_push: bool,
    pub dm_email: bool,
    pub mentions_push: bool,
    pub mentions_email: bool,
    pub friends_push: bool,
    pub friends_email: bool,
    pub members_push: bool,
    pub members_email: bool,
    pub events_push: bool,
    pub events_email: bool,
    pub news_push: bool,
    pub news_email: bool,
    pub quiet_hours: bool,
    pub quiet_from: &'static str,
    pub quiet_to: &'static str,
    pub sounds: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            dm_push: true,
            dm_email: true,
            mentions_push: true,
            mentions_email: false,
            friends_push: true,
            friends_email: true,
            members_push: false,
            members_email: false,
            events_push: true,
            events_email: true,
            news_push: false,
            news_email: false,
            quiet_hours: true,
            quiet_from: "22:00",
            quiet_to: "08:00",
            sounds: true,
        }
    }
}

#[derive(Clone)]
pub struct PrivacySettings {
    pub direct_messages: &'static str,
    pub friend_requests: &'static str,
    pub online_status: &'static str,
    pub show_activity: bool,
    pub read_receipts: bool,
    pub personalised_suggestions: bool,
    pub blocked: Vec<BlockedPerson>,
    pub data_export_requested: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            direct_messages: "Friends only",
            friend_requests: "Everyone",
            online_status: "Friends only",
            show_activity: true,
            read_receipts: true,
            personalised_suggestions: false,
            blocked: vec![
                BlockedPerson {
                    name: "Alex Rowan".into(),
                    handle: "@alexrowan".into(),
                },
                BlockedPerson {
                    name: "Sam Ellery".into(),
                    handle: "@samellery".into(),
                },
            ],
            data_export_requested: false,
        }
    }
}

#[derive(Clone)]
pub struct AppearanceSettings {
    pub theme: ThemePreference,
    pub accent: AccentColor,
    pub density: MessageDensity,
    pub text_size_pct: f32,
    pub reduce_motion: bool,
    pub language: &'static str,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::Dark,
            accent: AccentColor::Violet,
            density: MessageDensity::Comfortable,
            text_size_pct: 50.,
            reduce_motion: false,
            language: "English (India)",
        }
    }
}

#[derive(Clone)]
pub struct VoiceSettings {
    pub input_device: &'static str,
    pub output_device: &'static str,
    pub input_volume_pct: f32,
    pub output_volume_pct: f32,
    pub noise_suppression: bool,
    pub echo_cancellation: bool,
    pub auto_gain: bool,
    pub push_to_talk: bool,
    pub mic_testing: bool,
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            input_device: "Default Microphone",
            output_device: "Default Headphones",
            input_volume_pct: 80.,
            output_volume_pct: 100.,
            noise_suppression: true,
            echo_cancellation: true,
            auto_gain: true,
            push_to_talk: false,
            mic_testing: false,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct LocalProfileCache {
    pub display_name: String,
    pub username: String,
    pub phone: String,
    pub about_me: String,
    pub banner_url: String,
    pub avatar_path: Option<String>,
    pub banner_path: Option<String>,
    pub banner_preset: usize,
}

pub struct AuthView {
    // Auth & recovery inputs
    pub copy: I18n,
    pub mode: AuthMode,
    pub email: Entity<InputState>,
    pub password: Entity<InputState>,
    pub confirm_password: Entity<InputState>,
    pub reset_code_input: Entity<InputState>,
    pub country: String,
    pub country_index: usize,

    // Profile inputs
    pub display_name: Entity<InputState>,
    pub username: Entity<InputState>,
    pub profile_email: Entity<InputState>,
    pub phone: Entity<InputState>,
    pub about_me: Entity<InputState>,
    pub banner_url: Entity<InputState>,
    pub verify_code_input: Entity<InputState>,
    pub status_message_input: Entity<InputState>,

    // Security inputs
    pub current_password: Entity<InputState>,
    pub new_password: Entity<InputState>,
    pub confirm_new_password: Entity<InputState>,

    // Global search & workspace composer
    pub search_query: Entity<InputState>,
    pub chat_input: Entity<InputState>,
    pub edit_message_input: Entity<InputState>,
    pub thread_reply_input: Entity<InputState>,

    // Community, Channel, Poll, Moderation & DM inputs
    pub new_comm_name: Entity<InputState>,
    pub new_comm_desc: Entity<InputState>,
    pub join_invite_input: Entity<InputState>,
    pub comm_edit_name: Entity<InputState>,
    pub comm_edit_desc: Entity<InputState>,
    pub comm_blocked_words: Entity<InputState>,
    pub new_channel_name: Entity<InputState>,
    pub new_channel_cat: Entity<InputState>,
    pub new_channel_topic: Entity<InputState>,
    pub new_role_name: Entity<InputState>,
    pub poll_question_input: Entity<InputState>,
    pub poll_opt1_input: Entity<InputState>,
    pub poll_opt2_input: Entity<InputState>,
    pub poll_opt3_input: Entity<InputState>,
    pub friend_email_input: Entity<InputState>,
    pub dm_input: Entity<InputState>,
    pub group_dm_title_input: Entity<InputState>,
    pub report_reason_input: Entity<InputState>,

    // Sliders
    pub text_size_slider: Entity<SliderState>,
    pub input_volume_slider: Entity<SliderState>,
    pub output_volume_slider: Entity<SliderState>,

    // Auth & Session state
    pub terms_accepted: bool,
    pub busy: bool,
    pub message: String,
    pub message_is_error: bool,
    pub user: Option<PublicUser>,
    pub session_token: Option<String>,
    pub auth_task: Option<Task<()>>,
    pub pending_profile_sync: bool,

    // Navigation & Shell state
    pub settings_open: bool,
    pub active_settings_tab: SettingsTab,
    pub active_space: SpaceRailItem,
    pub active_channel: String,
    pub active_community_id: String,
    pub active_channel_id: String,
    pub mic_muted: bool,
    pub deafened: bool,
    pub _mic_monitor: mic::MicMonitor,
    pub mic_levels: [f32; mic::WAVEFORM_BARS],
    pub mic_rms: f32,
    pub _mic_task: Option<Task<()>>,
    pub ws_connected: bool,
    pub _ws_task: Option<Task<()>>,
    pub open_dropdown: Option<&'static str>,
    pub banner_preset: usize,
    pub custom_avatar: Option<Arc<Image>>,
    pub custom_avatar_path: Option<String>,
    pub custom_banner: Option<Arc<Image>>,
    pub custom_banner_path: Option<String>,
    pub photo_removed: bool,
    pub confirm_delete_step: bool,
    pub confirm_deactivate_step: bool,

    // Page settings models (draft + saved)
    pub security: SecuritySettings,
    pub notifications: NotificationSettings,
    pub saved_notifications: NotificationSettings,
    pub privacy: PrivacySettings,
    pub saved_privacy: PrivacySettings,
    pub appearance: AppearanceSettings,
    pub saved_appearance: AppearanceSettings,
    pub voice: VoiceSettings,
    pub saved_voice: VoiceSettings,

    // Workspace rich state
    pub communities: Vec<models::Community>,
    pub channels: Vec<models::Channel>,
    pub rich_messages: Vec<models::RichMessage>,
    pub audit_logs: Vec<models::AuditEntry>,
    pub reports: Vec<models::ModReport>,
    pub friends: Vec<models::Friend>,
    pub friends_filter: models::FriendsFilter,
    pub dm_threads: Vec<models::DmThread>,
    pub active_dm_thread_id: Option<String>,
    pub notifications_inbox: Vec<models::NotificationItem>,
    pub muted_communities: HashSet<String>,
    pub muted_channels: HashSet<String>,
    pub collapsed_categories: HashSet<String>,
    pub nsfw_acknowledged: HashSet<String>,
    pub right_panel_mode: models::RightPanelMode,
    pub typing_users: HashMap<String, (String, u64)>,
    pub server_dropdown_open: bool,
    pub comm_template: models::ServerTemplate,
    pub last_typing_sent_at: u64,
    pub pending_attachments: Vec<models::AttachmentItem>,
    pub attachment_preview_cache: HashMap<String, Arc<Image>>,
    pub active_modal: models::WorkspaceModal,
    pub replying_to_message_id: Option<String>,
    pub editing_message_id: Option<String>,
    pub emoji_picker_for_msg: Option<String>,
    pub new_channel_kind: models::ChannelKind,
    pub new_channel_slow_mode: u32,
    pub new_channel_private: bool,
    pub new_channel_nsfw: bool,
    pub active_voice_channel_id: Option<String>,
    pub voice_camera_on: bool,
    pub voice_screenshare_on: bool,
    pub voice_participants: Vec<models::VoiceParticipant>,
    pub last_sent_at: HashMap<String, u64>,
}

impl AuthView {
    pub fn palette(&self, window: &Window) -> Palette {
        let system_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        Palette::resolve(
            self.appearance.theme,
            self.appearance.accent,
            self.appearance.density,
            self.appearance.text_size_pct,
            self.appearance.reduce_motion,
            system_dark,
        )
    }

    pub fn active_avatar(&self) -> Arc<Image> {
        self.custom_avatar.clone().unwrap_or_else(figma_profile_hex)
    }

    pub fn current_display_name(&self, cx: &App) -> String {
        let typed = self.display_name.read(cx).value().trim().to_owned();
        if !typed.is_empty() {
            return typed;
        }
        self.user
            .as_ref()
            .and_then(|u| (!u.display_name.trim().is_empty()).then(|| u.display_name.clone()))
            .unwrap_or_else(|| "Vicinity member".into())
    }

    pub fn current_username(&self, cx: &App) -> String {
        let typed = self.username.read(cx).value().trim().to_owned();
        if !typed.is_empty() {
            return typed;
        }
        self.user
            .as_ref()
            .and_then(|u| (!u.username.trim().is_empty()).then(|| u.username.clone()))
            .unwrap_or_else(|| "member".into())
    }
}
