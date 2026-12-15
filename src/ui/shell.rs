use crate::ui::components::{audio_waveform, hex_avatar, stat_row, svg_icon, traffic_lights};
use crate::ui::models::{PresenceStatus, RightPanelMode, WorkspaceModal};
use crate::ui::theme::Palette;
use crate::ui::{
    AuthView, SettingsTab, SpaceRailItem, figma_explore, figma_logo_add, figma_logo_top,
    figma_mic_hex, figma_orb1, figma_orb2, figma_orb3, figma_selected_effects, figma_selected_pill,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{input::Input, scroll::ScrollableElement as _};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

pub struct RightSummary {
    pub title: &'static str,
    pub rows: Vec<(&'static str, String, u32)>,
}

impl AuthView {
    pub fn render_app_shell(
        &mut self,
        sidebar_title: &str,
        sidebar_content: AnyElement,
        center_content: AnyElement,
        right_summary: RightSummary,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let display_name = self.current_display_name(cx);
        let username = self.current_username(cx);
        let avatar_img = self.active_avatar();
        let community_count = self.communities.len() as f32;
        let pocket_extra = if community_count > 0. {
            community_count * 44. + 38.
        } else {
            0.
        };

        // Exact Figma curved dock pocket on the 76px rail (`Bar` path)
        let curved_rail_pocket = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let x0 = bounds.origin.x;
                let y0 = bounds.origin.y;
                let w = bounds.size.width;
                let h = bounds.size.height;

                let x_seam = x0 + w - px(1.);
                let x_edge = x0 + px(11.);
                let top_start = y0 + px(36.);
                let pocket_top = y0 + px(124.);
                let pocket_bot = px((y0.as_f32() + 414. + pocket_extra)
                    .min(y0.as_f32() + h.as_f32() - 118.));
                let bot_end =
                    px((pocket_bot.as_f32() + 94.).min(y0.as_f32() + h.as_f32() - 18.));

                let mut fill = PathBuilder::fill();
                fill.move_to(point(x_seam, y0));
                fill.line_to(point(x0 + w, y0));
                fill.line_to(point(x0 + w, y0 + h));
                fill.line_to(point(x_seam, y0 + h));
                fill.line_to(point(x_seam, bot_end));
                fill.cubic_bezier_to(
                    point(x_seam - px(18.), bot_end - px(35.)),
                    point(x_seam, bot_end - px(14.)),
                    point(x_seam - px(6.), bot_end - px(27.)),
                );
                fill.line_to(point(x_edge + px(18.), pocket_bot + px(35.)));
                fill.cubic_bezier_to(
                    point(x_edge, pocket_bot),
                    point(x_edge + px(7.), pocket_bot + px(27.)),
                    point(x_edge, pocket_bot + px(14.)),
                );
                fill.line_to(point(x_edge, pocket_top));
                fill.cubic_bezier_to(
                    point(x_edge + px(18.), pocket_top - px(35.)),
                    point(x_edge, pocket_top - px(14.)),
                    point(x_edge + px(7.), pocket_top - px(27.)),
                );
                fill.line_to(point(x_seam - px(18.), top_start + px(35.)));
                fill.cubic_bezier_to(
                    point(x_seam, top_start),
                    point(x_seam - px(6.), top_start + px(27.)),
                    point(x_seam, top_start + px(14.)),
                );
                fill.close();

                if let Ok(path) = fill.build() {
                    window.paint_path(path, rgba(0x383a57a8));
                }

                // Subtle 1px highlight edge along the curved border (#FFFFFF @ 25%)
                let mut stroke = PathBuilder::stroke(px(1.));
                stroke.move_to(point(x_seam, y0));
                stroke.line_to(point(x_seam, top_start));
                stroke.cubic_bezier_to(
                    point(x_seam - px(18.), top_start + px(35.)),
                    point(x_seam, top_start + px(14.)),
                    point(x_seam - px(6.), top_start + px(27.)),
                );
                stroke.line_to(point(x_edge + px(18.), pocket_top - px(35.)));
                stroke.cubic_bezier_to(
                    point(x_edge, pocket_top),
                    point(x_edge + px(7.), pocket_top - px(27.)),
                    point(x_edge, pocket_top - px(14.)),
                );
                stroke.line_to(point(x_edge, pocket_bot));
                stroke.cubic_bezier_to(
                    point(x_edge + px(18.), pocket_bot + px(35.)),
                    point(x_edge, pocket_bot + px(14.)),
                    point(x_edge + px(7.), pocket_bot + px(27.)),
                );
                stroke.line_to(point(x_seam - px(18.), bot_end - px(35.)));
                stroke.cubic_bezier_to(
                    point(x_seam, bot_end),
                    point(x_seam - px(6.), bot_end - px(27.)),
                    point(x_seam, bot_end - px(14.)),
                );
                stroke.line_to(point(x_seam, y0 + h));

                if let Ok(path) = stroke.build() {
                    window.paint_path(path, rgba(0xffffff40));
                }
            },
        )
        .size_full()
        .absolute()
        .inset_0();

        let active_home = !self.settings_open && self.active_space == SpaceRailItem::Home;
        let active_comm = !self.settings_open && self.active_space == SpaceRailItem::Communities;
        let active_media = !self.settings_open && self.active_space == SpaceRailItem::Media;
        let active_settings = self.settings_open;

        // Calculate exact Y of active orb for the under-pocket glow (`Selected effets`)
        let active_idx: Option<f32> = if active_home {
            Some(0.)
        } else if active_comm {
            Some(1.)
        } else if active_media {
            Some(2.)
        } else if active_settings {
            Some(3.)
        } else {
            None
        };

        let rail = div()
            .w(px(76.))
            .h_full()
            .relative()
            .bg(linear_gradient(
                180.,
                linear_color_stop(rgb(0x7c6cb0), 0.),
                linear_color_stop(rgb(0x9b8ccb), 1.),
            ))
            .when_some(active_idx, |el, idx| {
                // Soft purple-cyan glow painted BEHIND the translucent dark pocket just like Figma
                let orb_top = 132. + idx * 62.;
                el.child(
                    img(figma_selected_effects())
                        .w(px(72.))
                        .h(px(72.))
                        .object_fit(ObjectFit::Contain)
                        .absolute()
                        .left(px(5.))
                        .top(px(orb_top - 16.)),
                )
            })
            .child(curved_rail_pocket)
            .child(
                div()
                    .size_full()
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .left(px(12.))
                            .top(px(12.))
                            .child(traffic_lights()),
                    )
                    .child(
                        div()
                            .id("rail-brand")
                            .absolute()
                            .left(px(19.))
                            .top(px(32.))
                            .w(px(38.))
                            .h(px(44.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.settings_open = false;
                                view.active_space = SpaceRailItem::Home;
                                view.open_dropdown = None;
                                cx.notify();
                            }))
                            .child(
                                img(figma_logo_top())
                                    .w(px(38.))
                                    .h(px(44.))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(132.))
                            .bottom(px(6.))
                            .left_0()
                            .w_full()
                            .overflow_y_scrollbar()
                            .flex()
                            .flex_col()
                            .gap(px(22.))
                            .child(self.rail_image_orb(
                                "rail-home",
                                figma_orb1(),
                                active_home,
                                cx.listener(|view, _, _, cx| {
                                    view.settings_open = false;
                                    view.active_space = SpaceRailItem::Home;
                                    view.open_dropdown = None;
                                    cx.notify();
                                }),
                            ))
                            .child(self.rail_image_orb(
                                "rail-communities",
                                figma_orb2(),
                                active_comm,
                                cx.listener(|view, _, window, cx| {
                                    view.settings_open = false;
                                    view.active_space = SpaceRailItem::Communities;
                                    view.open_dropdown = None;
                                    if let Some(first_id) = view.communities.first().map(|c| c.id.clone()) {
                                        view.select_community(first_id, window, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            ))
                            .child(self.rail_image_orb(
                                "rail-media",
                                figma_orb3(),
                                active_media,
                                cx.listener(|view, _, window, cx| {
                                    view.settings_open = false;
                                    let second_id = view
                                        .communities
                                        .get(1)
                                        .or_else(|| view.communities.first())
                                        .map(|c| c.id.clone());
                                    if let Some(cid) = second_id {
                                        view.select_community(cid, window, cx);
                                    }
                                    view.active_space = SpaceRailItem::Media;
                                    view.open_dropdown = None;
                                    cx.notify();
                                }),
                            ))
                            .child(self.rail_image_orb(
                                "rail-settings",
                                figma_explore(),
                                active_settings,
                                cx.listener(|view, _, _, cx| {
                                    view.settings_open = true;
                                    view.active_space = SpaceRailItem::Settings;
                                    view.open_dropdown = None;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(40.))
                                    .pl(px(23.))
                                    .flex()
                                    .items_center()
                                    .child(
                                        div()
                                            .id("rail-add")
                                            .w(px(40.))
                                            .h(px(40.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.opacity(0.88))
                                            .on_click(cx.listener(|view, _, _, cx| {
                                                view.settings_open = false;
                                                view.active_modal = WorkspaceModal::CreateOrJoinCommunity;
                                                cx.notify();
                                            }))
                                            .child(
                                                img(figma_logo_add())
                                                    .w(px(40.))
                                                    .h(px(40.))
                                                    .object_fit(ObjectFit::Contain),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(8.))
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .children(self.communities.iter().enumerate().map(
                                        |(i, comm)| {
                                            let cid = comm.id.clone();
                                            let active = self.active_community_id == comm.id
                                                && !self.settings_open
                                                && self.active_space == SpaceRailItem::Communities;
                                            let initial = comm
                                                .name
                                                .chars()
                                                .next()
                                                .unwrap_or('V')
                                                .to_uppercase()
                                                .to_string();
                                            div()
                                                .w_full()
                                                .h(px(38.))
                                                .pl(px(22.))
                                                .relative()
                                                .flex()
                                                .items_center()
                                                .when(active, |el| {
                                                    el.child(
                                                        div()
                                                            .w(px(4.))
                                                            .h(px(26.))
                                                            .rounded_full()
                                                            .bg(rgb(0xffffff))
                                                            .absolute()
                                                            .left(px(4.)),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .id(("rail-community", i))
                                                        .w(px(32.))
                                                        .h(px(32.))
                                                        .rounded_full()
                                                        .bg(rgb(comm.icon_color))
                                                        .border_1()
                                                        .border_color(rgb(if active {
                                                            0xffffff
                                                        } else {
                                                            0xffffff30
                                                        }))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .hover(|s| s.opacity(0.9))
                                                        .on_click(cx.listener(
                                                            move |view, _, window, cx| {
                                                                view.settings_open = false;
                                                                view.active_space =
                                                                    SpaceRailItem::Communities;
                                                                view.open_dropdown = None;
                                                                view.select_community(
                                                                    cid.clone(),
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_size(px(12.))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(0xffffff))
                                                                .child(initial),
                                                        ),
                                                )
                                        },
                                    )),
                            ),
                    ),
            );

        let nav_sidebar = div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgba(0x2c2f4880))
            .child(
                div()
                    .id("sidebar-drag-header")
                    .h(px(44.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgba(0xffffff1a))
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        div()
                            .text_size(p.fs(16.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(sidebar_title.to_owned()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(px(14.))
                    .py(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(sidebar_content),
            );

        let presence_status = self
            .user
            .as_ref()
            .map(|u| PresenceStatus::from_api(&u.presence))
            .unwrap_or(PresenceStatus::Online);
        let status_msg = self
            .user
            .as_ref()
            .map(|u| u.status_message.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| presence_status.label().into());
        let unread_inbox = self.notifications_inbox.iter().filter(|n| !n.read).count();

        let user_footer = div()
            .w_full()
            .h(px(58.))
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(0x1d203e))
            .border_r_1()
            .border_color(rgba(0xffffff1a))
            .child(
                div()
                    .id("footer-profile")
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .min_w_0()
                    .cursor_pointer()
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.active_modal = WorkspaceModal::PresencePicker;
                        view.open_dropdown = None;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .relative()
                            .child(hex_avatar(24., avatar_img.clone(), p))
                            .child(
                                div()
                                    .w(px(8.))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(rgb(presence_status.dot_color()))
                                    .border_1()
                                    .border_color(rgb(0x1d203e))
                                    .absolute()
                                    .right(px(-2.))
                                    .bottom(px(-1.)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(p.fs(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .truncate()
                                    .child(username.clone()),
                            )
                            .child(
                                div()
                                    .text_size(p.fs(10.))
                                    .text_color(rgb(0x9ea1c4))
                                    .truncate()
                                    .child(status_msg),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .pr(px(4.))
                    .child(
                        div()
                            .id("footer-mic")
                            .w(px(30.))
                            .h(px(32.))
                            .relative()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.88))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.mic_muted = !view.mic_muted;
                                cx.notify();
                            }))
                            .child(
                                img(figma_mic_hex())
                                    .w(px(29.))
                                    .h(px(32.))
                                    .object_fit(ObjectFit::Contain)
                                    .absolute()
                                    .inset_0(),
                            )
                            .child(svg_icon(
                                if self.mic_muted {
                                    IconName::MicOff
                                } else {
                                    IconName::Mic
                                },
                                14.,
                                if self.mic_muted { 0xf0758c } else { 0xd0cee8 },
                            )),
                    )
                    .child(
                        div()
                            .id("footer-deafen")
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff14)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.deafened = !view.deafened;
                                cx.notify();
                            }))
                            .child(svg_icon(
                                if self.deafened {
                                    IconName::HeadphoneOff
                                } else {
                                    IconName::Headphones
                                },
                                15.,
                                if self.deafened { 0xf0758c } else { 0xa9abc8 },
                            )),
                    )
                    .child(
                        div()
                            .id("footer-voice-settings")
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff14)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.settings_open = true;
                                view.active_settings_tab = SettingsTab::VoiceAndAudio;
                                view.open_dropdown = None;
                                cx.notify();
                            }))
                            .child(svg_icon(IconName::UserPlus, 15., 0xa9abc8)),
                    ),
            );

        // Rich purple-lavender glass underlay behind the left 300px Side Menu
        let voice_room_name = self
            .active_voice_channel_id
            .as_ref()
            .and_then(|id| self.channels.iter().find(|c| &c.id == id))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Voice Room".into());

        let left_column = div()
            .w(px(300.))
            .h_full()
            .flex_shrink_0()
            .relative()
            .bg(linear_gradient(
                155.,
                linear_color_stop(rgb(0x6d5da2), 0.),
                linear_color_stop(rgb(0x8879b4), 1.),
            ))
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().flex().child(rail).child(nav_sidebar))
            .when(self.active_voice_channel_id.is_some(), |el| {
                el.child(
                    div()
                        .w_full()
                        .px(px(12.))
                        .py(px(8.))
                        .bg(rgb(0x183326))
                        .border_t_1()
                        .border_color(rgba(0x3fd8a240))
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .min_w_0()
                                .child(
                                    div()
                                        .w(px(7.))
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(rgb(p.status_green)),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(11.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.status_green))
                                        .child("Voice Connected"),
                                )
                                .child(
                                    div()
                                        .text_size(p.fs(10.5))
                                        .text_color(rgb(p.sidebar_text_muted))
                                        .truncate()
                                        .child(format!("· {voice_room_name}")),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(self.voice_dock_button(
                                    "voice-cam",
                                    if self.voice_camera_on {
                                        IconName::Video
                                    } else {
                                        IconName::VideoOff
                                    },
                                    self.voice_camera_on,
                                    p,
                                    cx.listener(|view, _, _, cx| {
                                        view.voice_camera_on = !view.voice_camera_on;
                                        cx.notify();
                                    }),
                                ))
                                .child(self.voice_dock_button(
                                    "voice-screen",
                                    if self.voice_screenshare_on {
                                        IconName::Monitor
                                    } else {
                                        IconName::MonitorOff
                                    },
                                    self.voice_screenshare_on,
                                    p,
                                    cx.listener(|view, _, _, cx| {
                                        view.voice_screenshare_on = !view.voice_screenshare_on;
                                        cx.notify();
                                    }),
                                ))
                                .child(self.voice_dock_button(
                                    "voice-disconnect",
                                    IconName::PhoneOff,
                                    false,
                                    p,
                                    cx.listener(|view, _, _, cx| {
                                        view.active_voice_channel_id = None;
                                        view.voice_participants.clear();
                                        view.voice_screenshare_on = false;
                                        view.voice_camera_on = false;
                                        view.set_message("Disconnected from voice.", false, cx);
                                        view.persist_workspace();
                                        cx.notify();
                                    }),
                                )),
                        ),
                )
            })
            .child(audio_waveform(self.mic_muted, self.deafened, &self.mic_levels, p))
            .child(user_footer);

        let top_bar = div()
            .w_full()
            .h(px(44.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .bg(rgb(p.topbar_bg))
            .border_b_1()
            .border_color(rgb(p.topbar_border))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(20.))
                    .child(
                        div()
                            .id("top-drag-left")
                            .flex_1()
                            .h_full()
                            .window_control_area(WindowControlArea::Drag),
                    )
                    .child(
                        div()
                            .w(px(380.))
                            .max_w_full()
                            .h(px(26.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .bg(rgb(p.input_bg))
                            .border_1()
                            .border_color(rgb(p.input_border))
                            .rounded(px(5.))
                            .child(svg_icon(IconName::Search, 13., p.text_muted))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.text_primary))
                                    .child(
                                        Input::new(&self.search_query)
                                            .appearance(false)
                                            .bordered(false)
                                            .w_full(),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("top-drag-right")
                            .flex_1()
                            .h_full()
                            .window_control_area(WindowControlArea::Drag),
                    ),
            )
            .child(
                div()
                    .w(px(240.))
                    .h_full()
                    .border_l_1()
                    .border_color(rgb(p.right_panel_border))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.top_utility_icon(
                        "top-members",
                        IconName::Users,
                        self.right_panel_mode == RightPanelMode::MemberList,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.right_panel_mode =
                                if view.right_panel_mode == RightPanelMode::MemberList {
                                    RightPanelMode::ProfileSummary
                                } else {
                                    RightPanelMode::MemberList
                                };
                            cx.notify();
                        }),
                    ))
                    .child(self.top_utility_icon(
                        "top-inbox",
                        IconName::Inbox,
                        unread_inbox > 0,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.active_modal = WorkspaceModal::InboxDrawer;
                            cx.notify();
                        }),
                    ))
                    .child(self.top_utility_icon(
                        "top-bell",
                        IconName::Bell,
                        self.settings_open && self.active_settings_tab == SettingsTab::Notifications,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.settings_open = true;
                            view.active_settings_tab = SettingsTab::Notifications;
                            view.open_dropdown = None;
                            cx.notify();
                        }),
                    ))
                    .child(self.top_utility_icon(
                        "top-chat",
                        IconName::MessageCircle,
                        !self.settings_open && self.active_space == SpaceRailItem::Home,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.settings_open = false;
                            view.active_space = SpaceRailItem::Home;
                            view.open_dropdown = None;
                            cx.notify();
                        }),
                    ))
                    .child(self.top_utility_icon(
                        "top-settings",
                        IconName::Settings,
                        self.settings_open && self.active_settings_tab != SettingsTab::Notifications,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.settings_open = true;
                            view.active_space = SpaceRailItem::Settings;
                            view.open_dropdown = None;
                            cx.notify();
                        }),
                    )),
            );

        let profile_panel = div()
            .w(px(240.))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(p.right_panel_bg))
            .border_l_1()
            .border_color(rgb(p.right_panel_border))
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .overflow_y_scrollbar()
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(4.))
                    .child(hex_avatar(64., avatar_img, p))
                    .child(
                        div()
                            .mt(px(4.))
                            .text_size(p.fs(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_primary))
                            .child(display_name),
                    )
                    .child(
                        div()
                            .text_size(p.fs(11.5))
                            .text_color(rgb(p.text_muted))
                            .child(format!("@{username}")),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(p.fs(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text_secondary))
                            .child(right_summary.title),
                    )
                    .children(
                        right_summary
                            .rows
                            .into_iter()
                            .map(|(k, v, color)| stat_row(k, &v, color, p)),
                    ),
            )
            .child(
                div()
                    .mt_auto()
                    .pt(px(8.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(p.fs(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text_secondary))
                            .child("Connected accounts"),
                    )
                    .child(self.connected_account_card(
                        "conn-ig",
                        0xd946ef,
                        0xf59e0b,
                        "IG",
                        "@aksondesign",
                        p,
                    ))
                    .child(self.connected_account_card(
                        "conn-tw",
                        0x38bdf8,
                        0x0ea5e9,
                        "X",
                        "@aksonvady",
                        p,
                    )),
            );

        let right_panel = if self.right_panel_mode == RightPanelMode::MemberList
            && self.active_space != SpaceRailItem::Home
        {
            self.render_member_panel(p, cx).into_any_element()
        } else {
            profile_panel.into_any_element()
        };

        let modal_layer = self.render_active_modal(p, cx);

        div()
            .size_full()
            .relative()
            .flex()
            .bg(rgb(p.canvas_bg))
            .child(left_column)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(top_bar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .flex()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .bg(rgb(p.canvas_bg))
                                    .child(center_content),
                            )
                            .child(right_panel),
                    ),
            )
            .when_some(modal_layer, |el, modal| el.child(modal))
    }

    fn render_member_panel(&mut self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let cid = self.active_community_id.clone();
        let comm = self.communities.iter().find(|c| c.id == cid).cloned();
        let self_id = self.user.as_ref().map(|u| u.id.clone()).unwrap_or_default();

        let mut members: Vec<(String, String, PresenceStatus, Vec<String>)> = Vec::new();
        if let Some(c) = &comm {
            for m in &c.members {
                if m.banned {
                    continue;
                }
                members.push((
                    m.user_id.clone(),
                    m.display_name.clone(),
                    m.presence,
                    m.role_ids.clone(),
                ));
            }
        }
        if let Some(user) = &self.user {
            if !members.iter().any(|m| m.0 == user.id) {
                members.push((
                    user.id.clone(),
                    self.current_display_name(cx),
                    PresenceStatus::from_api(&user.presence),
                    vec![],
                ));
            }
        }
        let chan_ids: Vec<String> = self
            .channels
            .iter()
            .filter(|c| c.community_id == cid)
            .map(|c| c.id.clone())
            .collect();
        for msg in &self.rich_messages {
            if chan_ids.contains(&msg.channel_id) && !members.iter().any(|m| m.1 == msg.author) {
                members.push((
                    msg.author.clone(),
                    msg.author.clone(),
                    PresenceStatus::Online,
                    vec![],
                ));
            }
        }
        for vp in &self.voice_participants {
            if !members.iter().any(|m| m.1 == vp.name) {
                members.push((
                    vp.handle.clone(),
                    vp.name.clone(),
                    PresenceStatus::Online,
                    vec![],
                ));
            }
        }

        let roles = comm
            .as_ref()
            .map(|c| {
                let mut r = c.roles.clone();
                r.sort_by_key(|role| role.position);
                r
            })
            .unwrap_or_default();

        let mut sections: Vec<(String, u32, Vec<(String, String, PresenceStatus)>)> = Vec::new();
        let mut assigned: Vec<String> = Vec::new();
        for role in &roles {
            let rows: Vec<(String, String, PresenceStatus)> = members
                .iter()
                .filter(|m| !assigned.contains(&m.0) && m.3.contains(&role.id))
                .map(|m| (m.0.clone(), m.1.clone(), m.2))
                .collect();
            if rows.is_empty() {
                continue;
            }
            for row in &rows {
                assigned.push(row.0.clone());
            }
            sections.push((role.name.to_uppercase(), role.color, rows));
        }

        let mut online_rows = Vec::new();
        let mut offline_rows = Vec::new();
        for m in &members {
            if assigned.contains(&m.0) {
                continue;
            }
            let row = (m.0.clone(), m.1.clone(), m.2);
            if m.2 == PresenceStatus::Invisible {
                offline_rows.push(row);
            } else {
                online_rows.push(row);
            }
        }
        if !online_rows.is_empty() {
            sections.push(("ONLINE".into(), p.status_green, online_rows));
        }
        if !offline_rows.is_empty() {
            sections.push(("OFFLINE".into(), p.text_muted, offline_rows));
        }

        let total = members.len();

        div()
            .w(px(240.))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(p.right_panel_bg))
            .border_l_1()
            .border_color(rgb(p.right_panel_border))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .overflow_y_scrollbar()
            .child(
                div()
                    .w_full()
                    .pb(px(6.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(p.fs(11.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.text_secondary))
                            .child("MEMBERS"),
                    )
                    .child(
                        div()
                            .px(px(6.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(rgb(p.card_bg))
                            .text_size(p.fs(10.))
                            .text_color(rgb(p.text_muted))
                            .child(total.to_string()),
                    ),
            )
            .children(sections.into_iter().enumerate().map(|(si, (title, color, rows))| {
                let count = rows.len();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .mt(px(6.))
                            .px(px(4.))
                            .py(px(2.))
                            .text_size(p.fs(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(color))
                            .child(format!("{title} — {count}")),
                    )
                    .children(rows.into_iter().enumerate().map(|(mi, (uid, name, presence))| {
                        let uid_click = uid.clone();
                        let is_self_row = uid == self_id;
                        let initial = name
                            .chars()
                            .next()
                            .unwrap_or('V')
                            .to_uppercase()
                            .to_string();
                        div()
                            .id(("member-row", si * 64 + mi))
                            .w_full()
                            .px(px(4.))
                            .py(px(3.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(p.sidebar_hover)))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.active_modal =
                                    WorkspaceModal::MemberProfile(uid_click.clone());
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        div()
                                            .w(px(22.))
                                            .h(px(22.))
                                            .rounded_full()
                                            .bg(rgb(color))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(9.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(if color == p.text_muted {
                                                0xffffff
                                            } else {
                                                0x1a1b2e
                                            }))
                                            .child(initial),
                                    )
                                    .child(
                                        div()
                                            .w(px(8.))
                                            .h(px(8.))
                                            .rounded_full()
                                            .bg(rgb(presence.dot_color()))
                                            .border_1()
                                            .border_color(rgb(p.right_panel_bg))
                                            .absolute()
                                            .right(px(-1.))
                                            .bottom(px(-1.)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(p.fs(12.))
                                    .text_color(rgb(p.text_primary))
                                    .truncate()
                                    .child(name),
                            )
                            .when(is_self_row, |el| {
                                el.child(
                                    div()
                                        .text_size(p.fs(8.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.accent_secondary))
                                        .child("YOU"),
                                )
                            })
                    }))
            }))
    }

    fn rail_image_orb(
        &self,
        id: &'static str,
        image: std::sync::Arc<Image>,
        active: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        div()
            .w_full()
            .h(px(40.))
            .pl(px(23.))
            .relative()
            .flex()
            .items_center()
            .when(active, |el| {
                el.child(
                    img(figma_selected_pill())
                        .w(px(8.))
                        .h(px(37.))
                        .object_fit(ObjectFit::Contain)
                        .absolute()
                        .left(px(7.))
                        .top(px(1.5)),
                )
            })
            .child(
                div()
                    .id(id)
                    .w(px(40.))
                    .h(px(40.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.92))
                    .on_click(on_click)
                    .child(
                        img(image)
                            .w(px(40.))
                            .h(px(40.))
                            .object_fit(ObjectFit::Contain),
                    ),
            )
    }

    fn voice_dock_button(
        &self,
        id: &'static str,
        icon: IconName,
        active: bool,
        p: Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(28.))
            .h(px(24.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(rgb(if active { 0x2c5a45 } else { 0x1d203e }))
            .border_1()
            .border_color(rgba(0x3fd8a240))
            .hover(|s| s.opacity(0.88))
            .on_click(on_click)
            .child(svg_icon(
                icon,
                13.,
                if active { p.status_green } else { 0xa9abc8 },
            ))
    }

    fn top_utility_icon(
        &self,
        id: &'static str,
        icon: IconName,
        active: bool,
        p: Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(28.))
            .h(px(28.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(if active {
                p.btn_secondary_bg
            } else {
                p.topbar_bg
            }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.btn_secondary_bg)))
            .on_click(on_click)
            .child(svg_icon(
                icon,
                15.,
                if active { p.text_primary } else { p.text_secondary },
            ))
    }

    fn connected_account_card(
        &self,
        id: &'static str,
        badge_a: u32,
        badge_b: u32,
        glyph: &'static str,
        handle: &'static str,
        p: Palette,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .w_full()
            .px(px(11.))
            .py(px(9.))
            .flex()
            .items_center()
            .gap(px(10.))
            .bg(rgb(p.stat_row_bg))
            .border_1()
            .border_color(rgb(p.stat_row_border))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(move |s| s.border_color(rgb(p.accent_primary)))
            .child(
                div()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(badge_a), 0.),
                        linear_color_stop(rgb(badge_b), 1.),
                    ))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(glyph),
            )
            .child(
                div()
                    .text_size(p.fs(12.))
                    .text_color(rgb(p.text_primary))
                    .child(handle),
            )
    }
}
