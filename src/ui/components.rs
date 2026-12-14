use crate::ui::mic::WAVEFORM_BARS;
use crate::ui::theme::Palette;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon,
    input::{Input, InputState},
};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use std::sync::Arc;

pub fn svg_icon(name: IconName, size: f32, color: u32) -> impl IntoElement {
    Icon::new(name)
        .w(px(size))
        .h(px(size))
        .text_color(rgb(color))
}

pub fn card(p: Palette) -> Div {
    div()
        .w_full()
        .p(p.card_pad())
        .flex()
        .flex_col()
        .gap(p.row_gap())
        .bg(rgb(p.card_bg))
        .border_1()
        .border_color(rgb(p.card_border))
        .rounded(px(10.))
}

pub fn danger_card(p: Palette) -> Div {
    div()
        .w_full()
        .p(p.card_pad())
        .flex()
        .flex_col()
        .gap(p.row_gap())
        .bg(rgb(p.danger_card_bg))
        .border_1()
        .border_color(rgb(p.danger_card_border))
        .rounded(px(10.))
}

pub fn divider(p: Palette) -> Div {
    div().w_full().h(px(1.)).bg(rgb(p.divider))
}

pub fn card_title(title: &str, p: Palette) -> Div {
    div()
        .text_size(p.fs(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(p.text_primary))
        .child(title.to_owned())
}

pub fn labeled_input(
    label: &str,
    state: &Entity<InputState>,
    password: bool,
    tall: bool,
    p: Palette,
) -> Div {
    let input = Input::new(state).appearance(false).bordered(false).w_full();
    let input = if password { input.mask_toggle() } else { input };

    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(p.fs(11.5))
                .text_color(rgb(p.text_secondary))
                .child(label.to_owned()),
        )
        .child(
            div()
                .w_full()
                .h(px(if tall { 58. } else { 36. }))
                .px(px(12.))
                .py(px(if tall { 8. } else { 0. }))
                .flex()
                .items_center()
                .bg(rgb(p.input_bg))
                .border_1()
                .border_color(rgb(p.input_border))
                .rounded(px(7.))
                .text_size(p.fs(12.5))
                .text_color(rgb(p.text_primary))
                .child(input),
        )
}

pub fn primary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let bg = linear_gradient(
        90.,
        linear_color_stop(rgb(p.accent_primary), 0.),
        linear_color_stop(rgb(p.accent_secondary), 1.),
    );
    div()
        .id(id)
        .h(px(32.))
        .px(px(15.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(bg)
        .text_size(p.fs(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0xffffff))
        .when(!disabled, |el| el.cursor_pointer().hover(|s| s.opacity(0.92)))
        .when(disabled, |el| el.opacity(0.6))
        .on_click(move |ev, win, cx| {
            if !disabled {
                on_click(ev, win, cx);
            }
        })
        .child(label.into())
}

pub fn secondary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(rgb(p.btn_secondary_bg))
        .border_1()
        .border_color(rgb(p.btn_secondary_border))
        .text_size(p.fs(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(p.text_primary))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(p.btn_secondary_hover)))
        .on_click(on_click)
        .child(label.into())
}

pub fn danger_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(rgb(if p.is_dark { 0x492338 } else { 0xfde8ed }))
        .border_1()
        .border_color(rgb(if p.is_dark { 0x8f3a55 } else { 0xe89eb0 }))
        .text_size(p.fs(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(p.status_red))
        .cursor_pointer()
        .hover(move |s| s.opacity(0.9))
        .on_click(on_click)
        .child(label.into())
}

pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    p: Palette,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let track = div()
        .id(id)
        .w(px(40.))
        .h(px(22.))
        .rounded_full()
        .flex()
        .items_center()
        .px(px(3.))
        .cursor_pointer()
        .on_click(on_toggle);

    let track = if checked {
        track
            .justify_end()
            .bg(linear_gradient(
                90.,
                linear_color_stop(rgb(p.accent_primary), 0.),
                linear_color_stop(rgb(p.accent_secondary), 1.),
            ))
    } else {
        track.justify_start().bg(rgb(p.switch_off_bg))
    };

    track.child(div().w(px(16.)).h(px(16.)).rounded_full().bg(rgb(0xffffff)))
}

pub fn toggle_row(
    id: impl Into<ElementId>,
    title: &str,
    subtitle: &str,
    checked: bool,
    p: Palette,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(p.fs(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text_primary))
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_size(p.fs(11.5))
                        .text_color(rgb(p.text_muted))
                        .child(subtitle.to_owned()),
                ),
        )
        .child(toggle_switch(id, checked, p, on_toggle))
}

