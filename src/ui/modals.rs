use crate::ui::components::{
    card, danger_btn, divider, labeled_input, primary_btn, secondary_btn, svg_icon, toggle_row,
};
use crate::ui::models::{
    ChannelKind, CommunitySettingsTab, PresenceStatus, WorkspaceModal,
};
use crate::ui::theme::Palette;
use crate::ui::AuthView;
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

impl AuthView {
    pub fn render_active_modal(&mut self, p: Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = self.active_modal.clone();
        if modal == WorkspaceModal::None {
            return None;
        }

        let title = match &modal {
            WorkspaceModal::None => return None,
            WorkspaceModal::CreateOrJoinCommunity => "Communities & Discovery",
            WorkspaceModal::CommunitySettings(_) => "Community Settings & Moderation",
            WorkspaceModal::CreateChannel => "Create Channel",
            WorkspaceModal::EditChannel(_) => "Channel Settings",
            WorkspaceModal::CreatePoll => "Create Community Poll",
            WorkspaceModal::ThreadView(_) => "Thread Discussion",
            WorkspaceModal::InboxDrawer => "Notification Inbox",
            WorkspaceModal::PinnedAndSaved => "Pinned & Saved Messages",
            WorkspaceModal::PresencePicker => "Presence & Custom Status",
            WorkspaceModal::ReportModal(_) => "Report Content to Moderators",
            WorkspaceModal::ShortcutsHelp => "Keyboard Shortcuts & Search Syntax",
        };

        let body: AnyElement = match modal {
            WorkspaceModal::None => return None,
            WorkspaceModal::CreateOrJoinCommunity => self.modal_communities(p, cx),
            WorkspaceModal::CommunitySettings(tab) => self.modal_community_settings(tab, p, cx),
            WorkspaceModal::CreateChannel => self.modal_channel_form(None, p, cx),
            WorkspaceModal::EditChannel(id) => self.modal_channel_form(Some(id), p, cx),
            WorkspaceModal::CreatePoll => self.modal_poll(p, cx),
            WorkspaceModal::ThreadView(msg_id) => self.modal_thread(msg_id, p, cx),
            WorkspaceModal::InboxDrawer => self.modal_inbox(p, cx),
            WorkspaceModal::PinnedAndSaved => self.modal_pinned_saved(p, cx),
            WorkspaceModal::PresencePicker => self.modal_presence(p, cx),
            WorkspaceModal::ReportModal(target) => self.modal_report(target, p, cx),
            WorkspaceModal::ShortcutsHelp => self.modal_shortcuts(p),
        };

        Some(
            div()
                .id("modal-backdrop")
                .absolute()
                .inset_0()
                .bg(rgba(0x090b16c8))
                .flex()
                .items_center()
                .justify_center()
                .p(px(24.))
                .child(
                    div()
                        .id("modal-card")
                        .w(px(640.))
                        .max_w_full()
                        .max_h(px(660.))
                        .bg(rgb(p.canvas_bg))
                        .border_1()
                        .border_color(rgb(p.card_border))
                        .rounded(px(14.))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .px(px(20.))
                                .py(px(14.))
                                .border_b_1()
                                .border_color(rgb(p.divider))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(p.fs(15.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.text_primary))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .id("close-modal-x")
                                        .w(px(28.))
                                        .h(px(28.))
                                        .rounded(px(6.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(rgba(0xffffff18)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.active_modal = WorkspaceModal::None;
                                            cx.notify();
                                        }))
                                        .child(svg_icon(IconName::Close, 15., p.text_secondary)),
                                ),
                        )
                        .child(
                            div()
                                .id("modal-scroll-body")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scrollbar()
                                .p(px(20.))
                                .flex()
                                .flex_col()
                                .gap(px(14.))
                                .child(body),
                        ),
                )
                .into_any_element(),
        )
    }

    fn modal_communities(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                card(p)
                    .child(
                        div()
                            .text_size(p.fs(13.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child("Create a new community"),
                    )
                    .child(labeled_input("Community name", &self.new_comm_name, false, false, p))
                    .child(labeled_input("Description", &self.new_comm_desc, false, false, p))
                    .child(
                        div().pt(px(4.)).child(primary_btn(
                            "create-comm-btn",
                            "Create Community",
                            false,
                            p,
                            cx.listener(|view, _, window, cx| view.create_community_action(window, cx)),
                        )),
                    ),
            )
            .child(
                card(p)
                    .child(
                        div()
                            .text_size(p.fs(13.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child("Join via Invite Code"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(10.))
                            .child(div().flex_1().child(labeled_input(
                                "Invite Code",
                                &self.join_invite_input,
                                false,
                                false,
                                p,
                            )))
                            .child(primary_btn(
                                "join-invite-btn",
                                "Join",
                                false,
                                p,
                                cx.listener(|view, _, window, cx| {
                                    view.join_community_by_invite_action(window, cx)
                                }),
                            )),
                    ),
            )
            .child(
                card(p)
                    .child(
                        div()
                            .text_size(p.fs(13.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child("Discover & Switch Communities"),
                    )
                    .children(self.communities.iter().enumerate().map(|(i, comm)| {
                        let cid = comm.id.clone();
                        let joined = comm.joined;
                        div()
                            .w_full()
                            .py(px(8.))
                            .border_t_1()
                            .border_color(rgb(p.divider))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .child(
                                        div()
                                            .w(px(32.))
                                            .h(px(32.))
                                            .rounded(px(8.))
                                            .bg(rgb(comm.icon_color))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_color(rgb(0xffffff))
                                            .font_weight(FontWeight::BOLD)
                                            .child(
                                                comm.name
                                                    .chars()
                                                    .next()
                                                    .unwrap_or('V')
                                                    .to_uppercase()
                                                    .to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_size(p.fs(13.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(comm.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(p.fs(11.))
                                                    .text_color(rgb(p.text_muted))
                                                    .child(comm.description.clone()),
                                            ),
                                    ),
                            )
                            .child(secondary_btn(
                                ("discover-open-comm", i),
                                if joined { "Open" } else { "Join" },
                                p,
                                cx.listener(move |view, _, window, cx| {
                                    if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid) {
                                        c.joined = true;
                                    }
                                    view.select_community(cid.clone(), window, cx);
                                }),
                            ))
                    })),
            )
            .into_any_element()
    }

    fn modal_community_settings(
        &mut self,
        tab: CommunitySettingsTab,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cid = self.active_community_id.clone();
        let comm = self
            .communities
            .iter()
            .find(|c| c.id == cid)
            .cloned();

        let tabs_bar = div()
            .w_full()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .children(CommunitySettingsTab::ALL.into_iter().enumerate().map(|(i, t)| {
                let active = t == tab;
                div()
                    .id(("comm-set-tab", i))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .bg(rgb(if active { p.accent_primary } else { p.card_bg }))
                    .border_1()
                    .border_color(rgb(if active { p.accent_secondary } else { p.card_border }))
                    .text_size(p.fs(11.5))
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(rgb(if active { 0xffffff } else { p.text_secondary }))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.active_modal = WorkspaceModal::CommunitySettings(t);
                        cx.notify();
                    }))
                    .child(t.label())
            }));

        let tab_body: AnyElement = match tab {
            CommunitySettingsTab::Overview => div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(labeled_input("Community name", &self.comm_edit_name, false, false, p))
                .child(labeled_input("Description", &self.comm_edit_desc, false, true, p))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(secondary_btn(
                            "comm-mute-toggle",
                            if self.muted_communities.contains(&cid) {
                                "Unmute Notifications"
                            } else {
                                "Mute Community"
                            },
                            p,
                            cx.listener(move |view, _, _, cx| {
                                if !view.muted_communities.remove(&cid) {
                                    view.muted_communities.insert(cid.clone());
                                }
                                view.persist_workspace();
                                cx.notify();
                            }),
                        ))
                        .child(primary_btn(
                            "save-comm-overview",
                            "Save Community",
                            false,
                            p,
                            cx.listener(|view, _, _, cx| view.save_community_settings_action(cx)),
                        )),
                )
                .into_any_element(),

            CommunitySettingsTab::Roles => {
                let roles = comm.as_ref().map(|c| c.roles.clone()).unwrap_or_default();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(8.))
                            .child(div().flex_1().child(labeled_input(
                                "New Role Name",
                                &self.new_role_name,
                                false,
                                false,
                                p,
                            )))
                            .child(primary_btn(
                                "create-role-btn",
                                "Add Role",
                                false,
                                p,
                                cx.listener(|view, _, window, cx| view.create_role_action(window, cx)),
                            )),
                    )
                    .children(roles.into_iter().enumerate().map(|(i, role)| {
                        let rid = role.id.clone();
                        let rid_del = role.id.clone();
                        let cid_m = cid.clone();
                        let cid_d = cid.clone();
                        div()
                            .w_full()
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(div().w(px(10.)).h(px(10.)).rounded_full().bg(rgb(role.color)))
                                    .child(
                                        div()
                                            .text_size(p.fs(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text_primary))
                                            .child(role.name),
                                    )
                                    .child(
                                        div()
                                            .text_size(p.fs(11.))
                                            .text_color(rgb(p.text_muted))
                                            .child(if role.administrator {
                                                "Administrator"
                                            } else if role.moderate_members {
                                                "Moderator"
                                            } else {
                                                "Member"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.))
                                    .child(secondary_btn(
                                        ("toggle-role-admin", i),
                                        if role.administrator { "Revoke Admin" } else { "Make Admin" },
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid_m) {
                                                if let Some(r) = c.roles.iter_mut().find(|r| r.id == rid) {
                                                    r.administrator = !r.administrator;
                                                }
                                            }
                                            view.persist_workspace();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(danger_btn(
                                        ("delete-role", i),
                                        "Delete",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid_d) {
                                                c.roles.retain(|r| r.id != rid_del);
                                            }
                                            view.persist_workspace();
                                            cx.notify();
                                        }),
                                    )),
                            )
                    }))
                    .into_any_element()
            }

            CommunitySettingsTab::Members => {
                let members = comm.as_ref().map(|c| c.members.clone()).unwrap_or_default();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(members.into_iter().enumerate().map(|(i, m)| {
                        let uid = m.user_id.clone();
                        let uid2 = m.user_id.clone();
                        let cid1 = cid.clone();
                        let cid2 = cid.clone();
                        let banned = m.banned;
                        div()
                            .w_full()
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(rgb(p.card_bg))
                            .border_1()
                            .border_color(rgb(p.card_border))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(m.presence.dot_color())))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_size(p.fs(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.text_primary))
                                                    .child(format!("{} (@{})", m.display_name, m.username)),
                                            )
                                            .when(banned || m.timed_out_until > 0, |el| {
                                                el.child(
                                                    div()
                                                        .text_size(p.fs(10.5))
                                                        .text_color(rgb(p.status_red))
                                                        .child(if banned { "Banned" } else { "Timed out" }),
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.))
                                    .child(secondary_btn(
                                        ("timeout-member", i),
                                        "Timeout 5m",
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid1) {
                                                if let Some(mem) = c.members.iter_mut().find(|x| x.user_id == uid) {
                                                    mem.timed_out_until = 300;
                                                }
                                            }
                                            view.record_local_audit("member.timeout", &uid);
                                            view.persist_workspace();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(danger_btn(
                                        ("ban-member", i),
                                        if banned { "Unban" } else { "Ban" },
                                        p,
                                        cx.listener(move |view, _, _, cx| {
                                            if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid2) {
                                                if let Some(mem) = c.members.iter_mut().find(|x| x.user_id == uid2) {
                                                    mem.banned = !mem.banned;
                                                }
                                            }
                                            view.record_local_audit("member.ban_toggle", &uid2);
                                            view.persist_workspace();
                                            cx.notify();
                                        }),
                                    )),
                            )
                    }))
                    .into_any_element()
            }

            CommunitySettingsTab::Moderation => {
                let block_links = comm.as_ref().is_some_and(|c| c.block_links);
                let level = comm
                    .as_ref()
                    .map(|c| c.verification_level.clone())
                    .unwrap_or_else(|| "low".into());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(labeled_input(
                        "AutoMod Blocked Words (comma separated)",
                        &self.comm_blocked_words,
                        false,
                        false,
                        p,
                    ))
                    .child(toggle_row(
                        "automod-links",
                        "Block external http/https links",
                        "Prevent unverified members from posting clickable URLs",
                        block_links,
                        p,
                        cx.listener(move |view, _, _, cx| {
                            if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid) {
                                c.block_links = !c.block_links;
                            }
                            view.persist_workspace();
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .text_color(rgb(p.text_primary))
                                    .child(format!("Verification Level: {}", level.to_uppercase())),
                            )
                            .child(secondary_btn(
                                "cycle-verif-lvl",
                                "Cycle Level",
                                p,
                                cx.listener(|view, _, _, cx| {
                                    let cid = view.active_community_id.clone();
                                    if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid) {
                                        c.verification_level = match c.verification_level.as_str() {
                                            "low" => "medium".into(),
                                            "medium" => "high".into(),
                                            _ => "low".into(),
                                        };
                                    }
                                    view.persist_workspace();
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(primary_btn(
                        "save-automod-btn",
                        "Save AutoMod Rules",
                        false,
                        p,
                        cx.listener(|view, _, _, cx| view.save_community_settings_action(cx)),
                    ))
                    .into_any_element()
            }

            CommunitySettingsTab::Invites => {
                let code = comm
                    .as_ref()
                    .map(|c| c.invite_code.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "VIC-VICTUS".into());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        card(p)
                            .child(
                                div()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.text_muted))
                                    .child("Active Community Invite Code:"),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(22.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.accent_secondary))
                                    .child(code.clone()),
                            )
                            .child(primary_btn(
                                "regen-invite-btn",
                                "Generate Fresh Code",
                                false,
                                p,
                                cx.listener(move |view, _, _, cx| {
                                    let code = format!(
                                        "VIC-{}",
                                        (std::time::SystemTime::now()
                                            .duration_since(std::time::UNIX_EPOCH)
                                            .map(|d| d.as_secs())
                                            .unwrap_or(1000)
                                            % 9000)
                                            + 1000
                                    );
                                    if let Some(c) = view.communities.iter_mut().find(|c| c.id == cid) {
                                        c.invite_code = code.clone();
                                    }
                                    view.record_local_audit("invite.create", &code);
                                    view.persist_workspace();
                                    cx.notify();
                                }),
                            )),
                    )
                    .into_any_element()
            }

            CommunitySettingsTab::AuditLog => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(self.audit_logs.iter().take(25).map(|entry| {
                    div()
                        .w_full()
                        .p(px(10.))
                        .rounded(px(8.))
                        .bg(rgb(p.card_bg))
                        .border_1()
                        .border_color(rgb(p.card_border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(p.fs(12.))
                                .text_color(rgb(p.text_primary))
                                .child(format!("@{} · {} → {}", entry.actor, entry.action, entry.target)),
                        )
                        .child(
                            div()
                                .text_size(p.fs(10.5))
                                .text_color(rgb(p.text_muted))
                                .child(entry.created_at.clone()),
                        )
                }))
                .into_any_element(),

            CommunitySettingsTab::Reports => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .when(self.reports.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(p.text_muted))
                            .child("No moderation reports filed in this community."),
                    )
                })
                .children(self.reports.iter().enumerate().map(|(i, rep)| {
                    let rid = rep.id.clone();
                    div()
                        .w_full()
                        .p(px(10.))
                        .rounded(px(8.))
                        .bg(rgb(p.card_bg))
                        .border_1()
                        .border_color(rgb(p.card_border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(p.fs(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text_primary))
                                        .child(format!("{} [{}]", rep.target, rep.status)),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(11.))
                                        .text_color(rgb(p.text_muted))
                                        .child(rep.reason.clone()),
                                ),
                        )
                        .child(secondary_btn(
                            ("resolve-rep", i),
                            "Resolve",
                            p,
                            cx.listener(move |view, _, _, cx| {
                                if let Some(r) = view.reports.iter_mut().find(|r| r.id == rid) {
                                    r.status = "resolved".into();
                                }
                                view.persist_workspace();
                                cx.notify();
                            }),
                        ))
                }))
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(tabs_bar)
            .child(divider(p))
            .child(tab_body)
            .into_any_element()
    }

    fn modal_channel_form(
        &mut self,
        editing_id: Option<String>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_edit = editing_id.is_some();
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(labeled_input("Channel name", &self.new_channel_name, false, false, p))
            .child(labeled_input("Category (e.g. TEXT CHANNELS)", &self.new_channel_cat, false, false, p))
            .child(labeled_input("Topic", &self.new_channel_topic, false, false, p))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children([ChannelKind::Text, ChannelKind::Announcement, ChannelKind::Voice].into_iter().enumerate().map(|(i, k)| {
                        let active = self.new_channel_kind == k;
                        div()
                            .id(("chan-kind-opt", i))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(7.))
                            .cursor_pointer()
                            .bg(rgb(if active { p.accent_primary } else { p.card_bg }))
                            .border_1()
                            .border_color(rgb(if active { p.accent_secondary } else { p.card_border }))
                            .text_size(p.fs(12.))
                            .text_color(rgb(0xffffff))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.new_channel_kind = k;
                                cx.notify();
                            }))
                            .child(k.label())
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(p.text_primary))
                            .child(format!("Slow mode: {}s", self.new_channel_slow_mode)),
                    )
                    .child(secondary_btn(
                        "cycle-slow-mode",
                        "Cycle (0s / 5s / 15s / 60s)",
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.new_channel_slow_mode = match view.new_channel_slow_mode {
                                0 => 5,
                                5 => 15,
                                15 => 60,
                                _ => 0,
                            };
                            cx.notify();
                        }),
                    )),
            )
            .child(toggle_row(
                "chan-private-toggle",
                "Private Channel",
                "Restrict channel access to selected roles",
                self.new_channel_private,
                p,
                cx.listener(|view, _, _, cx| {
                    view.new_channel_private = !view.new_channel_private;
                    cx.notify();
                }),
            ))
            .child(toggle_row(
                "chan-nsfw-toggle",
                "Age-Restricted / Safety Gate (NSFW)",
                "Warn visitors before entering channel",
                self.new_channel_nsfw,
                p,
                cx.listener(|view, _, _, cx| {
                    view.new_channel_nsfw = !view.new_channel_nsfw;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(6.))
                    .when_some(editing_id.clone(), |el, id_del| {
                        el.child(danger_btn(
                            "delete-channel-btn",
                            "Delete Channel",
                            p,
                            cx.listener(move |view, _, window, cx| {
                                view.channels.retain(|c| c.id != id_del);
                                view.active_modal = WorkspaceModal::None;
                                if let Some(first) = view.channels.first().cloned() {
                                    view.select_channel(first, window, cx);
                                }
                                view.persist_workspace();
                                cx.notify();
                            }),
                        ))
                    })
                    .child(primary_btn(
                        "save-channel-btn",
                        if is_edit { "Save Channel" } else { "Create Channel" },
                        false,
                        p,
                        cx.listener(move |view, _, window, cx| {
                            if let Some(edit_id) = editing_id.clone() {
                                let name = view.new_channel_name.read(cx).value().trim().to_owned();
                                let topic = view.new_channel_topic.read(cx).value().trim().to_owned();
                                if let Some(ch) = view.channels.iter_mut().find(|c| c.id == edit_id) {
                                    if !name.is_empty() {
                                        ch.name = name;
                                    }
                                    ch.topic = topic;
                                    ch.slow_mode_secs = view.new_channel_slow_mode;
                                    ch.is_private = view.new_channel_private;
                                    ch.is_nsfw = view.new_channel_nsfw;
                                }
                                view.active_modal = WorkspaceModal::None;
                                view.persist_workspace();
                                cx.notify();
                            } else {
                                view.create_channel_action(window, cx);
                            }
                        }),
                    )),
            )
            .into_any_element()
    }

    fn modal_poll(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(labeled_input("Poll Question", &self.poll_question_input, false, false, p))
            .child(labeled_input("Option 1", &self.poll_opt1_input, false, false, p))
            .child(labeled_input("Option 2", &self.poll_opt2_input, false, false, p))
            .child(labeled_input("Option 3 (optional)", &self.poll_opt3_input, false, false, p))
            .child(
                div().pt(px(4.)).child(primary_btn(
                    "launch-poll-btn",
                    "Post Poll to Channel",
                    false,
                    p,
                    cx.listener(|view, _, window, cx| view.submit_poll_action(window, cx)),
                )),
            )
            .into_any_element()
    }

    fn modal_thread(&mut self, msg_id: String, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let msg = self.rich_messages.iter().find(|m| m.id == msg_id).cloned();
        let Some(parent) = msg else {
            return div().child("Message no longer exists.").into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                card(p)
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child(format!("{} ({})", parent.author, parent.author_handle)),
                    )
                    .child(
                        div()
                            .text_size(p.fs(12.5))
                            .text_color(rgb(p.text_secondary))
                            .child(parent.body),
                    ),
            )
            .child(
                div()
                    .text_size(p.fs(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.text_muted))
                    .child(format!("{} thread replies", parent.thread_replies.len())),
            )
            .children(parent.thread_replies.into_iter().map(|r| {
                card(p)
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text_primary))
                            .child(format!("{} · {}", r.author, r.time)),
                    )
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .text_color(rgb(p.text_secondary))
                            .child(r.body),
                    )
            }))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(8.))
                    .child(div().flex_1().child(labeled_input(
                        "Reply in thread",
                        &self.thread_reply_input,
                        false,
                        false,
                        p,
                    )))
                    .child(primary_btn(
                        "send-thread-reply",
                        "Reply",
                        false,
                        p,
                        cx.listener(move |view, _, window, cx| {
                            view.submit_thread_reply_action(msg_id.clone(), window, cx)
                        }),
                    )),
            )
            .into_any_element()
    }

    fn modal_inbox(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .text_color(rgb(p.text_muted))
                            .child("Recent mentions, direct messages, and community alerts"),
                    )
                    .child(secondary_btn(
                        "mark-inbox-read",
                        "Mark all read",
                        p,
                        cx.listener(|view, _, _, cx| {
                            for n in &mut view.notifications_inbox {
                                n.read = true;
                            }
                            view.persist_workspace();
                            cx.notify();
                        }),
                    )),
            )
            .children(self.notifications_inbox.iter().enumerate().map(|(i, n)| {
                let nid = n.id.clone();
                let target_ch = n.channel_id.clone();
                let unread = !n.read;
                div()
                    .id(("inbox-row", i))
                    .p(px(12.))
                    .rounded(px(9.))
                    .bg(rgb(p.card_bg))
                    .border_1()
                    .border_color(rgb(if unread { p.accent_secondary } else { p.card_border }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, window, cx| {
                        if let Some(item) = view.notifications_inbox.iter_mut().find(|x| x.id == nid) {
                            item.read = true;
                        }
                        if let Some(cid) = target_ch.clone() {
                            if let Some(ch) = view.channels.iter().find(|c| c.id == cid).cloned() {
                                view.select_channel(ch, window, cx);
                            }
                        }
                        view.active_modal = WorkspaceModal::None;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(p.fs(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(n.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(11.))
                                    .text_color(rgb(if unread { p.accent_secondary } else { p.text_muted }))
                                    .child(n.time.clone()),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .text_size(p.fs(12.))
                            .text_color(rgb(p.text_secondary))
                            .child(n.body.clone()),
                    )
            }))
            .into_any_element()
    }

    fn modal_pinned_saved(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let items: Vec<_> = self
            .rich_messages
            .iter()
            .filter(|m| m.pinned || m.saved)
            .cloned()
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .when(items.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(p.fs(12.5))
                        .text_color(rgb(p.text_muted))
                        .child("No pinned or bookmarked messages yet."),
                )
            })
            .children(items.into_iter().enumerate().map(|(i, m)| {
                let mid = m.id.clone();
                card(p)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.text_primary))
                                    .child(format!(
                                        "{} {}",
                                        m.author,
                                        if m.pinned && m.saved {
                                            "· Pinned & Saved"
                                        } else if m.pinned {
                                            "· Pinned"
                                        } else {
                                            "· Saved"
                                        }
                                    )),
                            )
                            .child(secondary_btn(
                                ("unbookmark", i),
                                "Toggle Save",
                                p,
                                cx.listener(move |view, _, _, cx| view.toggle_save_action(mid.clone(), cx)),
                            )),
                    )
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .text_color(rgb(p.text_secondary))
                            .child(m.body),
                    )
            }))
            .into_any_element()
    }

    fn modal_presence(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let current = self
            .user
            .as_ref()
            .map(|u| PresenceStatus::from_api(&u.presence))
            .unwrap_or(PresenceStatus::Online);

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(labeled_input(
                "Custom Status Message",
                &self.status_message_input,
                false,
                false,
                p,
            ))
            .children(PresenceStatus::ALL.into_iter().enumerate().map(|(i, st)| {
                let active = current == st;
                div()
                    .id(("pres-opt", i))
                    .p(px(12.))
                    .rounded(px(9.))
                    .bg(rgb(if active { p.sidebar_active } else { p.card_bg }))
                    .border_1()
                    .border_color(rgb(if active { p.accent_secondary } else { p.card_border }))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.update_presence_status(st, window, cx);
                    }))
                    .child(div().w(px(10.)).h(px(10.)).rounded_full().bg(rgb(st.dot_color())))
                    .child(
                        div()
                            .text_size(p.fs(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text_primary))
                            .child(st.label()),
                    )
            }))
            .into_any_element()
    }

    fn modal_report(&mut self, target: String, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(p.fs(12.5))
                    .text_color(rgb(p.text_secondary))
                    .child(format!("Reporting: {target}")),
            )
            .child(labeled_input("Reason / Details", &self.report_reason_input, false, true, p))
            .child(danger_btn(
                "submit-report-btn",
                "Submit Moderation Report",
                p,
                cx.listener(move |view, _, window, cx| {
                    view.submit_report_action(target.clone(), window, cx)
                }),
            ))
            .into_any_element()
    }

    fn modal_shortcuts(&self, p: Palette) -> AnyElement {
        card(p)
            .children([
                ("Ctrl + K", "Open Shortcuts & Search syntax reference"),
                ("Ctrl + ,", "Toggle Settings"),
                ("Ctrl + Shift + M", "Toggle Microphone Mute"),
                ("Ctrl + Shift + D", "Toggle Audio Deafen"),
                ("Escape", "Close any active modal / dropdown"),
                ("from:<name> in:#chan has:attachment", "Global message search filters"),
            ].into_iter().map(|(key, desc)| {
                div()
                    .w_full()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(rgb(p.divider))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .px(px(8.))
                            .py(px(3.))
                            .rounded(px(5.))
                            .bg(rgb(p.input_bg))
                            .border_1()
                            .border_color(rgb(p.input_border))
                            .text_size(p.fs(11.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.accent_secondary))
                            .child(key),
                    )
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .text_color(rgb(p.text_secondary))
                            .child(desc),
                    )
            }))
            .into_any_element()
    }
}
