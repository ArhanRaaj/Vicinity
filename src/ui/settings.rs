use crate::ui::components::{
    card, card_title, danger_btn, danger_card, divider, dropdown_select, hex_avatar,
    labeled_input, primary_btn, secondary_btn, svg_icon, toggle_row, toggle_switch,
};
use crate::ui::shell::RightSummary;
use crate::ui::theme::{AccentColor, MessageDensity, Palette, ThemePreference};
use crate::ui::{AuthView, SettingsTab};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

const BANNER_PRESETS: &[(u32, u32, u32)] = &[
    (0xe040fb, 0x6366f1, 0x22d3ee),
    (0x9b4dff, 0xec4899, 0xf59e0b),
    (0x0ea5e9, 0x6366f1, 0xa855f7),
    (0x10b981, 0x06b6d4, 0x6366f1),
];

const QUIET_FROM_OPTIONS: &[&str] = &["20:00", "21:00", "22:00", "23:00", "00:00"];
const QUIET_TO_OPTIONS: &[&str] = &["06:00", "07:00", "08:00", "09:00", "10:00"];
const DM_OPTIONS: &[&str] = &["Everyone", "Friends only", "No one"];
const FRIEND_REQ_OPTIONS: &[&str] = &["Everyone", "Friends of friends", "No one"];
const PRESENCE_OPTIONS: &[&str] = &["Everyone", "Friends only", "Nobody"];
const LANGUAGE_OPTIONS: &[&str] = &[
    "English (India)",
    "English (US)",
    "English (UK)",
    "Hindi",
    "Japanese",
    "German",
];
const INPUT_DEVICE_OPTIONS: &[&str] = &[
    "Default Microphone",
    "Headset Mic (Bluetooth)",
    "Studio USB Microphone",
];
const OUTPUT_DEVICE_OPTIONS: &[&str] = &[
    "Default Headphones",
    "System Speakers",
    "External Monitor Audio",
];

struct SearchEntry {
    title: &'static str,
    section: &'static str,
    tab: SettingsTab,
    keywords: &'static str,
}

const SEARCH_ENTRIES: &[SearchEntry] = &[
    SearchEntry { title: "Display name & Username", section: "My Profile", tab: SettingsTab::MyProfile, keywords: "name username profile photo avatar banner bio about" },
    SearchEntry { title: "Email & Phone", section: "My Profile", tab: SettingsTab::MyProfile, keywords: "email phone contact" },
    SearchEntry { title: "Delete or Deactivate account", section: "My Profile", tab: SettingsTab::MyProfile, keywords: "delete deactivate account remove" },
    SearchEntry { title: "Change password", section: "Security", tab: SettingsTab::Security, keywords: "password change update reset" },
    SearchEntry { title: "Two-factor authentication & Backup codes", section: "Security", tab: SettingsTab::Security, keywords: "2fa two factor authenticator sms backup codes" },
    SearchEntry { title: "Where you're signed in", section: "Security", tab: SettingsTab::Security, keywords: "sessions devices log out android windows mac" },
    SearchEntry { title: "Push & Email notifications", section: "Notifications", tab: SettingsTab::Notifications, keywords: "push email direct messages mentions replies friends events" },
    SearchEntry { title: "Quiet hours & Sounds", section: "Notifications", tab: SettingsTab::Notifications, keywords: "quiet hours schedule mute sounds" },
    SearchEntry { title: "Who can contact and see you", section: "Privacy", tab: SettingsTab::Privacy, keywords: "direct messages friend requests online status privacy" },
    SearchEntry { title: "Activity, Read receipts & Blocked people", section: "Privacy", tab: SettingsTab::Privacy, keywords: "activity read receipts blocked unblock data copy download" },
    SearchEntry { title: "Theme & Accent colour", section: "Appearance", tab: SettingsTab::Appearance, keywords: "theme dark light system accent colour color violet cyan" },
    SearchEntry { title: "Message density, Text size & Language", section: "Appearance", tab: SettingsTab::Appearance, keywords: "density compact comfortable text size font reduce motion language" },
    SearchEntry { title: "Microphone, Speakers & Noise suppression", section: "Voice & Audio", tab: SettingsTab::VoiceAndAudio, keywords: "voice audio mic microphone speaker volume noise suppression push to talk" },
];

impl AuthView {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Sync slider values into appearance / voice state continuously while dragging
        self.appearance.text_size_pct = self.text_size_slider.read(cx).value().end();
        self.voice.input_volume_pct = self.input_volume_slider.read(cx).value().end();
        self.voice.output_volume_pct = self.output_volume_slider.read(cx).value().end();

        let p = self.palette(window);