pub fn dropdown_select(
    id: &'static str,
    label: &str,
    value: &str,
    options: &[&'static str],
    is_open: bool,
    p: Palette,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_select: impl Fn(&'static str, &mut Window, &mut App) + Clone + 'static,
) -> Div {
    let mut wrapper = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.));

    if !label.is_empty() {
        wrapper = wrapper.child(
            div()
                .text_size(p.fs(11.5))
                .text_color(rgb(p.text_secondary))
                .child(label.to_owned()),
        );
    }

    let trigger = div()
        .id(id)
        .w_full()
        .h(px(36.))
        .px(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .bg(rgb(p.input_bg))
        .border_1()
        .border_color(rgb(if is_open { p.accent_primary } else { p.input_border }))
        .rounded(px(7.))
        .cursor_pointer()
        .on_click(on_toggle)
        .child(
            div()
                .text_size(p.fs(12.5))
                .text_color(rgb(p.text_primary))
                .child(value.to_owned()),
        )
        .child(svg_icon(
            if is_open {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            },
            14.,
            p.text_secondary,
        ));

    wrapper = wrapper.child(trigger);

    if is_open {
        let menu = div()
            .w_full()
            .mt(px(2.))
            .p(px(4.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .bg(rgb(p.input_bg))
            .border_1()
            .border_color(rgb(p.accent_primary))
            .rounded(px(7.))
            .children(options.iter().enumerate().map(|(idx, &opt)| {
                let selected = opt == value;
                let on_select = on_select.clone();
                div()
                    .id((id, idx))
                    .w_full()
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .bg(rgb(if selected {
                        p.btn_secondary_bg
                    } else {
                        p.input_bg
                    }))
                    .text_size(p.fs(12.))
                    .text_color(rgb(if selected {
                        p.text_primary
                    } else {
                        p.text_secondary
                    }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.btn_secondary_bg)))
                    .on_click(move |_, win, cx| on_select(opt, win, cx))
                    .child(opt)
                    .when(selected, |el| {
                        el.child(svg_icon(IconName::Check, 13., p.accent_secondary))
                    })
            }));
        wrapper = wrapper.child(menu);
    }

    wrapper
}

pub fn stat_row(label: &str, value: &str, value_color: u32, p: Palette) -> Div {
    div()
        .w_full()
        .px(px(11.))
        .py(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .bg(rgb(p.stat_row_bg))
        .border_1()
        .border_color(rgb(p.stat_row_border))
        .rounded(px(7.))
        .child(
            div()
                .text_size(p.fs(11.5))
                .text_color(rgb(p.text_secondary))
                .child(label.to_owned()),
        )
        .child(
            div()
                .text_size(p.fs(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(value_color))
                .child(value.to_owned()),
        )
}

pub fn hex_avatar(size: f32, image: Arc<Image>, p: Palette) -> Div {
    let outer = size + 16.;
    div()
        .w(px(outer))
        .h(px(outer))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(0x4c4d7a))
        .bg(rgb(0x28294c))
        .child(
            div()
                .w(px(size + 8.))
                .h(px(size + 8.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(rgb(p.accent_primary))
                .bg(rgb(0x1f203d))
                .child(
                    img(image)
                        .w(px(size))
                        .h(px(size))
                        .object_fit(ObjectFit::Cover)
                        .rounded_full(),
                ),
        )
}

pub fn audio_waveform(
    muted: bool,
    deafened: bool,
    levels: &[f32; WAVEFORM_BARS],
    p: Palette,
) -> Div {
    // 28 spectrum bars transitioning blue -> cyan -> gold -> coral -> magenta -> violet
    const BAR_META: &[(f32, u32)] = &[
        (0.28, 0x4b5cc4),
        (0.38, 0x4f6bed),
        (0.50, 0x4d7df2),
        (0.36, 0x469af5),
        (0.68, 0x3ec2f5),
        (0.52, 0x42d6ea),
        (0.38, 0x6ce3c6),
        (0.76, 0x9de69e),
        (0.60, 0xd4dc6a),
        (0.45, 0xf5c851),
        (0.86, 0xf7b047),
        (1.00, 0xf9934c),
        (0.72, 0xf9745d),
        (0.92, 0xf55d7a),
        (0.64, 0xed4d99),
        (0.48, 0xd948bd),
        (0.82, 0xc249d9),
        (0.62, 0xa94ceb),
        (0.42, 0x8e53f5),
        (0.74, 0x775cf5),
        (0.52, 0x6a67ed),
        (0.38, 0x7b6be6),
        (0.58, 0x916ce0),
        (0.44, 0xa266d6),
        (0.34, 0x8756c7),
        (0.26, 0x6747a8),
        (0.20, 0x523b8f),
        (0.16, 0x443278),
    ];

    let active = !muted && !deafened && !p.reduce_motion;
    div()
        .w_full()
        .h(px(62.))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .px(px(14.))
        .bg(linear_gradient(
            90.,
            linear_color_stop(rgb(p.waveform_left), 0.),
            linear_color_stop(rgb(p.waveform_right), 1.),
        ))
        .children(BAR_META.iter().enumerate().map(|(i, &(shape, color))| {
            let level = levels.get(i).copied().unwrap_or(0.0);
            let bar_h = if active {
                // Resting silhouette 4..10px + live mic excursion up to 38px
                (4. + shape * 5. + level * 30. * (0.45 + shape * 0.55)).min(40.)
            } else {
                4.
            };
            div()
                .w(px(3.))
                .h(px(bar_h))
                .rounded_full()
                .bg(rgb(if active { color } else { 0x5a577d }))
        }))
        .child(
            div()
                .absolute()
                .bottom_0()
                .w(px(16.))
                .h(px(3.))
                .rounded_t_full()
                .bg(rgb(0x6b569c)),
        )
}
