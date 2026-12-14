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

pub fn traffic_lights() -> Div {
    let dot = |id: &'static str, fill: u32, border: u32, area: WindowControlArea| {
        div()
            .id(id)
            .w(px(12.))
            .h(px(12.))
            .rounded_full()
            .bg(rgb(fill))
            .border_1()
            .border_color(rgb(border))
            .cursor_pointer()
            .hover(|s| s.opacity(0.85))
            .when(cfg!(target_os = "windows"), move |el| {
                el.window_control_area(area)
            })
            .when(!cfg!(target_os = "windows"), move |el| {
                el.on_click(move |_, window, _| match area {
                    WindowControlArea::Close => window.remove_window(),
                    WindowControlArea::Min => window.minimize_window(),
                    WindowControlArea::Max => window.zoom_window(),
                    _ => {}
                })
            })
    };

    div()
        .w(px(52.))
        .h(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .child(dot("win-close", 0xff5f56, 0xe0443e, WindowControlArea::Close))
        .child(dot("win-min", 0xffbd2e, 0xdea123, WindowControlArea::Min))
        .child(dot("win-max", 0x27c93f, 0x1aab29, WindowControlArea::Max))
}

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

pub fn hex_ring_canvas(
    box_size: f32,
    ring_diameter: f32,
    stroke_color: u32,
    fill_color: u32,
    stroke_w: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = bounds.origin.x + bounds.size.width * 0.5;
            let cy = bounds.origin.y + bounds.size.height * 0.5;
            let r = (ring_diameter * 0.5) - stroke_w;
            let mut fill = PathBuilder::fill();
            let mut stroke = PathBuilder::stroke(px(stroke_w));
            for i in 0..6 {
                let angle = std::f32::consts::FRAC_PI_6 + (i as f32) * std::f32::consts::FRAC_PI_3;
                let pt = point(cx + px(r * angle.cos()), cy + px(r * angle.sin()));
                if i == 0 {
                    fill.move_to(pt);
                    stroke.move_to(pt);
                } else {
                    fill.line_to(pt);
                    stroke.line_to(pt);
                }
            }
            fill.close();
            stroke.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, rgb(fill_color));
            }
            if let Ok(path) = stroke.build() {
                window.paint_path(path, rgb(stroke_color));
            }
        },
    )
    .w(px(box_size))
    .h(px(box_size))
    .absolute()
    .left_0()
    .top_0()
}

