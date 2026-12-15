use crate::ui::api;
use crate::ui::components::{card, danger_btn, divider, primary_btn, secondary_btn, svg_icon};
use crate::ui::models::{
    Channel, ChannelKind, CommunitySettingsTab, DmThread, FriendsFilter, PresenceStatus,
    RichMessage, WorkspaceModal,
};
use crate::ui::shell::RightSummary;
use crate::ui::theme::Palette;
use crate::ui::{AuthView, SettingsTab, SpaceRailItem, vicinity_mark};
use gpui_kit::assets::IconName;
use gpui_kit::component::{input::Input, scroll::ScrollableElement as _};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

const QUICK_EMOJIS: &[&str] = &["👍", "💜", "🔥", "🚀", "👀", "✅"];

impl AuthView {
    pub fn render_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette(window);
        if self.active_space == SpaceRailItem::Home {
            return self.render_home_dms_workspace(p, cx);
        }

        let cid = self.active_community_id.clone();
        let comm = self.communities.iter().find(|c| c.id == cid).cloned();
        let comm_name = comm
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Vicinity".into());

        let comm_channels: Vec<Channel> = self
            .channels
            .iter()
            .filter(|c| c.community_id == cid)
            .cloned()
            .collect();
        let text_channels: Vec<Channel> = comm_channels
            .iter()
            .filter(|c| c.kind != ChannelKind::Voice)
            .cloned()
            .collect();
        let voice_channels: Vec<Channel> = comm_channels
            .iter()
            .filter(|c| c.kind == ChannelKind::Voice)
            .cloned()
            .collect();

        let mut text_categories: Vec<(String, Vec<Channel>)> = Vec::new();
        for ch in &text_channels {
            if let Some((_, list)) = text_categories.iter_mut().find(|(cat, _)| cat == &ch.category) {
                list.push(ch.clone());
            } else {
                text_categories.push((ch.category.clone(), vec![ch.clone()]));
            }
        }
        if text_categories.is_empty() {
            text_categories.push(("TEXT CHANNELS".into(), Vec::new()));
        }

