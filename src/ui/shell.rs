use crate::ui::components::{audio_waveform, hex_avatar, stat_row, svg_icon};
use crate::ui::theme::Palette;
use crate::ui::{AuthView, SettingsTab, SpaceRailItem, vicinity_mark};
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
        &self,
        sidebar_title: &str,
        sidebar_content: AnyElement,
        center_content: AnyElement,
        right_summary: RightSummary,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let user = self.user.as_ref();
        let display_name = user
            .map(|u| {
                if u.display_name.trim().is_empty() {
                    "Sophie Fortune".to_owned()
                } else {
                    u.display_name.clone()
                }
            })
            .unwrap_or_else(|| "Sophie Fortune".into());
        let username = user
            .map(|u| {
                if u.username.trim().is_empty() {
                    "sophiefortune".to_owned()
                } else {
                    u.username.clone()
                }
            })
            .unwrap_or_else(|| "sophiefortune".into());

        let rail = div()
            .w(px(66.))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .py(px(14.))
            .gap(px(12.))
            .bg(linear_gradient(
                180.,
                linear_color_stop(rgb(p.rail_top), 0.),
                linear_color_stop(rgb(p.rail_bottom), 1.),
            ))
            .child(
                div()
                    .id("rail-brand")
                    .w(px(40.))
                    .h(px(40.))
                    .rounded(px(12.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(0x4f3f86))
                    .cursor_pointer()
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.settings_open = false;
                        view.active_space = SpaceRailItem::Home;
                        view.open_dropdown = None;
                        cx.notify();
                    }))
                    .child(
                        img(vicinity_mark())
                            .w(px(28.))
                            .h(px(28.))
                            .object_fit(ObjectFit::Contain)
                            .rounded(px(8.)),
                    ),
            )
            .child(div().w(px(28.)).h(px(1.)).bg(rgb(0x5d4f92)))
            .child(self.rail_orb(
                "rail-home",
                SpaceRailItem::Home,
                0x38bdf8,
                0x6366f1,
                IconName::MessageSquare,
                !self.settings_open && self.active_space == SpaceRailItem::Home,
                p,
                cx.listener(|view, _, _, cx| {
                    view.settings_open = false;
                    view.active_space = SpaceRailItem::Home;
                    view.active_channel = "general";
                    view.open_dropdown = None;
                    cx.notify();
                }),
            ))
            .child(self.rail_orb(
                "rail-communities",
                SpaceRailItem::Communities,
                0xf59e0b,
                0xef4444,
                IconName::Users,
                !self.settings_open && self.active_space == SpaceRailItem::Communities,
                p,
                cx.listener(|view, _, _, cx| {
                    view.settings_open = false;
                    view.active_space = SpaceRailItem::Communities;
                    view.active_channel = "announcements";
                    view.open_dropdown = None;
                    cx.notify();
                }),
            ))
            .child(self.rail_orb(
                "rail-media",
                SpaceRailItem::Media,
                0xa855f7,
                0xec4899,
                IconName::Sparkles,
                !self.settings_open && self.active_space == SpaceRailItem::Media,
                p,
                cx.listener(|view, _, _, cx| {
                    view.settings_open = false;
                    view.active_space = SpaceRailItem::Media;
                    view.active_channel = "development";
                    view.open_dropdown = None;
                    cx.notify();
                }),
            ))
            .child(self.rail_orb(
                "rail-settings",
                SpaceRailItem::Settings,
                0x22d3ee,
                0xc054ff,
                IconName::Compass,
                self.settings_open,
                p,
                cx.listener(|view, _, _, cx| {
                    view.settings_open = true;
                    view.active_space = SpaceRailItem::Settings;
                    view.open_dropdown = None;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .id("rail-add")
                    .w(px(36.))
                    .h(px(36.))
                    .rounded_full()
                    .bg(rgb(0x4c4276))
                    .border_1()
                    .border_color(rgb(0x635791))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x5c508b)))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.message = "Custom community spaces are managed from your workspace.".into();
                        view.message_is_error = false;
                        cx.notify();
                    }))
                    .child(svg_icon(IconName::Plus, 16., 0xffffff)),
            );

        let nav_sidebar = div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .bg(linear_gradient(
                180.,
                linear_color_stop(rgb(p.sidebar_top), 0.),
                linear_color_stop(rgb(p.sidebar_bottom), 1.),
            ))
            .child(
                div()
                    .h(px(46.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(0x74689c))
                    .child(
                        div()
                            .text_size(p.fs(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.sidebar_text))
                            .child(sidebar_title.to_owned()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(sidebar_content),
            );

        let user_footer = div()
            .w_full()
            .h(px(48.))
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(p.user_footer_bg))
            .border_t_1()
            .border_color(rgb(0x2f2a4f))
            .child(
                div()
                    .id("footer-profile")
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .min_w_0()
                    .cursor_pointer()
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.settings_open = true;
                        view.active_settings_tab = SettingsTab::MyProfile;
                        view.open_dropdown = None;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(p.accent_primary))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                img(vicinity_mark())
                                    .w(px(22.))
                                    .h(px(22.))
                                    .object_fit(ObjectFit::Cover)
                                    .rounded_full(),
                            ),
                    )
                    .child(
                        div()
                            .text_size(p.fs(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xf4f4fb))
                            .truncate()
                            .child(username.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .id("footer-mic")
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(if self.mic_muted { 0x4b2439 } else { p.user_footer_bg }))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x2e2a4d)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.mic_muted = !view.mic_muted;
                                cx.notify();
                            }))
                            .child(svg_icon(
                                if self.mic_muted { IconName::MicOff } else { IconName::Mic },
                                14.,
                                if self.mic_muted { 0xf0758c } else { 0xd0cce8 },
                            )),
                    )
                    .child(
                        div()
                            .id("footer-deafen")
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(if self.deafened { 0x4b2439 } else { p.user_footer_bg }))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x2e2a4d)))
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
                                14.,
                                if self.deafened { 0xf0758c } else { 0xd0cce8 },
                            )),
                    )
                    .child(
                        div()
                            .id("footer-voice-settings")
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x2e2a4d)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.settings_open = true;
                                view.active_settings_tab = SettingsTab::VoiceAndAudio;
                                view.open_dropdown = None;
                                cx.notify();
                            }))
                            .child(svg_icon(IconName::UserCog, 14., 0xd0cce8)),
                    ),
            );

        let left_column = div()
            .w(px(270.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().flex().child(rail).child(nav_sidebar))
            .child(audio_waveform(self.mic_muted, self.deafened, p))
            .child(user_footer);

        let top_bar = div()
            .w_full()
            .h(px(46.))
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
                            .w(px(340.))
                            .max_w_full()
                            .h(px(28.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .bg(rgb(p.input_bg))
                            .border_1()
                            .border_color(rgb(p.input_border))
                            .rounded(px(6.))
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
                        "top-inbox",
                        IconName::Inbox,
                        false,
                        p,
                        cx.listener(|view, _, _, cx| {
                            view.settings_open = false;
                            view.active_channel = "announcements";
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
                        !self.settings_open,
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

        let right_panel = div()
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
                    .child(hex_avatar(64., vicinity_mark(), p))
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

        div()
            .size_full()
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
    }

    fn rail_orb(
        &self,
        id: &'static str,
        _item: SpaceRailItem,
        color_a: u32,
        color_b: u32,
        icon: IconName,
        active: bool,
        p: Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .relative()
            .when(active, |el| {
                el.child(
                    div()
                        .absolute()
                        .left_0()
                        .w(px(4.))
                        .h(px(22.))
                        .rounded_r_full()
                        .bg(rgb(p.accent_secondary)),
                )
            })
            .child(
                div()
                    .id(id)
                    .w(px(36.))
                    .h(px(36.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(color_a), 0.),
                        linear_color_stop(rgb(color_b), 1.),
                    ))
                    .when(active, |el| {
                        el.border_2().border_color(rgb(0xffffff))
                    })
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .on_click(on_click)
                    .child(svg_icon(icon, 16., 0xffffff)),
            )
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