        let sidebar_items = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(SettingsTab::ALL.into_iter().map(|tab| {
                let active = self.active_settings_tab == tab;
                let icon = match tab {
                    SettingsTab::MyProfile => IconName::User,
                    SettingsTab::Security => IconName::Lock,
                    SettingsTab::Notifications => IconName::Bell,
                    SettingsTab::Privacy => IconName::Shield,
                    SettingsTab::Appearance => IconName::Sun,
                    SettingsTab::VoiceAndAudio => IconName::Mic,
                };
                div()
                    .id(("settings-nav", tab as usize))
                    .w_full()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .when(active, |el| {
                        el.bg(rgb(p.sidebar_active))
                            .border_1()
                            .border_color(rgb(p.sidebar_active_border))
                    })
                    .when(!active, |el| {
                        el.hover(move |s| s.bg(rgb(p.sidebar_hover)))
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.active_settings_tab = tab;
                        view.open_dropdown = None;
                        view.confirm_delete_step = false;
                        view.confirm_deactivate_step = false;
                        cx.notify();
                    }))
                    .child(svg_icon(
                        icon,
                        15.,
                        if active { p.sidebar_text } else { p.sidebar_text_muted },
                    ))
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                            .text_color(rgb(if active {
                                p.sidebar_text
                            } else {
                                p.sidebar_text_muted
                            }))
                            .child(tab.label()),
                    )
            }))
            .into_any_element();

        let query = self.search_query.read(cx).value().trim().to_lowercase();

        let page_content = match self.active_settings_tab {
            SettingsTab::MyProfile => self.render_profile_page(p, cx).into_any_element(),
            SettingsTab::Security => self.render_security_page(p, cx).into_any_element(),
            SettingsTab::Notifications => self.render_notifications_page(p, cx).into_any_element(),
            SettingsTab::Privacy => self.render_privacy_page(p, cx).into_any_element(),
            SettingsTab::Appearance => self.render_appearance_page(p, cx).into_any_element(),
            SettingsTab::VoiceAndAudio => self.render_voice_page(p, cx).into_any_element(),
        };

        let center = div()
            .id("settings-scroll-pane")
            .size_full()
            .overflow_y_scrollbar()
            .p(px(28.))
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .when(!query.is_empty(), |el| {
                el.child(self.render_search_results(&query, p, cx))
            })
            .when(!self.message.is_empty(), |el| {
                el.child(
                    div()
                        .w_full()
                        .px(px(14.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(rgb(if self.message_is_error {
                            if p.is_dark { 0x422134 } else { 0xfdecef }
                        } else if p.is_dark {
                            0x1e3836
                        } else {
                            0xe9faf3
                        }))
                        .border_1()
                        .border_color(rgb(if self.message_is_error {
                            p.status_red
                        } else {
                            p.status_green
                        }))
                        .child(
                            div()
                                .text_size(p.fs(12.))
                                .text_color(rgb(if self.message_is_error {
                                    p.status_red
                                } else {
                                    p.status_green
                                }))
                                .child(self.message.clone()),
                        )
                        .child(
                            div()
                                .id("dismiss-msg")
                                .text_size(p.fs(11.5))
                                .text_color(rgb(p.text_secondary))
                                .cursor_pointer()
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.message.clear();
                                    cx.notify();
                                }))
                                .child("Dismiss"),
                        ),
                )
            })
            .child(page_content)
            .into_any_element();

        let summary = self.settings_right_summary(p, cx);

        self.render_app_shell("Settings", sidebar_items, center, summary, p, cx)
    }

    fn render_search_results(&self, query: &str, p: Palette, cx: &mut Context<Self>) -> Div {
        let matches: Vec<&SearchEntry> = SEARCH_ENTRIES
            .iter()
            .filter(|entry| {
                entry.title.to_lowercase().contains(query)
                    || entry.section.to_lowercase().contains(query)
                    || entry.keywords.contains(query)
            })
            .take(5)
            .collect();

        card(p)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(card_title("Search results", p))
                    .child(
                        div()
                            .text_size(p.fs(11.5))
                            .text_color(rgb(p.text_muted))
                            .child(format!("{} match(es)", matches.len())),
                    ),
            )
            .when(matches.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(p.fs(12.))
                        .text_color(rgb(p.text_muted))
                        .child("No settings matched your search."),
                )
            })
            .children(matches.into_iter().enumerate().map(|(i, entry)| {
                let tab = entry.tab;
                div()
                    .id(("search-hit", i))
                    .w_full()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(7.))
                    .bg(rgb(p.input_bg))
                    .border_1()
                    .border_color(rgb(p.input_border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(p.accent_primary)))
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.active_settings_tab = tab;
                        view.open_dropdown = None;
                        view.search_query.update(cx, |state, cx| {
                            state.set_value("", window, cx);
                        });
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.text_primary))
                            .child(entry.title),
                    )
                    .child(
                        div()
                            .text_size(p.fs(11.))
                            .text_color(rgb(p.accent_secondary))
                            .child(entry.section),
                    )
            }))
    }

    fn settings_right_summary(&self, p: Palette, cx: &App) -> RightSummary {
        match self.active_settings_tab {
            SettingsTab::MyProfile => {
                let email_verified = self.user.as_ref().is_some_and(|u| u.email_verified);
                let has_phone = !self.phone.read(cx).value().trim().is_empty()
                    || self
                        .user
                        .as_ref()
                        .is_some_and(|u| !u.phone.trim().is_empty());
                let two_fa = self.security.authenticator_app;
                let sessions = self.security.sessions.len();
                RightSummary {
                    title: "Account Status",
                    rows: vec![
                        (
                            "Email",
                            if email_verified { "Verified" } else { "Unverified" }.into(),
                            if email_verified { p.status_green } else { p.status_amber },
                        ),
                        (
                            "Two-factor",
                            if two_fa { "On" } else { "Off" }.into(),
                            if two_fa { p.status_green } else { p.status_amber },
                        ),
                        (
                            "Phone",
                            if has_phone { "Added" } else { "Not added" }.into(),
                            if has_phone { p.status_green } else { p.status_amber },
                        ),
                        (
                            "Active sessions",
                            format!(
                                "{sessions} {}",
                                if sessions == 1 { "device" } else { "devices" }
                            ),
                            p.text_primary,
                        ),
                    ],
                }
            }
            SettingsTab::Security => {
                let two_fa = self.security.authenticator_app;
                let saved = self.security.backup_codes_saved;
                let sessions = self.security.sessions.len();
                RightSummary {
                    title: "Security Checkup",
                    rows: vec![
                        ("Password", "Set".into(), p.status_green),
                        (
                            "Authenticator",
                            if two_fa { "On" } else { "Off" }.into(),
                            if two_fa { p.status_green } else { p.status_amber },
                        ),
                        (
                            "Backup codes",
                            if saved { "Saved" } else { "Not saved" }.into(),
                            if saved { p.status_green } else { p.status_amber },
                        ),
                        (
                            "Active sessions",
                            format!(
                                "{sessions} {}",
                                if sessions == 1 { "device" } else { "devices" }
                            ),
                            p.text_primary,
                        ),
                    ],
                }
            }
            SettingsTab::Notifications => {
                let n = &self.notifications;
                let push_on = n.dm_push || n.mentions_push || n.friends_push || n.events_push;
                let email_on = n.dm_email || n.mentions_email || n.friends_email || n.events_email;
                RightSummary {
                    title: "Delivery",
                    rows: vec![
                        (
                            "Push",
                            if push_on { "On" } else { "Off" }.into(),
                            if push_on { p.status_green } else { p.text_muted },
                        ),
                        (
                            "Email",
                            if email_on { "On" } else { "Off" }.into(),
                            if email_on { p.status_green } else { p.text_muted },
                        ),
                        (
                            "Quiet hours",
                            if n.quiet_hours {
                                format!("{}-{}", n.quiet_from, n.quiet_to)
                            } else {
                                "Off".into()
                            },
                            p.text_primary,
                        ),
                        (
                            "Sounds",
                            if n.sounds { "On" } else { "Off" }.into(),
                            if n.sounds { p.status_green } else { p.text_muted },
                        ),
                    ],
                }
            }
            SettingsTab::Privacy => {
                let pr = &self.privacy;
                let dm_short = match pr.direct_messages {
                    "Friends only" => "Friends",
                    other => other,
                };
                let status_short = match pr.online_status {
                    "Friends only" => "Friends",
                    other => other,
                };
                let blocked_n = pr.blocked.len();
                RightSummary {
                    title: "Privacy Summary",
                    rows: vec![
                        ("Messages", dm_short.into(), p.text_primary),
                        ("Online status", status_short.into(), p.text_primary),
                        (
                            "Activity",
                            if pr.show_activity { "Visible" } else { "Hidden" }.into(),
                            p.text_primary,
                        ),
                        (
                            "Blocked",
                            format!(
                                "{blocked_n} {}",
                                if blocked_n == 1 { "person" } else { "people" }
                            ),
                            p.text_primary,
                        ),
                    ],
                }
            }
            SettingsTab::Appearance => {
                let ap = &self.appearance;
                let lang_short = ap.language.split(' ').next().unwrap_or(ap.language);
                RightSummary {
                    title: "Current Look",
                    rows: vec![
                        ("Theme", ap.theme.label().into(), p.text_primary),
                        ("Accent", ap.accent.label().into(), p.text_primary),
                        ("Density", ap.density.label().into(), p.text_primary),
                        ("Language", lang_short.into(), p.text_primary),
                    ],
                }
            }
            SettingsTab::VoiceAndAudio => {
                let v = &self.voice;
                RightSummary {
                    title: "Audio Status",
                    rows: vec![
                        (
                            "Microphone",
                            if self.mic_muted { "Muted" } else { "Active" }.into(),
                            if self.mic_muted { p.status_red } else { p.status_green },
                        ),
                        (
                            "Output",
                            if self.deafened { "Deafened" } else { "Ready" }.into(),
                            if self.deafened { p.status_amber } else { p.status_green },
                        ),
                        (
                            "Noise filter",
                            if v.noise_suppression { "On" } else { "Off" }.into(),
                            if v.noise_suppression { p.status_green } else { p.text_muted },
                        ),
                        (
                            "Mode",
                            if v.push_to_talk { "Push to Talk" } else { "Voice Activity" }.into(),
                            p.text_primary,
                        ),
                    ],
                }
            }
        }
    }

    fn page_header(&self, title: &str, subtitle: &str, p: Palette) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .mb(px(4.))
            .child(
                div()
                    .text_size(p.fs(21.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.text_primary))
                    .child(title.to_owned()),
            )
            .child(
                div()
                    .text_size(p.fs(12.5))
                    .text_color(rgb(p.text_muted))
                    .child(subtitle.to_owned()),
            )
    }

    // -------------------------------------------------------------------------
    // PAGE 1: MY PROFILE (Account Settings) - Matches Image 5
    // -------------------------------------------------------------------------
    fn render_profile_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let display_name = self.current_display_name(cx);
        let username = self.current_username(cx);
        let avatar_img = self.active_avatar();
        let custom_banner = self.custom_banner.clone();

        let (b1, _b2, b3) = BANNER_PRESETS[self.banner_preset % BANNER_PRESETS.len()];

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Account Settings",
                "Manage your profile, sign-in details and account.",
                p,
            ))
            .child(
                card(p)
                    .child(
                        div()
                            .id("profile-banner")
                            .w_full()
                            .h(px(82.))
                            .rounded(px(8.))
                            .relative()
                            .overflow_hidden()
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(rgb(b1), 0.),
                                linear_color_stop(rgb(b3), 1.),
                            ))
                            .when_some(custom_banner.clone(), |el, banner_img| {
                                el.child(
                                    img(banner_img)
                                        .w_full()
                                        .h_full()
                                        .object_fit(ObjectFit::Cover),
                                )
                            })
                            .child(
                                div()
                                    .absolute()
                                    .right(px(8.))
                                    .bottom(px(8.))
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .id("upload-banner-btn")
                                            .px(px(10.))
                                            .py(px(4.))
                                            .rounded(px(6.))
                                            .bg(rgb(0x1b1932))
                                            .border_1()
                                            .border_color(rgb(0x4b4776))
                                            .text_size(p.fs(11.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(0xffffff))
                                            .cursor_pointer()
                                            .hover(|s| s.bg(rgb(0x2d2952)))
                                            .on_click(cx.listener(|view, _, _, cx| {
                                                view.pick_banner_image(cx);
                                            }))
                                            .child("Upload banner"),
                                    )
                                    .when(custom_banner.is_some(), |el| {
                                        el.child(
                                            div()
                                                .id("remove-banner-btn")
                                                .px(px(9.))
                                                .py(px(4.))
                                                .rounded(px(6.))
                                                .bg(rgb(0x1b1932))
                                                .border_1()
                                                .border_color(rgb(0x6b354b))
                                                .text_size(p.fs(11.))
                                                .text_color(rgb(p.status_red))
                                                .cursor_pointer()
                                                .on_click(cx.listener(|view, _, _, cx| {
                                                    view.custom_banner = None;
                                                    view.custom_banner_path = None;
                                                    view.save_local_profile(cx);
                                                    view.message = "Banner reset to gradient.".into();
                                                    view.message_is_error = false;
                                                    cx.notify();
                                                }))
                                                .child("Reset"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .child(if self.photo_removed {
                                        div()
                                            .w(px(54.))
                                            .h(px(54.))
                                            .rounded_full()
                                            .bg(rgb(p.input_bg))
                                            .border_2()
                                            .border_color(rgb(p.accent_primary))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(svg_icon(IconName::User, 22., p.text_secondary))
                                    } else {
                                        hex_avatar(42., avatar_img, p)
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(p.fs(14.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(display_name),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.))
                                                    .text_color(rgb(p.text_muted))
                                                    .child(format!("@{username}")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(primary_btn(
                                        "change-photo-btn",
                                        "Change photo",
                                        false,
                                        p,
                                        cx.listener(|view, _, _, cx| {
                                            view.pick_avatar_image(cx);
                                        }),
                                    ))
                                    .child(secondary_btn(
                                        "remove-photo-btn",
                                        "Remove",
                                        p,
                                        cx.listener(|view, _, _, cx| {
                                            view.custom_avatar = None;
                                            view.custom_avatar_path = None;
                                            view.photo_removed = true;
                                            view.save_local_profile(cx);
                                            view.message = "Custom photo removed.".into();
                                            view.message_is_error = false;
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .gap(px(14.))
                            .child(labeled_input("Display name", &self.display_name, false, false, p))
                            .child(labeled_input("Username", &self.username, false, false, p)),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .gap(px(14.))
                            .child(labeled_input("Email", &self.profile_email, false, false, p))
                            .child(labeled_input("Phone", &self.phone, false, false, p)),
                    )
                    .child(labeled_input("About me", &self.about_me, false, true, p))
                    .when(!self.user.as_ref().is_some_and(|u| u.email_verified), |el| {
                        el.child(divider(p)).child(
                            div()
                                .w_full()
                                .flex()
                                .items_end()
                                .gap(px(12.))
                                .child(
                                    div().flex_1().child(labeled_input(
                                        "Email Verification Code (enter 6-digit code e.g. 482910)",
                                        &self.verify_code_input,
                                        false,
                                        false,
                                        p,
                                    )),
                                )
                                .child(primary_btn(
                                    "verify-email-btn",
                                    "Verify Email",
                                    false,
                                    p,
                                    cx.listener(|view, _, window, cx| {
                                        view.verify_email_code(window, cx);
                                    }),
                                )),
                        )
                    }),
            )
            .child(
                card(p)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(p.fs(13.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text_primary))
                                            .child("Password"),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("Use at least 12 characters you don't use elsewhere"),
                                    ),
                            )
                            .child(secondary_btn(
                                "goto-change-password",
                                "Change password",
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.active_settings_tab = SettingsTab::Security;
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(divider(p))
                    .child(toggle_row(
                        "profile-2fa-toggle",
                        "Two-factor authentication",
                        "Ask for a code when signing in on a new device",
                        self.security.authenticator_app,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.security.authenticator_app = !view.security.authenticator_app;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                danger_card(p).child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(p.fs(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.status_red))
                                        .child("Delete account"),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_muted))
                                        .child("Permanently removes your profile and data"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(secondary_btn(
                                    "deactivate-btn",
                                    if self.confirm_deactivate_step {
                                        "Confirm deactivate?"
                                    } else {
                                        "Deactivate"
                                    },
                                    p,
                                    cx.listener(|view, _, _, cx| {
                                        if !view.confirm_deactivate_step {
                                            view.confirm_deactivate_step = true;
                                            view.message = "Click 'Confirm deactivate?' again to pause your account.".into();
                                            view.message_is_error = false;
                                            cx.notify();
                                        } else {
                                            view.confirm_deactivate_step = false;
                                            view.execute_deactivate_account(cx);
                                        }
                                    }),
                                ))
                                .child(danger_btn(
                                    "delete-acct-btn",
                                    if self.confirm_delete_step {
                                        "Confirm delete?"
                                    } else {
                                        "Delete account"
                                    },
                                    p,
                                    cx.listener(|view, _, _, cx| {
                                        if !view.confirm_delete_step {
                                            view.confirm_delete_step = true;
                                            view.message = "Permanent deletion requires confirmation. Click 'Confirm delete?' to delete now or Cancel.".into();
                                            view.message_is_error = true;
                                            cx.notify();
                                        } else {
                                            view.confirm_delete_step = false;
                                            view.execute_delete_account(cx);
                                        }
                                    }),
                                )),
                        ),
                ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .child(secondary_btn(
                        "profile-sign-out",
                        "Sign out",
                        p,
                        cx.listener(|view, _, _, cx| view.sign_out_clean(cx)),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(secondary_btn(
                                "profile-cancel",
                                "Cancel",
                                p,
                                cx.listener(|view, _, window, cx| {
                                    view.sync_profile_inputs(window, cx);
                                    view.confirm_delete_step = false;
                                    view.confirm_deactivate_step = false;
                                    view.message = "Profile edits reverted.".into();
                                    view.message_is_error = false;
                                    cx.notify();
                                }),
                            ))
                            .child(primary_btn(
                                "profile-save",
                                if self.busy { "Saving…" } else { "Save changes" },
                                self.busy,
                                p,
                                cx.listener(|view, _, _, cx| view.save_profile(cx)),
                            )),
                    ),
            )
    }

    // -------------------------------------------------------------------------
    // PAGE 2: SECURITY - Matches Image 1
    // -------------------------------------------------------------------------
    fn render_security_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Security",
                "Protect your account and check where you are signed in.",
                p,
            ))
            .child(
                card(p)
                    .child(card_title("Change password", p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .gap(px(12.))
                            .child(labeled_input(
                                "Current password",
                                &self.current_password,
                                true,
                                false,
                                p,
                            ))
                            .child(labeled_input(
                                "New password",
                                &self.new_password,
                                true,
                                false,
                                p,
                            ))
                            .child(labeled_input(
                                "Confirm password",
                                &self.confirm_new_password,
                                true,
                                false,
                                p,
                            )),
                    )
                    .child(
                        div().flex().child(primary_btn(
                            "update-password-btn",
                            if self.busy { "Updating…" } else { "Update password" },
                            self.busy,
                            p,
                            cx.listener(|view, _, window, cx| view.submit_password_change(window, cx)),
                        )),
                    ),
            )
            .child(
                card(p)
                    .child(card_title("Two-factor authentication", p))
                    .child(toggle_row(
                        "sec-auth-app",
                        "Authenticator app",
                        "Use a 6-digit code from an app on your phone",
                        self.security.authenticator_app,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.security.authenticator_app = !view.security.authenticator_app;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(toggle_row(
                        "sec-sms-codes",
                        "Text message codes",
                        "Add a phone number to turn this on",
                        self.security.sms_codes,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.security.sms_codes = !view.security.sms_codes;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(p.fs(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.text_primary))
                                            .child("Backup codes"),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("Use these if you lose your phone"),
                                    ),
                            )
                            .child(secondary_btn(
                                "view-backup-codes",
                                if self.security.show_backup_codes {
                                    "Hide codes"
                                } else {
                                    "View codes"
                                },
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.security.show_backup_codes = !view.security.show_backup_codes;
                                    view.security.backup_codes_saved = true;
                                    cx.notify();
                                }),
                            )),
                    )
                    .when(self.security.show_backup_codes, |el| {
                        el.child(
                            div()
                                .w_full()
                                .p(px(12.))
                                .rounded(px(8.))
                                .bg(rgb(p.input_bg))
                                .border_1()
                                .border_color(rgb(p.input_border))
                                .flex()
                                .flex_col()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_secondary))
                                        .child("Single-use recovery codes (store offline):"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .children(
                                            [
                                                "VICN-4821",
                                                "VICN-9304",
                                                "VICN-1176",
                                                "VICN-6502",
                                                "VICN-7749",
                                                "VICN-3288",
                                            ]
                                            .into_iter()
                                            .map(|code| {
                                                div()
                                                    .px(px(10.))
                                                    .py(px(5.))
                                                    .rounded(px(5.))
                                                    .bg(rgb(p.card_bg))
                                                    .border_1()
                                                    .border_color(rgb(p.card_border))
                                                    .text_size(p.fs(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(code)
                                            }),
                                        ),
                                ),
                        )
                    }),
            )
            .child(
                card(p)
                    .child(card_title("Where you're signed in", p))
                    .children(self.security.sessions.iter().enumerate().map(|(idx, session)| {
                        let sid = session.id;
                        let is_current = session.current;
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .when(idx > 0, |el| el.child(divider(p)))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(p.fs(13.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(session.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(11.5))
                                                    .text_color(rgb(p.text_muted))
                                                    .child(session.subtitle.clone()),
                                            ),
                                    )
                                    .child(if is_current {
                                        div()
                                            .text_size(p.fs(12.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.status_green))
                                            .child("Current")
                                            .into_any_element()
                                    } else {
                                        secondary_btn(
                                            ("logout-session", idx),
                                            "Log out",
                                            p,
                                            cx.listener(move |view, _, _, cx| {
                                                view.revoke_single_session(sid.to_owned(), cx);
                                            }),
                                        )
                                        .into_any_element()
                                    }),
                            )
                    }))
                    .child(
                        div().pt(px(4.)).flex().child(secondary_btn(
                            "logout-all-other",
                            "Log out of all other sessions",
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.revoke_other_sessions(cx);
                            }),
                        )),
                    ),
            )
    }

    // -------------------------------------------------------------------------
    // PAGE 3: NOTIFICATIONS - Matches Image 2
    // -------------------------------------------------------------------------
    fn render_notifications_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let n = self.notifications.clone();
        let open_from = self.open_dropdown == Some("quiet-from");
        let open_to = self.open_dropdown == Some("quiet-to");

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Notifications",
                "Choose what reaches you, where and when.",
                p,
            ))
            .child(
                card(p)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(card_title("Notify me about", p))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(28.))
                                    .pr(px(8.))
                                    .child(
                                        div()
                                            .w(px(40.))
                                            .text_center()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("Push"),
                                    )
                                    .child(
                                        div()
                                            .w(px(40.))
                                            .text_center()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("Email"),
                                    ),
                            ),
                    )
                    .child(self.notif_matrix_row(
                        0,
                        "Direct messages",
                        n.dm_push,
                        n.dm_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.dm_push = !v.notifications.dm_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.dm_email = !v.notifications.dm_email;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(self.notif_matrix_row(
                        1,
                        "Mentions and replies",
                        n.mentions_push,
                        n.mentions_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.mentions_push = !v.notifications.mentions_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.mentions_email = !v.notifications.mentions_email;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(self.notif_matrix_row(
                        2,
                        "Friend requests",
                        n.friends_push,
                        n.friends_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.friends_push = !v.notifications.friends_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.friends_email = !v.notifications.friends_email;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(self.notif_matrix_row(
                        3,
                        "New community members",
                        n.members_push,
                        n.members_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.members_push = !v.notifications.members_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.members_email = !v.notifications.members_email;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(self.notif_matrix_row(
                        4,
                        "Community events",
                        n.events_push,
                        n.events_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.events_push = !v.notifications.events_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.events_email = !v.notifications.events_email;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(self.notif_matrix_row(
                        5,
                        "Product news",
                        n.news_push,
                        n.news_email,
                        p,
                        cx.listener(|v, _, _, cx| {
                            v.notifications.news_push = !v.notifications.news_push;
                            cx.notify();
                        }),
                        cx.listener(|v, _, _, cx| {
                            v.notifications.news_email = !v.notifications.news_email;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                card(p)
                    .child(toggle_row(
                        "quiet-hours-toggle",
                        "Quiet hours",
                        "Pause push notifications during these hours",
                        n.quiet_hours,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.notifications.quiet_hours = !view.notifications.quiet_hours;
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_start()
                            .gap(px(14.))
                            .child(dropdown_select(
                                "quiet-from",
                                "From",
                                n.quiet_from,
                                QUIET_FROM_OPTIONS,
                                open_from,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("quiet-from") {
                                        None
                                    } else {
                                        Some("quiet-from")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.notifications.quiet_from = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ))
                            .child(dropdown_select(
                                "quiet-to",
                                "To",
                                n.quiet_to,
                                QUIET_TO_OPTIONS,
                                open_to,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("quiet-to") {
                                        None
                                    } else {
                                        Some("quiet-to")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.notifications.quiet_to = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            )),
                    ),
            )
            .child(card(p).child(toggle_row(
                "notif-sounds",
                "Notification sounds",
                "Play a sound for new messages",
                n.sounds,
                p,
                cx.listener(|view, _, _, cx| {
                    view.notifications.sounds = !view.notifications.sounds;
                    cx.notify();
                }),
            )))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .child(secondary_btn(
                        "notif-cancel",
                        "Cancel",
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.notifications = view.saved_notifications.clone();
                            view.open_dropdown = None;
                            view.message = "Notification changes discarded.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "notif-save",
                        "Save changes",
                        false,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.saved_notifications = view.notifications.clone();
                            view.open_dropdown = None;
                            view.message = "Notification preferences saved.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    )),
            )
    }

    fn notif_matrix_row(
        &self,
        row_idx: usize,
        label: &str,
        push_on: bool,
        email_on: bool,
        p: Palette,
        on_push: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_email: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(p.fs(12.5))
                    .text_color(rgb(p.text_primary))
                    .child(label.to_owned()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(28.))
                    .pr(px(8.))
                    .child(toggle_switch(("notif-push", row_idx), push_on, p, on_push))
                    .child(toggle_switch(("notif-email", row_idx), email_on, p, on_email)),
            )
    }

    // -------------------------------------------------------------------------
    // PAGE 4: PRIVACY - Matches Image 3
    // -------------------------------------------------------------------------
    fn render_privacy_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let pr = self.privacy.clone();
        let open_dm = self.open_dropdown == Some("priv-dm");
        let open_fr = self.open_dropdown == Some("priv-fr");
        let open_st = self.open_dropdown == Some("priv-st");

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Privacy",
                "Control who can reach you and what others see.",
                p,
            ))
            .child(
                card(p)
                    .child(card_title("Who can contact and see you", p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_start()
                            .gap(px(12.))
                            .child(dropdown_select(
                                "priv-dm",
                                "Direct messages",
                                pr.direct_messages,
                                DM_OPTIONS,
                                open_dm,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("priv-dm") {
                                        None
                                    } else {
                                        Some("priv-dm")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.privacy.direct_messages = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ))
                            .child(dropdown_select(
                                "priv-fr",
                                "Friend requests",
                                pr.friend_requests,
                                FRIEND_REQ_OPTIONS,
                                open_fr,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("priv-fr") {
                                        None
                                    } else {
                                        Some("priv-fr")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.privacy.friend_requests = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ))
                            .child(dropdown_select(
                                "priv-st",
                                "Online status",
                                pr.online_status,
                                PRESENCE_OPTIONS,
                                open_st,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("priv-st") {
                                        None
                                    } else {
                                        Some("priv-st")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.privacy.online_status = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            )),
                    ),
            )
            .child(
                card(p)
                    .child(card_title("Activity and data", p))
                    .child(toggle_row(
                        "priv-activity",
                        "Show current activity",
                        "Let friends see which community you're in",
                        pr.show_activity,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.privacy.show_activity = !view.privacy.show_activity;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(toggle_row(
                        "priv-receipts",
                        "Read receipts",
                        "Show when you've read a direct message",
                        pr.read_receipts,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.privacy.read_receipts = !view.privacy.read_receipts;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(toggle_row(
                        "priv-suggestions",
                        "Personalised suggestions",
                        "Use your activity to recommend communities",
                        pr.personalised_suggestions,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.privacy.personalised_suggestions =
                                !view.privacy.personalised_suggestions;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                card(p)
                    .child(card_title("Blocked people", p))
                    .when(pr.blocked.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(p.fs(12.))
                                .text_color(rgb(p.text_muted))
                                .child("You haven't blocked anyone."),
                        )
                    })
                    .children(pr.blocked.iter().enumerate().map(|(idx, person)| {
                        let handle = person.handle.clone();
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .when(idx > 0, |el| el.child(divider(p)))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(p.fs(13.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(person.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(11.5))
                                                    .text_color(rgb(p.text_muted))
                                                    .child(person.handle.clone()),
                                            ),
                                    )
                                    .child(secondary_btn(
                                        ("unblock-person", idx),
                                        "Unblock",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            view.privacy.blocked.retain(|b| b.handle != handle);
                                            cx.notify();
                                        }),
                                    )),
                            )
                    })),
            )
            .child(
                card(p).child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(card_title("Download your data", p))
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_muted))
                                        .child("Get a copy of your profile and messages"),
                                ),
                        )
                        .child(secondary_btn(
                            "request-data-copy",
                            if pr.data_export_requested {
                                "Copy requested"
                            } else {
                                "Request copy"
                            },
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.privacy.data_export_requested = true;
                                view.message = "Data archive requested. We'll email you a download link when ready.".into();
                                view.message_is_error = false;
                                cx.notify();
                            }),
                        )),
                ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .child(secondary_btn(
                        "priv-cancel",
                        "Cancel",
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.privacy = view.saved_privacy.clone();
                            view.open_dropdown = None;
                            view.message = "Privacy changes discarded.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "priv-save",
                        "Save changes",
                        false,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.saved_privacy = view.privacy.clone();
                            view.open_dropdown = None;
                            view.message = "Privacy preferences saved.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    )),
            )
    }

    // -------------------------------------------------------------------------
    // PAGE 5: APPEARANCE - Matches Image 4
    // -------------------------------------------------------------------------
    fn render_appearance_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let ap = self.appearance.clone();
        let open_lang = self.open_dropdown == Some("app-lang");

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Appearance",
                "Make Vicinity look the way you like.",
                p,
            ))
            .child(
                card(p)
                    .child(card_title("Theme", p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .gap(px(14.))
                            .child(self.theme_preview_card(
                                "theme-dark",
                                ThemePreference::Dark,
                                ap.theme == ThemePreference::Dark,
                                p,
                                cx,
                            ))
                            .child(self.theme_preview_card(
                                "theme-light",
                                ThemePreference::Light,
                                ap.theme == ThemePreference::Light,
                                p,
                                cx,
                            ))
                            .child(self.theme_preview_card(
                                "theme-system",
                                ThemePreference::MatchSystem,
                                ap.theme == ThemePreference::MatchSystem,
                                p,
                                cx,
                            )),
                    ),
            )
            .child(
                card(p)
                    .child(card_title("Accent colour", p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .children(AccentColor::ALL.into_iter().enumerate().map(|(i, accent)| {
                                let selected = ap.accent == accent;
                                div()
                                    .id(("accent-swatch", i))
                                    .w(px(28.))
                                    .h(px(28.))
                                    .rounded_full()
                                    .p(px(2.))
                                    .when(selected, |el| {
                                        el.border_2().border_color(rgb(0xffffff))
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        view.appearance.accent = accent;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .size_full()
                                            .rounded_full()
                                            .bg(rgb(accent.swatch())),
                                    )
                            })),
                    ),
            )
            .child(
                card(p)
                    .child(card_title("Display", p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(p.fs(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.text_primary))
                                            .child("Message density"),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("How much space sits between messages"),
                                    ),
                            )
                            .child(
                                div()
                                    .p(px(3.))
                                    .rounded(px(7.))
                                    .bg(rgb(p.input_bg))
                                    .border_1()
                                    .border_color(rgb(p.input_border))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(self.density_pill(
                                        "density-comfy",
                                        MessageDensity::Comfortable,
                                        ap.density == MessageDensity::Comfortable,
                                        p,
                                        cx,
                                    ))
                                    .child(self.density_pill(
                                        "density-compact",
                                        MessageDensity::Compact,
                                        ap.density == MessageDensity::Compact,
                                        p,
                                        cx,
                                    )),
                            ),
                    )
                    .child(divider(p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(p.fs(12.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.text_primary))
                                            .child("Text size"),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(12.))
                                            .text_color(rgb(p.text_secondary))
                                            .child(format!("{}%", ap.text_size_pct.round() as i32)),
                                    ),
                            )
                            .child(
                                Slider::new(&self.text_size_slider)
                                    .bg(rgb(p.accent_primary))
                                    .text_color(rgb(0xffffff)),
                            ),
                    )
                    .child(divider(p))
                    .child(toggle_row(
                        "app-reduce-motion",
                        "Reduce motion",
                        "Turn off animated backgrounds and effects",
                        ap.reduce_motion,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.appearance.reduce_motion = !view.appearance.reduce_motion;
                            cx.notify();
                        }),
                    )),
            )
            .child(card(p).child(dropdown_select(
                "app-lang",
                "Language",
                ap.language,
                LANGUAGE_OPTIONS,
                open_lang,
                p,
                cx.listener(|view, _, _, cx| {
                    view.open_dropdown = if view.open_dropdown == Some("app-lang") {
                        None
                    } else {
                        Some("app-lang")
                    };
                    cx.notify();
                }),
                {
                    let entity = cx.entity().clone();
                    move |opt, _win, cx| {
                        entity.update(cx, |view, cx| {
                            view.appearance.language = opt;
                            view.open_dropdown = None;
                            cx.notify();
                        });
                    }
                },
            )))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .child(secondary_btn(
                        "app-cancel",
                        "Cancel",
                        p,
                        cx.listener(|view, _, window, cx| {
                            view.appearance = view.saved_appearance.clone();
                            let pct = view.appearance.text_size_pct;
                            view.text_size_slider.update(cx, |s, cx| s.set_value(pct, window, cx));
                            view.apply_gpui_theme(window, cx);
                            view.open_dropdown = None;
                            view.message = "Appearance changes discarded.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "app-save",
                        "Save changes",
                        false,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.saved_appearance = view.appearance.clone();
                            view.open_dropdown = None;
                            view.message = "Appearance settings saved.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    )),
            )
    }

    fn theme_preview_card(
        &self,
        id: &'static str,
        pref: ThemePreference,
        selected: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let preview_bg = match pref {
            ThemePreference::Dark => linear_gradient(
                90.,
                linear_color_stop(rgb(0x1f213d), 0.),
                linear_color_stop(rgb(0x232544), 1.),
            ),
            ThemePreference::Light => linear_gradient(
                90.,
                linear_color_stop(rgb(0xffffff), 0.),
                linear_color_stop(rgb(0xf8f6fc), 1.),
            ),
            ThemePreference::MatchSystem => linear_gradient(
                90.,
                linear_color_stop(rgb(0x1f213d), 0.),
                linear_color_stop(rgb(0xf3f1f9), 1.),
            ),
        };

        div()
            .id(id)
            .flex_1()
            .p(px(10.))
            .rounded(px(9.))
            .bg(rgb(p.input_bg))
            .border_2()
            .border_color(rgb(if selected {
                p.accent_primary
            } else {
                p.input_border
            }))
            .flex()
            .flex_col()
            .gap(px(8.))
            .cursor_pointer()
            .hover(move |s| s.border_color(rgb(p.accent_secondary)))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.appearance.theme = pref;
                view.apply_gpui_theme(window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .h(px(64.))
                    .rounded(px(6.))
                    .p(px(10.))
                    .bg(preview_bg)
                    .border_1()
                    .border_color(rgb(0x3a3d63))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .child(
                        div()
                            .w(px(68.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(rgb(p.accent_primary)),
                    ),
            )
            .child(
                div()
                    .text_size(p.fs(12.))
                    .font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(rgb(p.text_primary))
                    .child(pref.label()),
            )
    }

    fn density_pill(
        &self,
        id: &'static str,
        density: MessageDensity,
        selected: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .px(px(12.))
            .py(px(5.))
            .rounded(px(5.))
            .when(selected, |el| {
                el.bg(linear_gradient(
                    90.,
                    linear_color_stop(rgb(p.accent_primary), 0.),
                    linear_color_stop(rgb(p.accent_secondary), 1.),
                ))
            })
            .text_size(p.fs(11.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(if selected { 0xffffff } else { p.text_secondary }))
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, _, cx| {
                view.appearance.density = density;
                cx.notify();
            }))
            .child(density.label())
    }

    // -------------------------------------------------------------------------
    // PAGE 6: VOICE & AUDIO
    // -------------------------------------------------------------------------
    fn render_voice_page(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let v = self.voice.clone();
        let open_in = self.open_dropdown == Some("voice-in");
        let open_out = self.open_dropdown == Some("voice-out");

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(p.row_gap())
            .child(self.page_header(
                "Voice & Audio",
                "Configure your microphone, speakers and voice clarity.",
                p,
            ))
            .child(
                card(p)
                    .child(card_title("Audio devices", p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_start()
                            .gap(px(14.))
                            .child(dropdown_select(
                                "voice-in",
                                "Input device",
                                v.input_device,
                                INPUT_DEVICE_OPTIONS,
                                open_in,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("voice-in") {
                                        None
                                    } else {
                                        Some("voice-in")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.voice.input_device = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ))
                            .child(dropdown_select(
                                "voice-out",
                                "Output device",
                                v.output_device,
                                OUTPUT_DEVICE_OPTIONS,
                                open_out,
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.open_dropdown = if view.open_dropdown == Some("voice-out") {
                                        None
                                    } else {
                                        Some("voice-out")
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().clone();
                                    move |opt, _win, cx| {
                                        entity.update(cx, |view, cx| {
                                            view.voice.output_device = opt;
                                            view.open_dropdown = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            )),
                    )
                    .child(divider(p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .gap(px(18.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.))
                                                    .text_color(rgb(p.text_primary))
                                                    .child("Input volume"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.))
                                                    .text_color(rgb(p.text_secondary))
                                                    .child(format!("{}%", v.input_volume_pct.round() as i32)),
                                            ),
                                    )
                                    .child(
                                        Slider::new(&self.input_volume_slider)
                                            .bg(rgb(p.accent_primary))
                                            .text_color(rgb(0xffffff)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.))
                                                    .text_color(rgb(p.text_primary))
                                                    .child("Output volume"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.))
                                                    .text_color(rgb(p.text_secondary))
                                                    .child(format!("{}%", v.output_volume_pct.round() as i32)),
                                            ),
                                    )
                                    .child(
                                        Slider::new(&self.output_volume_slider)
                                            .bg(rgb(p.accent_primary))
                                            .text_color(rgb(0xffffff)),
                                    ),
                            ),
                    ),
            )
            .child(
                card(p)
                    .child(card_title("Voice processing", p))
                    .child(toggle_row(
                        "voice-noise",
                        "Noise suppression",
                        "Reduce keyboard and background noise while speaking",
                        v.noise_suppression,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.voice.noise_suppression = !view.voice.noise_suppression;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(toggle_row(
                        "voice-echo",
                        "Echo cancellation",
                        "Prevent speaker audio from looping back into your mic",
                        v.echo_cancellation,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.voice.echo_cancellation = !view.voice.echo_cancellation;
                            cx.notify();
                        }),
                    ))
                    .child(divider(p))
                    .child(toggle_row(
                        "voice-gain",
                        "Automatic gain control",
                        "Keep your voice level balanced automatically",
                        v.auto_gain,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.voice.auto_gain = !view.voice.auto_gain;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                card(p)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(card_title("Input mode", p))
                                    .child(
                                        div()
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(p.text_muted))
                                            .child("Choose how your microphone transmits"),
                                    ),
                            )
                            .child(
                                div()
                                    .p(px(3.))
                                    .rounded(px(7.))
                                    .bg(rgb(p.input_bg))
                                    .border_1()
                                    .border_color(rgb(p.input_border))
                                    .flex()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .id("mode-va")
                                            .px(px(12.))
                                            .py(px(5.))
                                            .rounded(px(5.))
                                            .when(!v.push_to_talk, |el| {
                                                el.bg(rgb(p.accent_primary))
                                            })
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(if !v.push_to_talk {
                                                0xffffff
                                            } else {
                                                p.text_secondary
                                            }))
                                            .cursor_pointer()
                                            .on_click(cx.listener(|view, _, _, cx| {
                                                view.voice.push_to_talk = false;
                                                cx.notify();
                                            }))
                                            .child("Voice Activity"),
                                    )
                                    .child(
                                        div()
                                            .id("mode-ptt")
                                            .px(px(12.))
                                            .py(px(5.))
                                            .rounded(px(5.))
                                            .when(v.push_to_talk, |el| el.bg(rgb(p.accent_primary)))
                                            .text_size(p.fs(11.5))
                                            .text_color(rgb(if v.push_to_talk {
                                                0xffffff
                                            } else {
                                                p.text_secondary
                                            }))
                                            .cursor_pointer()
                                            .on_click(cx.listener(|view, _, _, cx| {
                                                view.voice.push_to_talk = true;
                                                cx.notify();
                                            }))
                                            .child("Push to Talk"),
                                    ),
                            ),
                    )
                    .child(divider(p))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(p.fs(12.))
                                            .text_color(rgb(p.text_secondary))
                                            .child(if v.mic_testing {
                                                "Mic check active — speak to monitor input level"
                                            } else {
                                                "Check your microphone level locally"
                                            }),
                                    )
                                    .child(secondary_btn(
                                        "mic-test-btn",
                                        if v.mic_testing {
                                            "Stop mic test"
                                        } else {
                                            "Test microphone"
                                        },
                                        p,
                                        cx.listener(|view, _, _, cx| {
                                            view.voice.mic_testing = !view.voice.mic_testing;
                                            cx.notify();
                                        }),
                                    )),
                            )
                            .when(v.mic_testing, |el| {
                                let pct = (self.mic_rms.clamp(0.0, 1.0) * 100.0).max(4.0);
                                el.child(
                                    div()
                                        .w_full()
                                        .h(px(8.))
                                        .rounded_full()
                                        .bg(rgb(p.input_bg))
                                        .border_1()
                                        .border_color(rgb(p.input_border))
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(pct / 100.0))
                                                .rounded_full()
                                                .bg(linear_gradient(
                                                    90.,
                                                    linear_color_stop(rgb(0x22d3ee), 0.),
                                                    linear_color_stop(rgb(p.accent_secondary), 1.),
                                                )),
                                        ),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .child(secondary_btn(
                        "voice-cancel",
                        "Cancel",
                        p,
                        cx.listener(|view, _, window, cx| {
                            view.voice = view.saved_voice.clone();
                            let iv = view.voice.input_volume_pct;
                            let ov = view.voice.output_volume_pct;
                            view.input_volume_slider.update(cx, |s, cx| s.set_value(iv, window, cx));
                            view.output_volume_slider.update(cx, |s, cx| s.set_value(ov, window, cx));
                            view.open_dropdown = None;
                            view.message = "Voice & audio changes discarded.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "voice-save",
                        "Save changes",
                        false,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.saved_voice = view.voice.clone();
                            view.open_dropdown = None;
                            view.message = "Voice & audio preferences saved.".into();
                            view.message_is_error = false;
                            cx.notify();
                        }),
                    )),
            )
    }

    pub fn apply_gpui_theme(&self, window: &mut Window, cx: &mut App) {
        let mode = match self.appearance.theme {
            ThemePreference::Dark => ThemeMode::Dark,
            ThemePreference::Light => ThemeMode::Light,
            ThemePreference::MatchSystem => ThemeMode::from(window.appearance()),
        };
        Theme::change(mode, Some(window), cx);
    }
}