        let active_chan = self
            .channels
            .iter()
            .find(|c| c.id == self.active_channel_id)
            .cloned()
            .or_else(|| comm_channels.first().cloned());
        let active_chan_id = active_chan
            .as_ref()
            .map(|c| c.id.clone())
            .unwrap_or_else(|| self.active_channel_id.clone());
        let active_chan_name = active_chan
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| self.active_channel.clone());

        let sidebar_items = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .px(px(6.))
                    .pb(px(6.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("open-comm-settings-btn")
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff14)))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .on_click(cx.listener(move |view, _, window, cx| {
                                if let Some(c) = view.communities.iter().find(|c| c.id == view.active_community_id).cloned() {
                                    view.comm_edit_name.update(cx, |s, cx| s.set_value(c.name, window, cx));
                                    view.comm_edit_desc.update(cx, |s, cx| s.set_value(c.description, window, cx));
                                    view.comm_blocked_words.update(cx, |s, cx| s.set_value(c.blocked_words, window, cx));
                                }
                                view.active_modal = WorkspaceModal::CommunitySettings(CommunitySettingsTab::Overview);
                                cx.notify();
                            }))
                            .child(svg_icon(IconName::Shield, 12., p.accent_secondary))
                            .child(
                                div()
                                    .text_size(p.fs(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.sidebar_text))
                                    .child("Server Controls"),
                            ),
                    )
                    .child(
                        div()
                            .id("add-channel-plus")
                            .w(px(24.))
                            .h(px(24.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff18)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.new_channel_kind = ChannelKind::Text;
                                view.new_channel_slow_mode = 0;
                                view.new_channel_private = false;
                                view.new_channel_nsfw = false;
                                view.active_modal = WorkspaceModal::CreateChannel;
                                cx.notify();
                            }))
                            .child(svg_icon(IconName::Plus, 14., p.sidebar_text)),
                    ),
            )
            .children({
                let mut rows: Vec<AnyElement> = Vec::new();
                for (ci, (category, chans)) in text_categories.into_iter().enumerate() {
                    let collapsed = self.collapsed_categories.contains(&category);
                    let cat_toggle = category.clone();
                    rows.push(
                        div()
                            .id(("ws-category", ci))
                            .w_full()
                            .mt(px(6.))
                            .px(px(8.))
                            .py(px(3.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff0e)))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                if !view.collapsed_categories.remove(&cat_toggle) {
                                    view.collapsed_categories.insert(cat_toggle.clone());
                                }
                                view.persist_workspace();
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(p.fs(9.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.sidebar_text_muted))
                                    .child(format!(
                                        "{}  {}",
                                        if collapsed { "▸" } else { "▾" },
                                        category.to_uppercase()
                                    )),
                            )
                            .into_any_element(),
                    );
                    if !collapsed {
                        for (chi, ch) in chans.iter().enumerate() {
                            let active = ch.id == active_chan_id;
                            rows.push(self.sidebar_channel_row(
                                ch,
                                ci * 32 + chi,
                                active,
                                p,
                                cx,
                            ));
                        }
                    }
                }
                rows
            })
            .child(
                div()
                    .mt(px(12.))
                    .px(px(8.))
                    .py(px(4.))
                    .text_size(p.fs(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.sidebar_text_muted))
                    .child("VOICE CHANNELS"),
            )
            .children(voice_channels.into_iter().enumerate().map(|(i, room)| {
                let connected = self.active_voice_channel_id.as_deref() == Some(room.id.as_str());
                let room_click = room.clone();
                div()
                    .id(("ws-voice", i))
                    .w_full()
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .when(connected, |el| {
                        el.bg(rgb(p.sidebar_active))
                            .border_1()
                            .border_color(rgb(p.status_green))
                    })
                    .when(!connected, |el| el.hover(move |s| s.bg(rgb(p.sidebar_hover))))
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.select_channel(room_click.clone(), window, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(svg_icon(
                                IconName::Volume2,
                                14.,
                                if connected { p.status_green } else { p.sidebar_text_muted },
                            ))
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .text_color(rgb(if connected { p.sidebar_text } else { p.sidebar_text_muted }))
                                    .child(room.name.clone()),
                            ),
                    )
                    .when(connected, |el| {
                        el.child(
                            div()
                                .text_size(p.fs(10.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.status_green))
                                .child("LIVE"),
                        )
                    })
            }))
            .child(
                div()
                    .mt_auto()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .id("ws-open-pins")
                            .w_full()
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(8.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.sidebar_hover)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.active_modal = WorkspaceModal::PinnedAndSaved;
                                cx.notify();
                            }))
                            .child(svg_icon(IconName::Star, 13., p.sidebar_text_muted))
                            .child(
                                div()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.sidebar_text_muted))
                                    .child("Pinned & Saved"),
                            ),
                    )
                    .child(
                        div()
                            .id("ws-open-settings")
                            .w_full()
                            .px(px(10.))
                            .py(px(6.))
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
                            .child(svg_icon(IconName::Settings, 13., p.sidebar_text_muted))
                            .child(
                                div()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.sidebar_text_muted))
                                    .child("Account & Settings"),
                            ),
                    ),
            )
            .into_any_element();

        let is_voice_view = active_chan
            .as_ref()
            .is_some_and(|c| c.kind == ChannelKind::Voice);

        let center = if is_voice_view {
            self.render_voice_room(&active_chan_name, p, cx)
        } else {
            self.render_text_channel(active_chan.as_ref(), &active_chan_id, &active_chan_name, p, cx)
        };

        let presence = self
            .user
            .as_ref()
            .map(|u| PresenceStatus::from_api(&u.presence).label().to_owned())
            .unwrap_or_else(|| "Online".into());
        let country = self
            .user
            .as_ref()
            .map(|u| u.country.clone())
            .unwrap_or_else(|| "India".into());

        let summary = RightSummary {
            title: "Space Status",
            rows: vec![
                ("Space", comm_name.clone(), p.text_primary),
                ("Channel", format!("#{active_chan_name}"), p.accent_secondary),
                ("Presence", presence, p.status_green),
                ("Region", country, p.text_primary),
            ],
        };

        self.render_app_shell(&comm_name, sidebar_items, center, summary, p, cx)
            .into_any_element()
    }

    fn server_menu(&self, invite_code: &str, p: Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let code = invite_code.to_owned();
        let cid_mark = self.active_community_id.clone();
        let cid_leave = self.active_community_id.clone();
        let cid_settings = self.active_community_id.clone();
        let comm = self
            .communities
            .iter()
            .find(|c| c.id == self.active_community_id)
            .cloned();

        div()
            .id("server-menu")
            .absolute()
            .right(px(24.))
            .top(px(42.))
            .w(px(214.))
            .p(px(6.))
            .rounded(px(9.))
            .bg(rgb(p.card_bg))
            .border_1()
            .border_color(rgb(p.card_border))
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(server_menu_row(
                "menu-invite",
                "Invite People",
                false,
                p,
                cx.listener(move |view, _, _, cx| {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(code.clone()));
                    view.server_dropdown_open = false;
                    view.set_message(
                        format!("Invite code {code} copied to clipboard."),
                        false,
                        cx,
                    );
                    cx.notify();
                }),
            ))
            .child(server_menu_row(
                "menu-create-channel",
                "Create Channel",
                false,
                p,
                cx.listener(|view, _, window, cx| {
                    view.new_channel_kind = ChannelKind::Text;
                    view.new_channel_slow_mode = 0;
                    view.new_channel_private = false;
                    view.new_channel_nsfw = false;
                    view.new_channel_name
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    view.active_modal = WorkspaceModal::CreateChannel;
                    view.server_dropdown_open = false;
                    cx.notify();
                }),
            ))
            .child(server_menu_row(
                "menu-server-settings",
                "Server Settings",
                false,
                p,
                cx.listener(move |view, _, window, cx| {
                    if let Some(comm) = view
                        .communities
                        .iter()
                        .find(|c| c.id == cid_settings)
                        .cloned()
                    {
                        view.comm_edit_name
                            .update(cx, |s, cx| s.set_value(comm.name, window, cx));
                        view.comm_edit_desc
                            .update(cx, |s, cx| s.set_value(comm.description, window, cx));
                        view.comm_blocked_words.update(cx, |s, cx| {
                            s.set_value(comm.blocked_words, window, cx)
                        });
                    }
                    view.active_modal =
                        WorkspaceModal::CommunitySettings(CommunitySettingsTab::Overview);
                    view.server_dropdown_open = false;
                    cx.notify();
                }),
            ))
            .child(server_menu_row(
                "menu-mark-read",
                "Mark All Read",
                false,
                p,
                cx.listener(move |view, _, _, cx| {
                    for ch in view
                        .channels
                        .iter_mut()
                        .filter(|c| c.community_id == cid_mark)
                    {
                        ch.unread_count = 0;
                        ch.mention_count = 0;
                    }
                    for n in &mut view.notifications_inbox {
                        n.read = true;
                    }
                    view.server_dropdown_open = false;
                    view.persist_workspace();
                    view.set_message("All messages marked as read.", false, cx);
                    cx.notify();
                }),
            ))
            .child(divider(p))
            .child(server_menu_row(
                "menu-leave-server",
                "Leave Server",
                true,
                p,
                cx.listener(move |view, _, _, cx| {
                    view.leave_community_action(cid_leave.clone(), cx);
                }),
            ))
            .when_some(comm, |el, comm| {
                el.child(server_menu_row(
                    "menu-delete-server",
                    "Delete Server",
                    true,
                    p,
                    cx.listener(move |view, _, _, cx| {
                        if view
                            .user
                            .as_ref()
                            .is_some_and(|u| u.id == comm.owner_id)
                        {
                            view.delete_community_action(comm.id.clone(), cx);
                        } else {
                            view.set_message("Only the owner can delete this server.", true, cx);
                            view.server_dropdown_open = false;
                            cx.notify();
                        }
                    }),
                ))
            })
    }

    fn sidebar_channel_row(
        &self,
        ch: &Channel,
        idx: usize,
        active: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ch_click = ch.clone();
        let ch_edit = ch.clone();
        let prefix = match ch.kind {
            ChannelKind::Announcement => "!",
            _ => "#",
        };
        div()
            .id(("ws-channel", idx))
            .w_full()
            .px(px(10.))
            .py(px(7.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .when(active, |el| {
                el.bg(rgb(p.sidebar_active))
                    .border_1()
                    .border_color(rgb(p.sidebar_active_border))
            })
            .when(!active, |el| el.hover(move |s| s.bg(rgb(p.sidebar_hover))))
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, window, cx| {
                view.select_channel(ch_click.clone(), window, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(p.fs(13.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(if active {
                                p.accent_secondary
                            } else {
                                p.sidebar_text_muted
                            }))
                            .child(prefix),
                    )
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if active {
                                p.sidebar_text
                            } else {
                                p.sidebar_text_muted
                            }))
                            .truncate()
                            .child(ch.name.clone()),
                    )
                    .when(ch.is_private, |el| {
                        el.child(svg_icon(IconName::Lock, 11., p.sidebar_text_muted))
                    })
                    .when(ch.is_nsfw, |el| {
                        el.child(
                            div()
                                .px(px(4.))
                                .rounded(px(3.))
                                .bg(rgb(0x422134))
                                .text_size(p.fs(8.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.status_red))
                                .child("18+"),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .when(ch.unread_count > 0, |el| {
                        el.child(
                            div()
                                .px(px(5.))
                                .py(px(1.))
                                .rounded_full()
                                .bg(rgb(p.accent_primary))
                                .text_size(p.fs(10.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0xffffff))
                                .child(ch.unread_count.to_string()),
                        )
                    })
                    .child(
                        div()
                            .id(("edit-chan-icon", idx))
                            .p(px(2.))
                            .rounded(px(4.))
                            .hover(|s| s.bg(rgba(0xffffff18)))
                            .on_click(cx.listener(move |view, _, window, cx| {
                                view.new_channel_name
                                    .update(cx, |s, cx| s.set_value(ch_edit.name.clone(), window, cx));
                                view.new_channel_topic.update(cx, |s, cx| {
                                    s.set_value(ch_edit.topic.clone(), window, cx)
                                });
                                view.new_channel_kind = ch_edit.kind;
                                view.new_channel_slow_mode = ch_edit.slow_mode_secs;
                                view.new_channel_private = ch_edit.is_private;
                                view.new_channel_nsfw = ch_edit.is_nsfw;
                                view.active_modal = WorkspaceModal::EditChannel(ch_edit.id.clone());
                                cx.notify();
                            }))
                            .child(svg_icon(
                                IconName::SlidersHorizontal,
                                11.,
                                p.sidebar_text_muted,
                            )),
                    ),
            )
            .into_any_element()
    }

    fn render_text_channel(
        &mut self,
        active_chan: Option<&Channel>,
        active_chan_id: &str,
        active_chan_name: &str,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let topic = active_chan.map(|c| c.topic.clone()).unwrap_or_default();
        let is_nsfw = active_chan.is_some_and(|c| c.is_nsfw);
        let slow_mode = active_chan.map(|c| c.slow_mode_secs).unwrap_or(0);

        if is_nsfw && !self.nsfw_acknowledged.contains(active_chan_id) {
            let chan_gate = active_chan_id.to_owned();
            let chan_name = active_chan_name.to_owned();
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .px(px(24.))
                        .py(px(12.))
                        .border_b_1()
                        .border_color(rgb(p.divider))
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
                                .child(chan_name.clone()),
                        )
                        .child(
                            div()
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(4.))
                                .bg(rgb(0x422134))
                                .text_size(p.fs(10.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.status_red))
                                .child("18+"),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(24.))
                        .child(
                            card(p)
                                .w(px(430.))
                                .items_center()
                                .child(svg_icon(IconName::ShieldAlert, 34., p.status_red))
                                .child(
                                    div()
                                        .mt(px(4.))
                                        .text_size(p.fs(17.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.text_primary))
                                        .child("Age-restricted channel"),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(12.5))
                                        .text_color(rgb(p.text_secondary))
                                        .child(format!(
                                            "#{chan_name} may contain mature content. Confirm you are 18 or older to view it."
                                        )),
                                )
                                .child(primary_btn(
                                    "nsfw-ack-btn",
                                    "I'm 18 or older — Enter Channel",
                                    false,
                                    p,
                                    cx.listener(move |view, _, _, cx| {
                                        view.nsfw_acknowledged.insert(chan_gate.clone());
                                        view.persist_workspace();
                                        cx.notify();
                                    }),
                                )),
                        ),
                )
                .into_any_element();
        }
        let email = self
            .user
            .as_ref()
            .map(|u| u.email.clone())
            .unwrap_or_else(|| "member@vicinity.app".into());

        let raw_q = self.search_query.read(cx).value().trim().to_lowercase();
        let chan_id_owned = active_chan_id.to_owned();
        let filtered_messages: Vec<RichMessage> = self
            .rich_messages
            .iter()
            .filter(|m| {
                if raw_q.is_empty() {
                    return m.channel_id == chan_id_owned;
                }
                let mut matches = true;
                for token in raw_q.split_whitespace() {
                    if let Some(u) = token.strip_prefix("from:") {
                        if !m.author.to_lowercase().contains(u)
                            && !m.author_handle.to_lowercase().contains(u)
                        {
                            matches = false;
                        }
                    } else if let Some(ch_f) = token.strip_prefix("in:") {
                        let ch_f = ch_f.trim_start_matches('#');
                        let ch_name = self
                            .channels
                            .iter()
                            .find(|c| c.id == m.channel_id)
                            .map(|c| c.name.to_lowercase())
                            .unwrap_or_default();
                        if !ch_name.contains(ch_f) {
                            matches = false;
                        }
                    } else if token == "has:attachment" {
                        if m.attachments.is_empty() {
                            matches = false;
                        }
                    } else if !m.body.to_lowercase().contains(token)
                        && !m.author.to_lowercase().contains(token)
                    {
                        matches = false;
                    }
                }
                matches
            })
            .cloned()
            .collect();

        let is_chan_muted = self.muted_channels.contains(active_chan_id);
        let chan_id_mute = active_chan_id.to_owned();
        let chan_id_typing = active_chan_id.to_owned();
        let chat_text = self.chat_input.read(cx).value().to_owned();
        let mut composer_hints: Vec<String> = Vec::new();
        if chat_text.starts_with('/') && !chat_text.contains(' ') {
            for cmd in [
                "/poll question | option A | option B",
                "/shrug",
                "/tableflip",
                "/me action",
                "/nick name",
                "/topic text",
                "/help",
            ] {
                if cmd.starts_with(chat_text.as_str()) {
                    composer_hints.push(cmd.to_owned());
                }
            }
        } else if let Some(token) = chat_text.split_whitespace().last() {
            if let Some(q) = token.strip_prefix('@') {
                let q = q.to_lowercase();
                let mut names: Vec<String> = self
                    .communities
                    .iter()
                    .find(|c| c.id == self.active_community_id)
                    .map(|c| {
                        c.members
                            .iter()
                            .map(|m| m.display_name.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                for msg in &self.rich_messages {
                    if msg.channel_id == active_chan_id && !names.contains(&msg.author) {
                        names.push(msg.author.clone());
                    }
                }
                for name in names {
                    if q.is_empty() || name.to_lowercase().contains(&q) {
                        composer_hints.push(format!("@{name}"));
                        if composer_hints.len() >= 6 {
                            break;
                        }
                    }
                }
            }
        }
        let typing_line = self
            .typing_users
            .get(active_chan_id)
            .filter(|(_, ts)| crate::now_secs_u64().saturating_sub(*ts) < 6)
            .map(|(name, _)| format!("{name} is typing…"));
        let invite_code = self
            .communities
            .iter()
            .find(|c| c.id == self.active_community_id)
            .map(|c| c.invite_code.clone())
            .unwrap_or_else(|| "VIC-VICTUS".into());
        let invite_code_btn = invite_code.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .px(px(24.))
                    .py(px(12.))
                    .border_b_1()
                    .border_color(rgb(p.divider))
                    .flex()
                    .items_center()
                    .justify_between()
                    .relative()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .min_w_0()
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
                                    .child(active_chan_name.to_owned()),
                            )
                            .when(is_nsfw, |el| {
                                el.child(
                                    div()
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded(px(4.))
                                        .bg(rgb(0x422134))
                                        .text_size(p.fs(10.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.status_red))
                                        .child("18+"),
                                )
                            })
                            .when(slow_mode > 0, |el| {
                                el.child(
                                    div()
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded(px(4.))
                                        .bg(rgb(p.card_bg))
                                        .text_size(p.fs(10.5))
                                        .text_color(rgb(p.status_amber))
                                        .child(format!("Slow {slow_mode}s")),
                                )
                            })
                            .when(!topic.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(p.fs(12.))
                                        .text_color(rgb(p.text_muted))
                                        .truncate()
                                        .child(format!("·  {topic}")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(secondary_btn(
                                "mute-chan-btn",
                                if is_chan_muted { "Muted" } else { "Mute" },
                                p,
                                cx.listener(move |view, _, _, cx| {
                                    if !view.muted_channels.remove(&chan_id_mute) {
                                        view.muted_channels.insert(chan_id_mute.clone());
                                    }
                                    view.persist_workspace();
                                    cx.notify();
                                }),
                            ))
                            .child(secondary_btn(
                                "header-pins-btn",
                                "Pins",
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.active_modal = WorkspaceModal::PinnedAndSaved;
                                    cx.notify();
                                }),
                            ))
                            .child(secondary_btn(
                                "invite-people-btn",
                                "Invite",
                                p,
                                cx.listener(move |view, _, _, cx| {
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                        invite_code_btn.clone(),
                                    ));
                                    view.set_message(
                                        format!(
                                            "Invite code {} copied to clipboard.",
                                            invite_code_btn
                                        ),
                                        false,
                                        cx,
                                    );
                                    cx.notify();
                                }),
                            ))
                            .child(
                                div()
                                    .id("server-menu-toggle")
                                    .w(px(24.))
                                    .h(px(24.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgba(0xffffff18)))
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.server_dropdown_open = !view.server_dropdown_open;
                                        cx.notify();
                                    }))
                                    .child(svg_icon(
                                        IconName::ChevronDown,
                                        14.,
                                        p.text_muted,
                                    )),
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
                                    .text_color(rgb(if self.ws_connected { p.status_green } else { p.status_amber }))
                                    .child(if self.ws_connected { "Live WS" } else { "Local Sync" }),
                            ),
                    )
                    .when(self.server_dropdown_open, |el| {
                        el.child(self.server_menu(&invite_code, p, cx))
                    }),
            )
            .when(!self.message.is_empty(), |el| {
                el.child(
                    div()
                        .mx(px(24.))
                        .mt(px(8.))
                        .px(px(12.))
                        .py(px(7.))
                        .rounded(px(7.))
                        .bg(rgb(if self.message_is_error { 0x422134 } else { 0x1e3836 }))
                        .text_size(p.fs(12.))
                        .text_color(rgb(if self.message_is_error { p.status_red } else { p.status_green }))
                        .child(self.message.clone()),
                )
            })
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
                                    .text_size(p.fs(16.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(format!("Welcome to #{active_chan_name}")),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.text_secondary))
                                    .child(format!(
                                        "Signed in as {email}. Ctrl+K for shortcuts · Attach images/files up to 5 MB · Launch Polls · Open Threads."
                                    )),
                            ),
                    )
                    .children(filtered_messages.into_iter().enumerate().map(|(idx, msg)| {
                        self.render_message_card(idx, msg, p, cx)
                    })),
            )
            .when_some(self.replying_to_message_id.clone(), |el, _| {
                el.child(
                    div()
                        .mx(px(24.))
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(7.))
                        .bg(rgb(p.card_bg))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(p.fs(11.5))
                                .text_color(rgb(p.accent_secondary))
                                .child("Replying to message…"),
                        )
                        .child(
                            div()
                                .id("cancel-reply")
                                .text_size(p.fs(11.5))
                                .cursor_pointer()
                                .text_color(rgb(p.text_muted))
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.replying_to_message_id = None;
                                    cx.notify();
                                }))
                                .child("Cancel"),
                        ),
                )
            })
            .when_some(self.editing_message_id.clone(), |el, _| {
                el.child(
                    div()
                        .mx(px(24.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(rgb(p.card_bg))
                        .border_1()
                        .border_color(rgb(p.accent_secondary))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .text_size(p.fs(12.))
                                .text_color(rgb(p.text_primary))
                                .child(Input::new(&self.edit_message_input).appearance(false).bordered(false).w_full()),
                        )
                        .child(primary_btn(
                            "save-edit-msg-btn",
                            "Save Edit",
                            false,
                            p,
                            cx.listener(|view, _, window, cx| view.submit_edit_message_action(window, cx)),
                        ))
                        .child(secondary_btn(
                            "cancel-edit-msg-btn",
                            "Cancel",
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.editing_message_id = None;
                                cx.notify();
                            }),
                        )),
                )
            })
            .when(!self.pending_attachments.is_empty(), |el| {
                el.child(
                    div()
                        .mx(px(24.))
                        .mt(px(6.))
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(self.pending_attachments.iter().enumerate().map(|(i, att)| {
                            div()
                                .px(px(10.))
                                .py(px(5.))
                                .rounded(px(7.))
                                .bg(rgb(p.card_bg))
                                .border_1()
                                .border_color(rgb(p.accent_secondary))
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(svg_icon(IconName::File, 12., p.accent_secondary))
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_primary))
                                        .child(format!("{} ({} KB)", att.filename, (att.size_bytes / 1024).max(1))),
                                )
                                .child(
                                    div()
                                        .id(("rm-att", i))
                                        .cursor_pointer()
                                        .text_size(p.fs(11.))
                                        .text_color(rgb(p.status_red))
                                        .on_click(cx.listener(move |view, _, _, cx| {
                                            if i < view.pending_attachments.len() {
                                                view.pending_attachments.remove(i);
                                                cx.notify();
                                            }
                                        }))
                                        .child("✕"),
                                )
                        })),
                )
            })
            .when_some(typing_line, |el, line| {
                el.child(
                    div()
                        .px(px(26.))
                        .pb(px(2.))
                        .text_size(p.fs(10.5))
                        .text_color(rgb(p.accent_secondary))
                        .child(line),
                )
            })
            .when(!composer_hints.is_empty(), |el| {
                el.child(
                    div()
                        .px(px(24.))
                        .pt(px(6.))
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .children(composer_hints.into_iter().enumerate().map(|(hi, hint)| {
                            let hint_click = hint.clone();
                            div()
                                .id(("composer-hint", hi))
                                .px(px(8.))
                                .py(px(3.))
                                .rounded(px(5.))
                                .bg(rgb(p.input_bg))
                                .border_1()
                                .border_color(rgb(p.card_border))
                                .text_size(p.fs(10.5))
                                .text_color(rgb(p.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.border_color(rgb(p.accent_secondary)))
                                .on_click(cx.listener(move |view, _, window, cx| {
                                    let current = view.chat_input.read(cx).value().to_owned();
                                    let next = if hint_click.starts_with('/') {
                                        hint_click.clone()
                                    } else if let Some(at) = current.rfind('@') {
                                        format!("{}{} ", &current[..at], hint_click)
                                    } else {
                                        format!("{current} {hint_click} ")
                                    };
                                    view.chat_input
                                        .update(cx, |s, cx| s.set_value(next, window, cx));
                                    cx.notify();
                                }))
                                .child(hint)
                        })),
                )
            })
            .child(
                div()
                    .w_full()
                    .px(px(24.))
                    .py(px(14.))
                    .border_t_1()
                    .border_color(rgb(p.divider))
                    .on_key_down(cx.listener(move |view, _: &KeyDownEvent, _, cx| {
                        let now = crate::now_secs_u64();
                        if now.saturating_sub(view.last_typing_sent_at) >= 3 {
                            view.last_typing_sent_at = now;
                            let token = view.session_token.clone().unwrap_or_default();
                            let chan = chan_id_typing.clone();
                            cx.spawn(async move |_, cx| {
                                cx.background_spawn(async move {
                                    api::api_send_typing(&token, &chan)
                                })
                                .await;
                            })
                            .detach();
                        }
                    }))
                    .child(
                        div()
                            .w_full()
                            .h(px(44.))
                            .px(px(12.))
                            .rounded(px(9.))
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(secondary_btn(
                                "attach-file-btn",
                                "+ File",
                                p,
                                cx.listener(|view, _, _, cx| view.pick_chat_attachment(cx)),
                            ))
                            .child(secondary_btn(
                                "open-poll-modal-btn",
                                "Poll",
                                p,
                                cx.listener(|view, _, _, cx| {
                                    view.active_modal = WorkspaceModal::CreatePoll;
                                    cx.notify();
                                }),
                            ))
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
                                cx.listener(|view, _, window, cx| view.submit_rich_message(window, cx)),
                            )),
                    ),
            )
            .into_any_element()
    }

    fn render_message_card(
        &self,
        idx: usize,
        msg: RichMessage,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mid_reply = msg.id.clone();
        let mid_thread = msg.id.clone();
        let mid_emoji = msg.id.clone();
        let mid_pin = msg.id.clone();
        let mid_save = msg.id.clone();
        let mid_edit = msg.id.clone();
        let edit_body_initial = msg.body.clone();
        let mid_del = msg.id.clone();
        let rep_target = format!("{} ({})", msg.author, msg.id);
        let msg_id_for_poll = msg.id.clone();
        let show_emoji_picker = self.emoji_picker_for_msg.as_deref() == Some(msg.id.as_str());
        let author_click = msg.author.clone();
        let copy_link = format!(
            "{}/channels/{}/messages/{}",
            crate::ui::API_BASE_URL, msg.channel_id, msg.id
        );

        let has_code_block = msg.body.contains("```");
        let extracted_link = msg
            .body
            .split_whitespace()
            .find(|w| w.starts_with("https://") || w.starts_with("http://"))
            .map(ToOwned::to_owned);

        card(p)
            .when_some(msg.reply_preview.clone(), |el, preview| {
                el.child(
                    div()
                        .pl(px(8.))
                        .border_l_2()
                        .border_color(rgb(p.accent_secondary))
                        .text_size(p.fs(11.))
                        .text_color(rgb(p.text_muted))
                        .child(format!("↩ Replying to {preview}")),
                )
            })
            .child(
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
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(
                                                div()
                                                    .id(("msg-author", idx))
                                                    .text_size(p.fs(13.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.text_primary))
                                                    .cursor_pointer()
                                                    .hover(|s| s.underline())
                                                    .on_click(cx.listener(move |view, _, _, cx| {
                                                        view.active_modal =
                                                            WorkspaceModal::MemberProfile(
                                                                author_click.clone(),
                                                            );
                                                        cx.notify();
                                                    }))
                                                    .child(msg.author.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(11.))
                                                    .text_color(rgb(p.text_muted))
                                                    .child(format!(
                                                        "{} · {}{}",
                                                        msg.author_handle,
                                                        msg.time,
                                                        if msg.edited_at.is_empty() { "" } else { " (edited)" }
                                                    )),
                                            )
                                            .when(msg.pinned, |el| {
                                                el.child(
                                                    div()
                                                        .px(px(6.))
                                                        .py(px(1.))
                                                        .rounded(px(4.))
                                                        .bg(rgb(p.sidebar_active))
                                                        .text_size(p.fs(10.))
                                                        .text_color(rgb(p.accent_secondary))
                                                        .child("PINNED"),
                                                )
                                            })
                                            .when(msg.saved, |el| {
                                                el.child(
                                                    div()
                                                        .px(px(6.))
                                                        .py(px(1.))
                                                        .rounded(px(4.))
                                                        .bg(rgb(0x1e3836))
                                                        .text_size(p.fs(10.))
                                                        .text_color(rgb(p.status_green))
                                                        .child("SAVED"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .children([
                                                ("Reply", "msg-reply"),
                                                ("Thread", "msg-thread"),
                                                ("+", "msg-react"),
                                                (if msg.pinned { "Unpin" } else { "Pin" }, "msg-pin"),
                                                (if msg.saved { "Saved" } else { "Save" }, "msg-save"),
                                                ("Edit", "msg-edit"),
                                                ("Copy", "msg-copy"),
                                                ("Report", "msg-report"),
                                                ("Del", "msg-del"),
                                            ].into_iter().enumerate().map(|(bi, (label, kind))| {
                                                let mid_reply = mid_reply.clone();
                                                let mid_thread = mid_thread.clone();
                                                let mid_emoji = mid_emoji.clone();
                                                let mid_pin = mid_pin.clone();
                                                let mid_save = mid_save.clone();
                                                let mid_edit = mid_edit.clone();
                                                let edit_body = edit_body_initial.clone();
                                                let mid_del = mid_del.clone();
                                                let rep_target = rep_target.clone();
                                                let copy_link = copy_link.clone();
                                                div()
                                                    .id((kind, idx * 16 + bi))
                                                    .px(px(6.))
                                                    .py(px(2.))
                                                    .rounded(px(4.))
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(rgba(0xffffff16)))
                                                    .text_size(p.fs(10.5))
                                                    .text_color(rgb(p.text_muted))
                                                    .on_click(cx.listener(move |view, _, window, cx| {
                                                        match kind {
                                                            "msg-reply" => {
                                                                view.replying_to_message_id = Some(mid_reply.clone());
                                                            }
                                                            "msg-thread" => {
                                                                view.active_modal = WorkspaceModal::ThreadView(mid_thread.clone());
                                                            }
                                                            "msg-react" => {
                                                                if view.emoji_picker_for_msg.as_deref() == Some(mid_emoji.as_str()) {
                                                                    view.emoji_picker_for_msg = None;
                                                                } else {
                                                                    view.emoji_picker_for_msg = Some(mid_emoji.clone());
                                                                }
                                                            }
                                                            "msg-pin" => {
                                                                view.toggle_pin_action(mid_pin.clone(), cx);
                                                                return;
                                                            }
                                                            "msg-save" => {
                                                                view.toggle_save_action(mid_save.clone(), cx);
                                                                return;
                                                            }
                                                            "msg-edit" => {
                                                                view.editing_message_id = Some(mid_edit.clone());
                                                                view.edit_message_input.update(cx, |s, cx| s.set_value(edit_body.clone(), window, cx));
                                                            }
                                                            "msg-report" => {
                                                                view.active_modal = WorkspaceModal::ReportModal(rep_target.clone());
                                                            }
                                                            "msg-copy" => {
                                                                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(copy_link.clone()));
                                                                view.set_message("Message link copied to clipboard.", false, cx);
                                                            }
                                                            "msg-del" => {
                                                                view.delete_message_action(mid_del.clone(), cx);
                                                                return;
                                                            }
                                                            _ => {}
                                                        }
                                                        cx.notify();
                                                    }))
                                                    .child(label)
                                            })),
                                    ),
                            )
                            .when(!msg.body.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p(px(if has_code_block { 10. } else { 0. }))
                                        .rounded(px(if has_code_block { 7. } else { 0. }))
                                        .when(has_code_block, |b| b.bg(rgb(p.input_bg)).border_1().border_color(rgb(p.input_border)))
                                        .child(render_markdown_body(&msg.body, p)),
                                )
                            })
                            .when_some(extracted_link, |el, url| {
                                el.child(
                                    div()
                                        .p(px(8.))
                                        .rounded(px(7.))
                                        .bg(rgb(p.input_bg))
                                        .border_l_2()
                                        .border_color(rgb(0x22d3ee))
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(p.fs(10.5))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(0x22d3ee))
                                                .child("LINK PREVIEW"),
                                        )
                                        .child(
                                            div()
                                                .text_size(p.fs(11.5))
                                                .text_color(rgb(p.text_primary))
                                                .child(url),
                                        ),
                                )
                            })
                            .when(!msg.attachments.is_empty(), |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .children(msg.attachments.iter().enumerate().map(|(ai, att)| {
                                            let preview = self.attachment_preview_cache.get(&att.id).cloned();
                                            let att_dl = att.clone();
                                            div()
                                                .p(px(8.))
                                                .rounded(px(8.))
                                                .bg(rgb(p.input_bg))
                                                .border_1()
                                                .border_color(rgb(p.card_border))
                                                .flex()
                                                .flex_col()
                                                .gap(px(6.))
                                                .when_some(preview, |c, image| {
                                                    c.child(
                                                        img(image)
                                                            .w(px(220.))
                                                            .h(px(130.))
                                                            .rounded(px(6.))
                                                            .object_fit(ObjectFit::Cover),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(8.))
                                                        .child(svg_icon(IconName::File, 13., p.accent_secondary))
                                                        .child(
                                                            div()
                                                                .text_size(p.fs(11.5))
                                                                .text_color(rgb(p.text_primary))
                                                                .child(att.filename.clone()),
                                                        )
                                                        .child(secondary_btn(
                                                            ("dl-att", idx * 32 + ai),
                                                            "Download",
                                                            p,
                                                            cx.listener(move |view, _, _, cx| {
                                                                view.download_attachment_to_disk(att_dl.clone(), cx);
                                                            }),
                                                        )),
                                                )
                                        })),
                                )
                            })
                            .when_some(msg.poll.clone(), |el, poll| {
                                let total_votes: u32 = poll.options.iter().map(|o| o.votes).sum();
                                el.child(
                                    div()
                                        .p(px(10.))
                                        .rounded(px(8.))
                                        .bg(rgb(p.input_bg))
                                        .border_1()
                                        .border_color(rgb(p.card_border))
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .text_size(p.fs(12.5))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(p.text_primary))
                                                .child(format!("📊 {} ({total_votes} votes)", poll.question)),
                                        )
                                        .children(poll.options.into_iter().enumerate().map(|(oi, opt)| {
                                            let voted_here = poll.voted_option == Some(oi);
                                            let pct = if total_votes == 0 {
                                                0
                                            } else {
                                                (opt.votes * 100) / total_votes
                                            };
                                            let mid = msg_id_for_poll.clone();
                                            div()
                                                .id(("poll-opt", idx * 16 + oi))
                                                .px(px(10.))
                                                .py(px(6.))
                                                .rounded(px(6.))
                                                .cursor_pointer()
                                                .bg(rgb(if voted_here { p.sidebar_active } else { p.card_bg }))
                                                .border_1()
                                                .border_color(rgb(if voted_here { p.accent_secondary } else { p.card_border }))
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .on_click(cx.listener(move |view, _, _, cx| {
                                                    view.vote_poll_action(mid.clone(), oi, cx);
                                                }))
                                                .child(
                                                    div()
                                                        .text_size(p.fs(12.))
                                                        .text_color(rgb(p.text_primary))
                                                        .child(opt.label),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(p.fs(11.5))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(p.accent_secondary))
                                                        .child(format!("{} ({pct}%)", opt.votes)),
                                                )
                                        })),
                                )
                            })
                            .when(!msg.reactions.is_empty() || !msg.thread_replies.is_empty(), |el| {
                                el.child(
                                    div()
                                        .pt(px(2.))
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(6.))
                                        .children(msg.reactions.iter().enumerate().map(|(ri, r)| {
                                            let mid_r = msg.id.clone();
                                            let em = r.emoji.clone();
                                            div()
                                                .id(("react-pill", idx * 32 + ri))
                                                .px(px(8.))
                                                .py(px(3.))
                                                .rounded_full()
                                                .cursor_pointer()
                                                .bg(rgb(if r.me { p.sidebar_active } else { p.input_bg }))
                                                .border_1()
                                                .border_color(rgb(if r.me { p.accent_secondary } else { p.card_border }))
                                                .text_size(p.fs(11.5))
                                                .text_color(rgb(p.text_primary))
                                                .on_click(cx.listener(move |view, _, _, cx| {
                                                    view.toggle_reaction_action(mid_r.clone(), em.clone(), cx);
                                                }))
                                                .child(format!("{} {}", r.emoji, r.count))
                                        }))
                                        .when(!msg.thread_replies.is_empty(), |t_el| {
                                            let mid_th = msg.id.clone();
                                            let count = msg.thread_replies.len();
                                            t_el.child(
                                                div()
                                                    .id(("open-thread-pill", idx))
                                                    .px(px(8.))
                                                    .py(px(3.))
                                                    .rounded_full()
                                                    .cursor_pointer()
                                                    .bg(rgb(p.input_bg))
                                                    .text_size(p.fs(11.))
                                                    .text_color(rgb(p.accent_secondary))
                                                    .on_click(cx.listener(move |view, _, _, cx| {
                                                        view.active_modal = WorkspaceModal::ThreadView(mid_th.clone());
                                                        cx.notify();
                                                    }))
                                                    .child(format!("💬 {count} replies in thread")),
                                            )
                                        }),
                                )
                            })
                            .when(show_emoji_picker, |el| {
                                el.child(
                                    div()
                                        .p(px(6.))
                                        .rounded(px(8.))
                                        .bg(rgb(p.input_bg))
                                        .border_1()
                                        .border_color(rgb(p.accent_secondary))
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .children(QUICK_EMOJIS.iter().enumerate().map(|(ei, em)| {
                                            let mid_e = msg.id.clone();
                                            let em_owned = (*em).to_owned();
                                            div()
                                                .id(("pick-em", idx * 16 + ei))
                                                .px(px(7.))
                                                .py(px(3.))
                                                .rounded(px(6.))
                                                .cursor_pointer()
                                                .hover(|s| s.bg(rgba(0xffffff1a)))
                                                .on_click(cx.listener(move |view, _, _, cx| {
                                                    view.toggle_reaction_action(mid_e.clone(), em_owned.clone(), cx);
                                                }))
                                                .child(*em)
                                        })),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }

    fn render_voice_room(&mut self, room_name: &str, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let speaking_self = self.mic_rms > 0.035 && !self.mic_muted && !self.deafened;
        let my_name = self.current_display_name(cx);
        let my_handle = format!("@{}", self.current_username(cx));
        let peers = self.voice_participants.clone();

        div()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(svg_icon(IconName::Volume2, 18., p.status_green))
                            .child(
                                div()
                                    .text_size(p.fs(18.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(format!("Voice Stage · {room_name}")),
                            ),
                    )
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(4.))
                            .rounded_full()
                            .bg(rgb(0x1e3836))
                            .text_size(p.fs(11.5))
                            .text_color(rgb(p.status_green))
                            .child("Connected · WebRTC STUN Ready"),
                    ),
            )
            .when(self.voice_screenshare_on, |el| {
                el.child(
                    card(p)
                        .child(
                            div()
                                .h(px(150.))
                                .rounded(px(8.))
                                .bg(rgb(p.input_bg))
                                .border_1()
                                .border_color(rgb(0x22d3ee))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_size(p.fs(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(0x22d3ee))
                                        .child("Screen & Window Share Active"),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_muted))
                                        .child("Sharing Vicinity Desktop Window to room participants"),
                                ),
                        ),
                )
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_wrap()
                    .gap(px(14.))
                    .child(
                        card(p)
                            .w(px(260.))
                            .border_color(rgb(if speaking_self { p.status_green } else { p.card_border }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(p.fs(13.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.text_primary))
                                            .child(format!("{my_name} (You)")),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.))
                                            .text_color(rgb(if self.mic_muted { p.status_red } else if speaking_self { p.status_green } else { p.text_muted }))
                                            .child(if self.mic_muted { "Muted" } else if speaking_self { "Speaking" } else { "Ready" }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(11.5))
                                    .text_color(rgb(p.text_muted))
                                    .child(format!(
                                        "{my_handle} · Cam: {} · PTT: {}",
                                        if self.voice_camera_on { "On" } else { "Off" },
                                        if self.voice.push_to_talk { "On" } else { "VAD" }
                                    )),
                            ),
                    )
                    .children(peers.into_iter().enumerate().map(|(i, peer)| {
                        card(p)
                            .w(px(260.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(p.fs(13.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.text_primary))
                                            .child(peer.name),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.))
                                            .text_color(rgb(p.text_muted))
                                            .child(format!("Vol {}%", peer.volume_pct as u32)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(secondary_btn(
                                        ("peer-vol-down", i),
                                        "- Vol",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(pt) = view.voice_participants.get_mut(i) {
                                                pt.volume_pct = (pt.volume_pct - 10.).max(0.);
                                            }
                                            cx.notify();
                                        }),
                                    ))
                                    .child(secondary_btn(
                                        ("peer-vol-up", i),
                                        "+ Vol",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(pt) = view.voice_participants.get_mut(i) {
                                                pt.volume_pct = (pt.volume_pct + 10.).min(100.);
                                            }
                                            cx.notify();
                                        }),
                                    )),
                            )
                    })),
            )
            .child(
                card(p).child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(secondary_btn(
                            "voice-mute-toggle",
                            if self.mic_muted { "Unmute Mic" } else { "Mute Mic" },
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.mic_muted = !view.mic_muted;
                                cx.notify();
                            }),
                        ))
                        .child(secondary_btn(
                            "voice-deafen-toggle",
                            if self.deafened { "Undeafen" } else { "Deafen" },
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.deafened = !view.deafened;
                                cx.notify();
                            }),
                        ))
                        .child(secondary_btn(
                            "voice-cam-toggle",
                            if self.voice_camera_on { "Camera Off" } else { "Camera On" },
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.voice_camera_on = !view.voice_camera_on;
                                cx.notify();
                            }),
                        ))
                        .child(secondary_btn(
                            "voice-screen-toggle",
                            if self.voice_screenshare_on { "Stop Screen Share" } else { "Share Screen" },
                            p,
                            cx.listener(|view, _, _, cx| {
                                view.voice_screenshare_on = !view.voice_screenshare_on;
                                cx.notify();
                            }),
                        ))
                        .child(danger_btn(
                            "voice-leave-btn",
                            "Disconnect Voice",
                            p,
                            cx.listener(|view, _, window, cx| {
                                view.active_voice_channel_id = None;
                                view.voice_camera_on = false;
                                view.voice_screenshare_on = false;
                                if let Some(text_ch) = view.channels.iter().find(|c| c.kind != ChannelKind::Voice).cloned() {
                                    view.select_channel(text_ch, window, cx);
                                }
                                cx.notify();
                            }),
                        )),
                ),
            )
            .into_any_element()
    }

    fn render_home_dms_workspace(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let active_tid = self
            .active_dm_thread_id
            .clone()
            .or_else(|| self.dm_threads.first().map(|t| t.id.clone()));

        let sidebar_items = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .id("dm-friends-home-btn")
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(rgb(if active_tid.is_none() { p.sidebar_active } else { 0x00000000 }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.sidebar_hover)))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.active_dm_thread_id = None;
                        cx.notify();
                    }))
                    .child(svg_icon(IconName::User, 14., p.accent_secondary))
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.sidebar_text))
                            .child("Friends Directory"),
                    ),
            )
            .child(
                div()
                    .px(px(8.))
                    .pt(px(8.))
                    .text_size(p.fs(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.sidebar_text_muted))
                    .child("DIRECT MESSAGES"),
            )
            .children(self.dm_threads.iter().enumerate().map(|(i, th)| {
                let is_sel = active_tid.as_deref() == Some(th.id.as_str());
                let tid = th.id.clone();
                div()
                    .id(("dm-thread-nav", i))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(is_sel, |el| el.bg(rgb(p.sidebar_active)))
                    .when(!is_sel, |el| el.hover(move |s| s.bg(rgb(p.sidebar_hover))))
                    .flex()
                    .items_center()
                    .justify_between()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.active_dm_thread_id = Some(tid.clone());
                        if let Some(t) = view.dm_threads.iter_mut().find(|t| t.id == tid) {
                            t.unread_count = 0;
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(if is_sel { p.sidebar_text } else { p.sidebar_text_muted }))
                            .child(format!(
                                "{} {}",
                                if th.is_group { "👥" } else { "@" },
                                th.title
                            )),
                    )
                    .when(th.unread_count > 0, |el| {
                        el.child(
                            div()
                                .px(px(5.))
                                .rounded_full()
                                .bg(rgb(p.accent_primary))
                                .text_size(p.fs(10.))
                                .text_color(rgb(0xffffff))
                                .child(th.unread_count.to_string()),
                        )
                    })
            }))
            .child(
                div()
                    .mt_auto()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .px(px(8.))
                            .py(px(6.))
                            .rounded(px(8.))
                            .bg(rgb(p.input_bg))
                            .child(Input::new(&self.group_dm_title_input).appearance(false).bordered(false).w_full()),
                    )
                    .child(primary_btn(
                        "create-group-dm-btn",
                        "+ New Group DM",
                        false,
                        p,
                        cx.listener(|view, _, window, cx| view.create_group_dm_action(window, cx)),
                    )),
            )
            .into_any_element();

        let active_thread = active_tid
            .as_ref()
            .and_then(|id| self.dm_threads.iter().find(|t| &t.id == id))
            .cloned();

        let center = if let Some(th) = active_thread {
            self.render_dm_conversation(th, p, cx)
        } else {
            self.render_friends_directory(p, cx)
        };

        let accepted_count = self.friends.iter().filter(|f| f.status == "accepted").count();
        let pending_count = self.friends.iter().filter(|f| f.status == "pending").count();
        let summary = RightSummary {
            title: "Friends & DMs",
            rows: vec![
                ("Friends", accepted_count.to_string(), p.status_green),
                ("Pending", pending_count.to_string(), p.status_amber),
                ("DM Threads", self.dm_threads.len().to_string(), p.text_primary),
                ("Status", "Synced".into(), p.status_green),
            ],
        };

        self.render_app_shell("Home & DMs", sidebar_items, center, summary, p, cx)
            .into_any_element()
    }

    fn render_dm_conversation(&mut self, th: DmThread, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let q = self.search_query.read(cx).value().trim().to_lowercase();
        let msgs: Vec<_> = th
            .messages
            .into_iter()
            .filter(|m| q.is_empty() || m.body.to_lowercase().contains(&q))
            .collect();

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(24.))
                    .py(px(14.))
                    .border_b_1()
                    .border_color(rgb(p.divider))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(p.fs(16.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child(format!(
                                "{}  ({} members)",
                                th.title,
                                th.members.len().max(2)
                            )),
                    )
                    .child(secondary_btn(
                        "dm-back-friends",
                        "Friends Directory",
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.active_dm_thread_id = None;
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .id("dm-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .children(msgs.into_iter().map(|m| {
                        card(p)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(p.fs(13.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.text_primary))
                                            .child(format!("{} · {}", m.author_name, m.time)),
                                    )
                                    .when(self.privacy.read_receipts, |el| {
                                        el.child(
                                            div()
                                                .text_size(p.fs(10.5))
                                                .text_color(rgb(p.status_green))
                                                .child("✓✓ Read"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .text_color(rgb(p.text_secondary))
                                    .child(m.body),
                            )
                    })),
            )
            .child(
                div()
                    .px(px(24.))
                    .py(px(14.))
                    .border_t_1()
                    .border_color(rgb(p.divider))
                    .child(
                        div()
                            .h(px(42.))
                            .px(px(12.))
                            .rounded(px(9.))
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .child(Input::new(&self.dm_input).appearance(false).bordered(false).w_full()),
                            )
                            .child(primary_btn(
                                "send-dm-btn",
                                "Send DM",
                                false,
                                p,
                                cx.listener(|view, _, window, cx| view.send_dm_action(window, cx)),
                            )),
                    ),
            )
            .into_any_element()
    }

    fn render_friends_directory(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let filter = self.friends_filter;
        let visible_friends: Vec<_> = self
            .friends
            .iter()
            .filter(|f| match filter {
                FriendsFilter::All => f.status == "accepted",
                FriendsFilter::Pending => f.status == "pending",
                FriendsFilter::Blocked => f.status == "blocked",
                FriendsFilter::AddFriend => false,
            })
            .cloned()
            .collect();

        div()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children([
                        (FriendsFilter::All, "All Friends"),
                        (FriendsFilter::Pending, "Pending"),
                        (FriendsFilter::Blocked, "Blocked"),
                        (FriendsFilter::AddFriend, "Add Friend"),
                    ].into_iter().enumerate().map(|(i, (f, label))| {
                        let active = filter == f;
                        div()
                            .id(("fr-tab", i))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(7.))
                            .cursor_pointer()
                            .bg(rgb(if active { p.accent_primary } else { p.card_bg }))
                            .border_1()
                            .border_color(rgb(if active { p.accent_secondary } else { p.card_border }))
                            .text_size(p.fs(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xffffff))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.friends_filter = f;
                                cx.notify();
                            }))
                            .child(label)
                    })),
            )
            .when(filter == FriendsFilter::AddFriend, |el| {
                el.child(
                    card(p)
                        .child(
                            div()
                                .text_size(p.fs(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.text_primary))
                                .child("Send a Friend Request"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex_1()
                                        .px(px(10.))
                                        .py(px(7.))
                                        .rounded(px(7.))
                                        .bg(rgb(p.input_bg))
                                        .border_1()
                                        .border_color(rgb(p.input_border))
                                        .child(Input::new(&self.friend_email_input).appearance(false).bordered(false).w_full()),
                                )
                                .child(primary_btn(
                                    "send-friend-req-btn",
                                    "Send Request",
                                    false,
                                    p,
                                    cx.listener(|view, _, window, cx| view.request_friend_action(window, cx)),
                                )),
                        ),
                )
            })
            .children(visible_friends.into_iter().enumerate().map(|(i, f)| {
                let fid_msg = f.id.clone();
                let fid_acc = f.id.clone();
                let fid_blk = f.id.clone();
                let fid_rem = f.id.clone();
                let fname = f.name.clone();
                let fhandle = f.handle.clone();
                card(p).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(p.fs(13.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.text_primary))
                                        .child(format!("{} ({})", f.name, f.handle)),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .text_color(rgb(p.text_muted))
                                        .child(format!("{} · {}", f.email, f.status)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .when(f.status == "accepted", |b| {
                                    b.child(primary_btn(
                                        ("msg-friend", i),
                                        "Message",
                                        false,
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(existing) = view.dm_threads.iter().find(|t| t.title == fname).map(|t| t.id.clone()) {
                                                view.active_dm_thread_id = Some(existing);
                                            } else {
                                                let tid = format!("dm-{fid_msg}");
                                                view.dm_threads.push(DmThread {
                                                    id: tid.clone(),
                                                    title: fname.clone(),
                                                    is_group: false,
                                                    members: vec![fhandle.clone()],
                                                    unread_count: 0,
                                                    messages: vec![],
                                                });
                                                view.active_dm_thread_id = Some(tid);
                                            }
                                            view.persist_workspace();
                                            cx.notify();
                                        }),
                                    ))
                                })
                                .when(f.status == "pending", |b| {
                                    b.child(primary_btn(
                                        ("acc-friend", i),
                                        "Accept",
                                        false,
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            view.friend_status_action(fid_acc.clone(), "accept", cx)
                                        }),
                                    ))
                                })
                                .when(f.status != "blocked", |b| {
                                    b.child(secondary_btn(
                                        ("blk-friend", i),
                                        "Block",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            view.friend_status_action(fid_blk.clone(), "block", cx)
                                        }),
                                    ))
                                })
                                .child(danger_btn(
                                    ("rem-friend", i),
                                    "Remove",
                                    p,
                                    cx.listener(move |view, _, _, cx| {
                                        view.friend_status_action(fid_rem.clone(), "remove", cx)
                                    }),
                                )),
                        ),
                )
            }))
            .into_any_element()
    }
}