pub fn hex_looper_canvas(size: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = bounds.origin.x + bounds.size.width * 0.5;
            let cy = bounds.origin.y + bounds.size.height * 0.5;
            let base_r = size * 0.44;
            // 14 rotated rounded-corner hexagon rings matching Figma LooperGroup
            for ring in 0..14 {
                let rot = (ring as f32) * (23.0_f32.to_radians());
                let r = base_r + ((ring % 3) as f32) * 1.5;
                let mut stroke = PathBuilder::stroke(px(1.0));
                let mut pts = Vec::with_capacity(6);
                for i in 0..6 {
                    let angle = rot + std::f32::consts::FRAC_PI_6 + (i as f32) * std::f32::consts::FRAC_PI_3;
                    pts.push(point(cx + px(r * angle.cos()), cy + px(r * angle.sin())));
                }
                for i in 0..6 {
                    let prev = pts[(i + 5) % 6];
                    let curr = pts[i];
                    let next = pts[(i + 1) % 6];
                    let p_in = point(
                        curr.x * 0.86 + prev.x * 0.14,
                        curr.y * 0.86 + prev.y * 0.14,
                    );
                    let p_out = point(
                        curr.x * 0.86 + next.x * 0.14,
                        curr.y * 0.86 + next.y * 0.14,
                    );
                    if i == 0 {
                        stroke.move_to(p_in);
                    } else {
                        stroke.line_to(p_in);
                    }
                    stroke.cubic_bezier_to(p_out, curr, curr);
                }
                stroke.close();
                let color = if ring % 2 == 0 {
                    rgba(0x4fc8ff30)
                } else {
                    rgba(0x9b6dff2c)
                };
                if let Ok(path) = stroke.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .w(px(size))
    .h(px(size))
    .absolute()
    .left_0()
    .top_0()
}

pub fn hex_avatar(size: f32, image: Arc<Image>, p: Palette) -> Div {
    let show_looper = size >= 56.;
    let outer = if show_looper { size + 58. } else { size + 12. };
    div()
        .w(px(outer))
        .h(px(outer))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .when(show_looper, |el| el.child(hex_looper_canvas(outer)))
        .when(!show_looper, |el| {
            el.child(hex_ring_canvas(outer, outer, 0x4f68b8, 0x242646, 1.2))
        })
        .child(hex_ring_canvas(outer, size + 12., p.accent_primary, 0x1d1e38, 1.8))
        .child(
            img(image)
                .w(px(size))
                .h(px(size))
                .object_fit(ObjectFit::Cover)
                .rounded_full(),
        )
}

pub fn audio_waveform(
    muted: bool,
    deafened: bool,
    levels: &[f32; WAVEFORM_BARS],
    p: Palette,
) -> Div {
    // 44 fine spectrum bars matching the reference gradient:
    // coral-red (left) -> amber-gold -> rose-pink -> violet -> indigo-blue (right)
    const BAR_META: &[(f32, u32)] = &[
        (0.14, 0x9b3946),
        (0.22, 0xc94246),
        (0.36, 0xe04f46),
        (0.54, 0xed5e44),
        (0.70, 0xf27042),
        (0.46, 0xf48241),
        (0.28, 0xf5943f),
        (0.18, 0xe89b44),
        (0.12, 0xc7954a),
        (0.24, 0xe0a442),
        (0.44, 0xf5b33d),
        (0.64, 0xf6c142),
        (0.50, 0xf5cb48),
        (0.30, 0xeec450),
        (0.16, 0xd4b65c),
        (0.10, 0xb8a368),
        (0.14, 0xc9aa5e),
        (0.26, 0xe2b452),
        (0.48, 0xf4bd46),
        (0.72, 0xf5b84c),
        (0.86, 0xf2a160),
        (0.68, 0xee857c),
        (0.42, 0xe86c9a),
        (0.24, 0xd85eb4),
        (0.14, 0xb958c9),
        (0.22, 0xb858da),
        (0.44, 0xc65be3),
        (0.66, 0xc95ce8),
        (0.54, 0xb259eb),
        (0.34, 0x9956ed),
        (0.18, 0x8254ef),
        (0.12, 0x6f55e8),
        (0.24, 0x7356ed),
        (0.46, 0x765af2),
        (0.72, 0x705ef5),
        (0.80, 0x6662f5),
        (0.58, 0x5d65f2),
        (0.38, 0x5564eb),
        (0.26, 0x4f5fd8),
        (0.18, 0x4a55bd),
        (0.12, 0x43489c),
        (0.08, 0x3b3e7d),
    ];

    let active = !muted && !deafened && !p.reduce_motion;
    div()
        .w_full()
        .h(px(72.))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(3.))
        .px(px(14.))
        .bg(rgba(0x10203e80))
        .child(
            // Blurred ambient diamond glow from Figma waveform-bg (#00DAEA -> #1D138B -> #C441F4)
            div()
                .absolute()
                .w(px(210.))
                .h(px(38.))
                .rounded_full()
                .bg(linear_gradient(
                    45.,
                    linear_color_stop(rgba(0x00daea28), 0.),
                    linear_color_stop(rgba(0xc441f438), 1.),
                )),
        )
        .children(BAR_META.iter().enumerate().map(|(i, &(shape, color))| {
            let band = (i * WAVEFORM_BARS) / BAR_META.len();
            let level = levels.get(band).copied().unwrap_or(0.0);
            let bar_h = if active {
                (3. + shape * 15. + level * 26. * (0.4 + shape * 0.6)).min(42.)
            } else {
                3.
            };
            div()
                .w(px(2.))
                .h(px(bar_h))
                .rounded_full()
                .bg(rgb(if active { color } else { 0x5a577d }))
        }))
        .child(
            // Small downward pointer notch into the user footer
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let cx = bounds.origin.x + bounds.size.width * 0.5;
                    let top = bounds.origin.y;
                    let bot = bounds.origin.y + bounds.size.height;
                    let mut pb = PathBuilder::fill();
                    pb.move_to(point(cx - px(7.), top));
                    pb.line_to(point(cx + px(7.), top));
                    pb.line_to(point(cx, bot));
                    pb.close();
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, rgba(0x10203e80));
                    }
                },
            )
            .w(px(14.))
            .h(px(6.))
            .absolute()
            .bottom(px(-5.))
            .left(px(143.)),
        )
}
