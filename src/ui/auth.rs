use crate::ui::components::{labeled_input, primary_btn, secondary_btn, traffic_lights};
use crate::ui::{API_BASE_URL, AuthMode, AuthView, COUNTRIES, auth_background, vicinity_mark};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

impl AuthView {
    pub fn render_auth(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette(window);
        let is_signup = self.mode == AuthMode::Signup;
        let is_reset = self.mode == AuthMode::PasswordReset;
        let heading = match self.mode {
            AuthMode::Signup => self.copy.text("auth-signup-heading"),
            AuthMode::PasswordReset => "Reset your password".into(),
            AuthMode::Login => self.copy.text("auth-login-heading"),
        };
        let subtitle = match self.mode {
            AuthMode::Signup => self.copy.text("auth-signup-subtitle"),
            AuthMode::PasswordReset => {
                "Enter your email, verification code, and new password (12+ chars).".into()
            }
            AuthMode::Login => self.copy.text("auth-login-subtitle"),
        };
        let action_label = if self.busy {
            self.copy.text("auth-connecting")
        } else {
            match self.mode {
                AuthMode::Signup => self.copy.text("auth-create-account"),
                AuthMode::PasswordReset => "Reset Password".into(),
                AuthMode::Login => self.copy.text("auth-sign-in"),
            }
        };
        let switch_label = match self.mode {
            AuthMode::Signup | AuthMode::PasswordReset => self.copy.text("auth-signup-switch"),
            AuthMode::Login => self.copy.text("auth-login-switch"),
        };

        div()
            .size_full()
            .flex()
            .relative()
            .bg(rgb(0x1b1834))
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
                    .id("auth-drag-strip")
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(36.))
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .w(px(390.))
                    .h_full()
                    .p(px(42.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgb(0x362473), 0.),
                        linear_color_stop(rgb(0x4b358f), 1.),
                    ))
                    .border_r_1()
                    .border_color(rgb(0x5b46a3))
                    .text_color(rgb(0xffffff))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(18.))
                            .child(traffic_lights())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        img(vicinity_mark())
                                            .w(px(54.))
                                            .h(px(54.))
                                            .object_fit(ObjectFit::Contain)
                                            .rounded_xl(),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(28.))
                                            .font_weight(FontWeight::BOLD)
                                            .child("Vicinity"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                div()
                                    .text_size(px(32.))
                                    .font_weight(FontWeight::BOLD)
                                    .child("Your people.\nYour place.\nYour vicinity."),
                            )
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .text_color(rgb(0xe6ddff))
                                    .child("A community space built around belonging, conversation, and the Victus Cloud journey."),
                            )
                            .child(
                                div()
                                    .mt_3()
                                    .px_3()
                                    .py_2()
                                    .w(px(280.))
                                    .bg(rgb(0x2d1f5e))
                                    .border_1()
                                    .border_color(rgb(0x6c51b8))
                                    .rounded_lg()
                                    .text_size(px(12.5))
                                    .text_color(rgb(0xffdf7b))
                                    .child("No Shop. No Orbs. No Nitro. Just community."),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xcfc2f4))
                            .child("© 2026 Victus Cloud · Vicinity"),
                    ),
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
                            .w(px(500.))
                            .max_w_full()
                            .p(px(36.))
                            .flex()
                            .flex_col()
                            .gap(px(14.))
                            .bg(rgb(0x232543))
                            .border_1()
                            .border_color(rgb(0x3a3e66))
                            .rounded(px(14.))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(5.))
                                    .rounded_full()
                                    .bg(linear_gradient(
                                        90.,
                                        linear_color_stop(rgb(0xe040fb), 0.),
                                        linear_color_stop(rgb(0x22d3ee), 1.),
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(26.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xf4f4fb))
                                    .child(heading),
                            )
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(rgb(0x9ea1c4))
                                    .child(subtitle),
                            )
                            .child(labeled_input(
                                &self.copy.text("auth-email"),
                                &self.email,
                                false,
                                false,
                                p,
                            ))
                            .when(is_reset, |el| {
                                el.child(labeled_input(
                                    "Reset Verification Code (e.g. 649201)",
                                    &self.reset_code_input,
                                    false,
                                    false,
                                    p,
                                ))
                                .child(labeled_input(
                                    "New Password (at least 12 characters)",
                                    &self.new_password,
                                    true,
                                    false,
                                    p,
                                ))
                            })
                            .when(!is_reset, |el| {
                                el.child(labeled_input(
                                    &self.copy.text("auth-password"),
                                    &self.password,
                                    true,
                                    false,
                                    p,
                                ))
                            })
                            .when(is_signup, |el| {
                                el.child(labeled_input(
                                    &self.copy.text("auth-confirm-password"),
                                    &self.confirm_password,
                                    true,
                                    false,
                                    p,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(rgb(0x9ea1c4))
                                                .child(self.copy.text("auth-country")),
                                        )
                                        .child(secondary_btn(
                                            "country-select",
                                            format!("{}  ▾", COUNTRIES[self.country_index]),
                                            p,
                                            cx.listener(|view, _, _, cx| {
                                                view.select_next_country(cx)
                                            }),
                                        )),
                                )
                                .child(
                                    Checkbox::new("terms")
                                        .label(self.copy.text("auth-terms"))
                                        .checked(self.terms_accepted)
                                        .on_change(cx.listener(|view, checked, _, cx| {
                                            view.terms_accepted = *checked;
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(!self.message.is_empty(), |el| {
                                el.child(
                                    div()
                                        .px(px(12.))
                                        .py(px(8.))
                                        .rounded(px(6.))
                                        .bg(rgb(if self.message_is_error {
                                            0x422134
                                        } else {
                                            0x1e3836
                                        }))
                                        .text_size(px(12.))
                                        .text_color(rgb(if self.message_is_error {
                                            0xf0758c
                                        } else {
                                            0x3fd8a2
                                        }))
                                        .child(self.message.clone()),
                                )
                            })
                            .child(
                                div().pt(px(4.)).child(
                                    primary_btn(
                                        "submit-auth",
                                        action_label,
                                        self.busy,
                                        p,
                                        cx.listener(|view, _, _, cx| view.submit(cx)),
                                    )
                                    .w_full()
                                    .h(px(40.)),
                                ),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .py(px(4.))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .id("switch-auth")
                                            .text_size(px(12.5))
                                            .text_color(rgb(0xc884ff))
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(rgb(0xffffff)))
                                            .on_click(cx.listener(|view, _, _, cx| view.switch_mode(cx)))
                                            .child(switch_label),
                                    )
                                    .when(!is_reset, |el| {
                                        el.child(
                                            div()
                                                .id("forgot-pw-link")
                                                .text_size(px(12.))
                                                .text_color(rgb(0x9ea1c4))
                                                .cursor_pointer()
                                                .hover(|s| s.text_color(rgb(0xffffff)))
                                                .on_click(cx.listener(|view, _, _, cx| {
                                                    view.mode = AuthMode::PasswordReset;
                                                    view.message.clear();
                                                    cx.notify();
                                                }))
                                                .child("Forgot password?"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x7c80a5))
                                    .child(format!(
                                        "{} · {}",
                                        self.copy.text("auth-secure-connection"),
                                        API_BASE_URL
                                    )),
                            ),
                    ),
            )
    }
}