fn server_menu_row(
    id: &'static str,
    label: &'static str,
    danger: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .px(px(9.))
        .py(px(7.))
        .rounded(px(5.))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(if danger { 0x422134 } else { p.sidebar_hover })))
        .text_size(p.fs(12.))
        .text_color(rgb(if danger { p.status_red } else { p.text_primary }))
        .on_click(on_click)
        .child(label)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MdKind {
    Plain,
    Bold,
    Italic,
    Code,
    Mention,
    Channel,
    Link,
}

fn markdown_runs(body: &str) -> Vec<(String, MdKind)> {
    let mut runs: Vec<(String, MdKind)> = Vec::new();
    let mut plain = String::new();
    let mut rest = body;

    fn flush(plain: &mut String, runs: &mut Vec<(String, MdKind)>) {
        if !plain.is_empty() {
            runs.push((std::mem::take(plain), MdKind::Plain));
        }
    }

    while let Some(ch) = rest.chars().next() {
        if rest.starts_with("```") {
            if let Some(end) = rest[3..].find("```") {
                flush(&mut plain, &mut runs);
                runs.push((
                    rest[3..3 + end].trim_matches('\n').to_owned(),
                    MdKind::Code,
                ));
                rest = &rest[3 + end + 3..];
                continue;
            }
        }
        if rest.starts_with("**") {
            if let Some(end) = rest[2..].find("**") {
                flush(&mut plain, &mut runs);
                runs.push((rest[2..2 + end].to_owned(), MdKind::Bold));
                rest = &rest[2 + end + 2..];
                continue;
            }
        }
        if rest.starts_with('*') {
            if let Some(end) = rest[1..].find('*') {
                if end > 0 {
                    flush(&mut plain, &mut runs);
                    runs.push((rest[1..1 + end].to_owned(), MdKind::Italic));
                    rest = &rest[1 + end + 1..];
                    continue;
                }
            }
        }
        if rest.starts_with('`') {
            if let Some(end) = rest[1..].find('`') {
                if end > 0 {
                    flush(&mut plain, &mut runs);
                    runs.push((rest[1..1 + end].to_owned(), MdKind::Code));
                    rest = &rest[1 + end + 1..];
                    continue;
                }
            }
        }
        if ch == '@'
            || (ch == '#'
                && rest[1..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphanumeric()))
        {
            let is_mention = ch == '@';
            let mut len = ch.len_utf8();
            for c in rest[len..].chars() {
                if c.is_alphanumeric() || matches!(c, '_' | '-' | '.') {
                    len += c.len_utf8();
                } else {
                    break;
                }
            }
            if len > ch.len_utf8() {
                flush(&mut plain, &mut runs);
                runs.push((
                    rest[..len].to_owned(),
                    if is_mention {
                        MdKind::Mention
                    } else {
                        MdKind::Channel
                    },
                ));
                rest = &rest[len..];
                continue;
            }
        }
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            flush(&mut plain, &mut runs);
            runs.push((rest[..end].to_owned(), MdKind::Link));
            rest = &rest[end..];
            continue;
        }
        plain.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    flush(&mut plain, &mut runs);
    if runs.is_empty() {
        runs.push((String::new(), MdKind::Plain));
    }
    runs
}

fn render_markdown_body(body: &str, p: Palette) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(2.))
        .children(markdown_runs(body).into_iter().map(|(text, kind)| {
            let base = div().text_size(p.fs(12.5));
            match kind {
                MdKind::Plain => base
                    .text_color(rgb(p.text_secondary))
                    .child(text)
                    .into_any_element(),
                MdKind::Bold => base
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.text_primary))
                    .child(text)
                    .into_any_element(),
                MdKind::Italic => base
                    .italic()
                    .text_color(rgb(p.text_secondary))
                    .child(text)
                    .into_any_element(),
                MdKind::Code => base
                    .px(px(4.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(rgb(p.input_bg))
                    .text_color(rgb(0x22d3ee))
                    .child(text)
                    .into_any_element(),
                MdKind::Mention => base
                    .px(px(3.))
                    .rounded(px(3.))
                    .bg(rgb(p.sidebar_active))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.accent_secondary))
                    .child(text)
                    .into_any_element(),
                MdKind::Channel => base
                    .text_color(rgb(0x22d3ee))
                    .child(text)
                    .into_any_element(),
                MdKind::Link => base
                    .text_color(rgb(0x22d3ee))
                    .underline()
                    .child(text)
                    .into_any_element(),
            }
        }))
}
