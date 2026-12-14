use crate::ui::components::{card, primary_btn, svg_icon};
use crate::ui::shell::RightSummary;
use crate::ui::{AuthView, ChatMessage, SettingsTab, vicinity_mark};
use gpui_kit::assets::IconName;
use gpui_kit::component::{input::Input, scroll::ScrollableElement as _};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

const CHANNELS: &[(&str, &str)] = &[
    ("general", "Everyday community chat and Victus Cloud updates"),
    ("announcements", "Release notes, milestones, and platform news"),
    ("development", "Engineering discussions, Rust, GPUI, and tooling"),
];

impl AuthView {
    pub fn render_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette(window);
        let user = self.user.as_ref();
        let email = user
            .map(|u| u.email.clone())
            .unwrap_or_else(|| "member@vicinity.app".into());
        let country = user
            .map(|u| u.country.clone())
            .unwrap_or_else(|| "India".into());
        let presence = user
            .map(|u| u.presence.clone())
            .unwrap_or_else(|| "online".into());

        let sidebar_items = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .text_size(p.fs(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.sidebar_text_muted))
                    .child("TEXT CHANNELS"),
            )
            .children(CHANNELS.iter().enumerate().map(|(i, &(name, _))| {
                let active = self.active_channel == name;
                div()
                    .id(("ws-channel", i))
                    .w_full()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(active, |el| {
                        el.bg(rgb(p.sidebar_active))
                            .border_1()
                            .border_color(rgb(p.sidebar_active_border))
                    })
                    .when(!active, |el| el.hover(move |s| s.bg(rgb(p.sidebar_hover))))
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.active_channel = name;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(p.fs(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(if active {
                                p.accent_secondary
                            } else {
                                p.sidebar_text_muted
                            }))
                            .child("#"),
                    )
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                            .text_color(rgb(if active {
                                p.sidebar_text
                            } else {
                                p.sidebar_text_muted
                            }))
                            .child(name),
                    )
            }))
            .child(
                div()
                    .mt(px(14.))
                    .px(px(8.))
                    .py(px(4.))
                    .text_size(p.fs(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.sidebar_text_muted))
                    .child("VOICE CHANNELS"),
            )
            .children(["Lounge", "Dev Sync"].into_iter().enumerate().map(|(i, room)| {
                div()
                    .id(("ws-voice", i))
                    .w_full()
                    .px(px(12.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.sidebar_hover)))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.settings_open = true;
                        view.active_settings_tab = SettingsTab::VoiceAndAudio;
                        cx.notify();
                    }))
                    .child(svg_icon(IconName::Volume2, 14., p.sidebar_text_muted))
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(p.sidebar_text_muted))
                            .child(room),
                    )
            }))
            .child(
                div()
                    .mt_auto()
                    .id("ws-open-settings")
                    .w_full()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.sidebar_hover)))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.settings_open = true;
                        view.active_settings_tab = SettingsTab::MyProfile;
                        cx.notify();
                    }))
                    .child(svg_icon(IconName::Settings, 14., p.sidebar_text_muted))
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(p.sidebar_text_muted))
                            .child("Account & Settings"),
                    ),
            )
            .into_any_element();

        let topic = CHANNELS
            .iter()
            .find(|(n, _)| *n == self.active_channel)
            .map(|(_, t)| *t)
            .unwrap_or("");

        let search_filter = self.search_query.read(cx).value().trim().to_lowercase();
        let filtered_messages: Vec<ChatMessage> = self
            .messages
            .iter()
            .filter(|m| m.channel == self.active_channel)
            .filter(|m| {
                search_filter.is_empty()
                    || m.body.to_lowercase().contains(&search_filter)
                    || m.author.to_lowercase().contains(&search_filter)
            })
            .cloned()
            .collect();

        let center = div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .px(px(24.))
                    .py(px(14.))
                    .border_b_1()
                    .border_color(rgb(p.divider))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                div()
                                    .text_size(p.fs(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.accent_secondary))
                                    .child("#"),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(16.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(self.active_channel),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.text_muted))
                                    .child(format!("·  {topic}")),
                            ),
                    )
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(4.))
                            .rounded_full()
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .text_size(p.fs(11.))
                            .text_color(rgb(p.status_green))
                            .child("Connected"),
                    ),
            )
            .child(
                div()
                    .id("ws-messages-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p(px(24.))
                    .flex()
                    .flex_col()
                    .gap(p.row_gap())
                    .child(
                        card(p)
                            .child(
                                div()
                                    .w_full()
                                    .h(px(6.))
                                    .rounded_full()
                                    .bg(linear_gradient(
                                        90.,
                                        linear_color_stop(rgb(p.accent_primary), 0.),
                                        linear_color_stop(rgb(0x22d3ee), 1.),
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(format!("Welcome to #{}", self.active_channel)),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .text_color(rgb(p.text_secondary))
                                    .child(format!(
                                        "Signed in as {email}. No Shop. No Orbs. No Nitro. Just community."
                                    )),
                            ),
                    )
                    .children(filtered_messages.into_iter().map(|msg| {
                        card(p).child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(12.))
                                .child(
                                    img(vicinity_mark())
                                        .w(px(34.))
                                        .h(px(34.))
                                        .rounded_full()
                                        .object_fit(ObjectFit::Cover),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .text_size(p.fs(13.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(p.text_primary))
                                                        .child(msg.author),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(p.fs(11.))
                                                        .text_color(rgb(p.text_muted))
                                                        .child(format!("{} · {}", msg.handle, msg.time)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(p.fs(12.5))
                                                .text_color(rgb(p.text_secondary))
                                                .child(msg.body),
                                        ),
                                ),
                        )
                    })),
            )
            .child(
                div()
                    .w_full()
                    .px(px(24.))
                    .py(px(14.))
                    .border_t_1()
                    .border_color(rgb(p.divider))
                    .child(
                        div()
                            .w_full()
                            .h(px(42.))
                            .px(px(14.))
                            .rounded(px(9.))
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(p.fs(12.5))
                                    .text_color(rgb(p.text_primary))
                                    .child(
                                        Input::new(&self.chat_input)
                                            .appearance(false)
                                            .bordered(false)
                                            .w_full(),
                                    ),
                            )
                            .child(primary_btn(
                                "send-chat-btn",
                                "Send",
                                false,
                                p,
                                cx.listener(|view, _, window, cx| view.send_chat_message(window, cx)),
                            )),
                    ),
            )
            .into_any_element();

        let summary = RightSummary {
            title: "Channel Info",
            rows: vec![
                ("Channel", format!("#{}", self.active_channel), p.text_primary),
                ("Presence", presence, p.status_green),
                ("Region", country, p.text_primary),
                ("Density", p.density.label().into(), p.text_primary),
            ],
        };

        self.render_app_shell("Vicinity", sidebar_items, center, summary, p, cx)
    }

    fn send_chat_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.chat_input.read(cx).value().trim().to_owned();
        if body.is_empty() {
            return;
        }
        let author = self
            .user
            .as_ref()
            .map(|u| {
                if u.display_name.trim().is_empty() {
                    "Sophie Fortune".to_owned()
                } else {
                    u.display_name.clone()
                }
            })
            .unwrap_or_else(|| "Sophie Fortune".into());
        let handle = self
            .user
            .as_ref()
            .map(|u| {
                if u.username.trim().is_empty() {
                    "@sophiefortune".to_owned()
                } else {
                    format!("@{}", u.username)
                }
            })
            .unwrap_or_else(|| "@sophiefortune".into());

        self.messages.push(ChatMessage {
            author,
            handle,
            time: "Just now".into(),
            channel: self.active_channel.to_owned(),
            body,
        });
        self.chat_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        cx.notify();
    }
}
