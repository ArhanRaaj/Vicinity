use eframe::egui::{self, Color32, RichText, ScrollArea, Stroke, Vec2};
use std::sync::mpsc::{self, Receiver};

const API_URL: &str = "http://127.0.0.1:8787";

const INK: Color32 = Color32::from_rgb(23, 19, 31);
const PURPLE: Color32 = Color32::from_rgb(91, 42, 203);
const PAPER: Color32 = Color32::from_rgb(245, 241, 255);
const YELLOW: Color32 = Color32::from_rgb(244, 200, 75);
const MUTED: Color32 = Color32::from_rgb(104, 97, 111);
const LINE: Color32 = Color32::from_rgb(232, 225, 242);

struct ChatMessage {
    author: &'static str,
    initial: &'static str,
    body: String,
    time: &'static str,
    avatar: Color32,
}

#[derive(Clone, Copy, PartialEq)]
enum AuthMode { Login, Signup }

#[derive(serde::Serialize)]
struct SignupPayload { email: String, password: String, country: String, terms_accepted: bool }

#[derive(serde::Serialize)]
struct LoginPayload { email: String, password: String }

struct VicinityApp {
    channel: String,
    draft: String,
    messages: Vec<ChatMessage>,
    mark: Option<egui::TextureHandle>,
    wordmark: Option<egui::TextureHandle>,
    auth_mode: AuthMode,
    auth_email: String,
    auth_password: String,
    auth_confirm_password: String,
    auth_country: String,
    auth_terms: bool,
    auth_show_password: bool,
    auth_message: String,
    authenticated: bool,
    auth_pending: bool,
    auth_token: Option<String>,
    auth_receiver: Option<Receiver<Result<String, String>>>,
    auth_background: Option<egui::TextureHandle>,
    mobile_auth_background: Option<egui::TextureHandle>,
}

impl Default for VicinityApp {
    fn default() -> Self {
        Self::default_without_branding()
    }
}

impl VicinityApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::default_without_branding();
        app.mark = Some(Self::load_logo(&cc.egui_ctx, include_bytes!("../assets/vicinity-mark.png"), "vicinity-mark"));
        app.wordmark = Some(Self::load_logo(&cc.egui_ctx, include_bytes!("../assets/vicinity-wordmark.png"), "vicinity-wordmark"));
        app.auth_background = Some(Self::load_logo(&cc.egui_ctx, include_bytes!("../assets/vicinity-auth-background.png"), "vicinity-auth-background"));
        app.mobile_auth_background = Some(Self::load_logo(&cc.egui_ctx, include_bytes!("../assets/vicinity-mobile-auth-background.png"), "vicinity-mobile-auth-background"));
        app
    }

    fn load_logo(ctx: &egui::Context, bytes: &[u8], name: &str) -> egui::TextureHandle {
        let image = image::load_from_memory(bytes).expect("embedded Vicinity logo should be valid PNG").to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
    }

    fn default_without_branding() -> Self {
        Self {
            channel: "general".into(),
            draft: String::new(),
            messages: vec![
                ChatMessage { author: "Nisha", initial: "N", body: "Welcome to Vicinity — the start of the Victus Community.".into(), time: "10:02 AM", avatar: Color32::from_rgb(153, 102, 204) },
                ChatMessage { author: "Arhan", initial: "A", body: "I’m building this community space from the ground up. Share your ideas here.".into(), time: "10:04 AM", avatar: Color32::from_rgb(58, 175, 122) },
                ChatMessage { author: "Ravi", initial: "R", body: "The new layout is looking great. The channel switching feels smooth.".into(), time: "10:06 AM", avatar: Color32::from_rgb(210, 125, 76) },
            ],
            mark: None,
            wordmark: None,
            auth_mode: AuthMode::Login,
            auth_email: String::new(),
            auth_password: String::new(),
            auth_confirm_password: String::new(),
            auth_country: "Select your country".into(),
            auth_terms: false,
            auth_show_password: false,
            auth_message: String::new(),
            authenticated: false,
            auth_pending: false,
            auth_token: None,
            auth_receiver: None,
            auth_background: None,
            mobile_auth_background: None,
        }
    }

    fn avatar(ui: &mut egui::Ui, initial: &str, color: Color32) {
        egui::Frame::default().fill(color).rounding(18.0).show(ui, |ui| {
            ui.allocate_ui_with_layout(Vec2::splat(36.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                ui.label(RichText::new(initial).color(Color32::WHITE).strong());
            });
        });
    }

    fn sidebar_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
        let fill = if active { PURPLE } else { Color32::WHITE };
        let text = if active { Color32::WHITE } else { INK };
        ui.add_sized([42.0, 42.0], egui::Button::new(RichText::new(label).color(text).strong()).fill(fill).rounding(14.0))
    }

    fn channel_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
        let fill = if selected { Color32::from_rgb(237, 230, 252) } else { Color32::TRANSPARENT };
        let color = if selected { INK } else { MUTED };
        ui.add_sized([210.0, 34.0], egui::Button::new(RichText::new(format!("#  {label}")).color(color)).fill(fill).rounding(8.0))
    }

    fn show_auth(&mut self, ctx: &egui::Context) {
        if let Some(receiver) = &self.auth_receiver {
            if let Ok(result) = receiver.try_recv() {
                self.auth_pending = false;
                self.auth_receiver = None;
                match result { Ok(token) => { self.auth_token = Some(token); self.authenticated = true; self.auth_message.clear(); }, Err(error) => self.auth_message = error }
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::default()).show(ctx, |ui| {
            let background_rect = ui.max_rect();
            let use_mobile_background = background_rect.width() < 760.0;
            let selected_background = if use_mobile_background { self.mobile_auth_background.as_ref() } else { self.auth_background.as_ref() };
            if let Some(background) = selected_background {
                ui.painter().image(background.id(), background_rect, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(background_rect), |ui| {
                ui.columns(2, |columns| {
                let left = &mut columns[0];
                left.set_min_width(430.0);
                egui::Frame::default().fill(PURPLE).inner_margin(48.0).show(left, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(mark) = &self.mark { ui.image((mark.id(), Vec2::splat(104.0))); }
                        ui.add_space(22.0);
                        ui.heading(RichText::new("Your people. Your place. Your vicinity.").size(30.0).color(Color32::WHITE).strong());
                        ui.add_space(12.0);
                        ui.label(RichText::new("A calmer community space for the Victus Cloud ecosystem.").size(16.0).color(Color32::from_rgb(235, 228, 255)));
                        ui.add_space(42.0);
                        ui.label(RichText::new("No Shop. No Orbs. No Nitro. Just community.").color(YELLOW).strong());
                    });
                });

                let right = &mut columns[1];
                egui::Frame::default().inner_margin(48.0).show(right, |ui| {
                    ui.set_max_width(480.0);
                    ui.vertical(|ui| {
                        ui.heading(RichText::new(if self.auth_mode == AuthMode::Login { "Welcome back" } else { "Create your Vicinity account" }).size(28.0).strong());
                        ui.add_space(8.0);
                        ui.label(RichText::new(if self.auth_mode == AuthMode::Login { "Sign in to continue to Vicinity." } else { "Join the community with a few details." }).color(MUTED));
                        ui.add_space(24.0);

                        ui.label(RichText::new("Email address").strong());
                        ui.add(egui::TextEdit::singleline(&mut self.auth_email).desired_width(f32::INFINITY).hint_text("you@example.com"));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| { ui.label(RichText::new("Password").strong()); if ui.small_button(if self.auth_show_password { "Hide" } else { "Show" }).clicked() { self.auth_show_password = !self.auth_show_password; } });
                        ui.add(egui::TextEdit::singleline(&mut self.auth_password).password(!self.auth_show_password).desired_width(f32::INFINITY).hint_text("At least 8 characters"));

                        if self.auth_mode == AuthMode::Signup {
                            ui.add_space(12.0);
                            ui.label(RichText::new("Country").strong());
                            egui::ComboBox::from_id_salt("country").selected_text(&self.auth_country).show_ui(ui, |ui| { for country in ["India", "Singapore", "United States", "United Kingdom", "Australia", "Other"] { ui.selectable_value(&mut self.auth_country, country.into(), country); } });
                            ui.add_space(12.0);
                            ui.label(RichText::new("Confirm password").strong());
                            ui.add(egui::TextEdit::singleline(&mut self.auth_confirm_password).password(!self.auth_show_password).desired_width(f32::INFINITY));
                            let strength = self.auth_password.chars().count().min(16) as f32 / 16.0;
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("Password strength: {}", if strength < 0.5 { "weak" } else if strength < 0.8 { "good" } else { "strong" })).color(if strength < 0.5 { Color32::from_rgb(180, 65, 65) } else { PURPLE }));
                            ui.add(egui::ProgressBar::new(strength).desired_width(f32::INFINITY));
                            ui.checkbox(&mut self.auth_terms, "I agree to the Vicinity Terms and Privacy Policy");
                        }

                        if !self.auth_message.is_empty() { ui.label(RichText::new(&self.auth_message).color(Color32::from_rgb(180, 65, 65))); }
                        ui.add_space(14.0);
                        let action = if self.auth_pending { "Connecting…" } else if self.auth_mode == AuthMode::Login { "Sign in" } else { "Create account" };
                        if ui.add_enabled_ui(!self.auth_pending, |ui| ui.add_sized([ui.available_width(), 48.0], egui::Button::new(RichText::new(action).color(Color32::WHITE).strong()).fill(PURPLE).rounding(12.0))).inner.clicked() {
                            self.auth_message.clear();
                            if !self.auth_email.contains('@') { self.auth_message = "Enter a valid email address.".into(); }
                            else if self.auth_password.chars().count() < 8 { self.auth_message = "Password must contain at least 8 characters.".into(); }
                            else if self.auth_mode == AuthMode::Signup && self.auth_country == "Select your country" { self.auth_message = "Select your country.".into(); }
                            else if self.auth_mode == AuthMode::Signup && self.auth_password != self.auth_confirm_password { self.auth_message = "Passwords do not match.".into(); }
                            else if self.auth_mode == AuthMode::Signup && !self.auth_terms { self.auth_message = "Accept the Terms and Privacy Policy to continue.".into(); }
                            else { self.begin_auth_request(); }
                        }
                        ui.add_space(18.0);
                        let switch_text = if self.auth_mode == AuthMode::Login { "New to Vicinity? Create an account" } else { "Already have an account? Sign in" };
                        if ui.link(switch_text).clicked() { self.auth_mode = if self.auth_mode == AuthMode::Login { AuthMode::Signup } else { AuthMode::Login }; self.auth_message.clear(); }
                    });
                });
                });
            });
        });
    }

    fn begin_auth_request(&mut self) {
        let (sender, receiver) = mpsc::channel();
        self.auth_pending = true;
        self.auth_receiver = Some(receiver);
        let mode = self.auth_mode;
        let email = self.auth_email.trim().to_owned();
        let password = self.auth_password.clone();
        let country = self.auth_country.clone();
        std::thread::spawn(move || {
            let client = reqwest::blocking::Client::new();
            let result = if mode == AuthMode::Login {
                client.post(format!("{API_URL}/api/auth/login")).json(&LoginPayload { email, password }).send()
            } else {
                client.post(format!("{API_URL}/api/auth/signup")).json(&SignupPayload { email, password, country, terms_accepted: true }).send()
            };
            let outcome = match result {
                Ok(response) => { let success = response.status().is_success(); let body = response.text().unwrap_or_default(); if success { serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|json| json.get("token").and_then(|token| token.as_str()).map(str::to_owned)).ok_or_else(|| "Server returned an invalid authentication response.".into()) } else { Err(serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|json| json.get("error").and_then(|error| error.as_str()).map(str::to_owned)).unwrap_or_else(|| "Authentication failed. Check the server and try again.".into())) } }
                Err(error) => Err(format!("Could not reach Vicinity server: {error}")),
            };
            let _ = sender.send(outcome);
        });
    }
}

impl eframe::App for VicinityApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut style = (*ctx.style()).clone();
        style.visuals.dark_mode = false;
        style.visuals.override_text_color = Some(INK);
        style.visuals.window_fill = Color32::WHITE;
        style.visuals.panel_fill = Color32::WHITE;
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        ctx.set_style(style);

        if !self.authenticated {
            self.show_auth(ctx);
            return;
        }

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::WHITE)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.set_width(74.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(18.0);
                    if let Some(mark) = &self.mark { ui.image((mark.id(), Vec2::splat(42.0))); }
                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(10.0);
                    Self::sidebar_button(ui, "G", false);
                    Self::sidebar_button(ui, "S", false);
                    Self::sidebar_button(ui, "+", false);
                });

                egui::Frame::default().fill(PAPER).inner_margin(16.0).show(ui, |ui| {
                    ui.set_width(238.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if let Some(wordmark) = &self.wordmark { ui.image((wordmark.id(), Vec2::new(148.0, 52.0))); }
                            ui.label(RichText::new("⌄").color(MUTED));
                        });
                        ui.add_space(20.0);
                        ui.label(RichText::new("TEXT CHANNELS  +").size(11.0).color(MUTED).strong());
                        ui.add_space(6.0);
                        for name in ["general", "announcements", "development"] {
                            if Self::channel_button(ui, name, self.channel == name).clicked() {
                                self.channel = name.into();
                            }
                        }
                        ui.add_space(18.0);
                        ui.label(RichText::new("VOICE CHANNELS  +").size(11.0).color(MUTED).strong());
                        ui.add_space(6.0);
                        Self::channel_button(ui, "Lounge", false);
                        Self::channel_button(ui, "Gaming", false);
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                            ui.separator();
                            ui.horizontal(|ui| { Self::avatar(ui, "A", Color32::from_rgb(58, 175, 122)); ui.vertical(|ui| { ui.label(RichText::new("Arhan").strong()); ui.label(RichText::new("Online").size(11.0).color(MUTED)); }); });
                        });
                    });
                });

                ui.vertical(|ui| {
                    ui.set_min_width(520.0);
                    ui.set_width(ui.available_width() - 250.0);
                    egui::Frame::default().stroke(Stroke::new(1.0_f32, LINE)).inner_margin(18.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("#").size(24.0).color(MUTED));
                            ui.heading(RichText::new(&self.channel).size(18.0));
                            ui.label(RichText::new("A place for everyone").color(MUTED));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new("Search   ♧   ♙").color(MUTED)); });
                        });
                        ui.separator();
                        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            for message in &self.messages {
                                ui.horizontal(|ui| {
                                    Self::avatar(ui, message.initial, message.avatar);
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| { ui.label(RichText::new(message.author).strong()); ui.label(RichText::new(message.time).size(11.0).color(MUTED)); });
                                        ui.label(&message.body);
                                    });
                                });
                                ui.add_space(10.0);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([ui.available_width() - 62.0, 44.0], egui::TextEdit::singleline(&mut self.draft).hint_text(format!("Message #{}", self.channel)));
                            if ui.add_sized([54.0, 44.0], egui::Button::new(RichText::new("Send").color(Color32::WHITE).strong()).fill(PURPLE).rounding(12.0)).clicked() && !self.draft.trim().is_empty() {
                                let body = self.draft.trim().to_owned();
                                self.messages.push(ChatMessage { author: "Arhan", initial: "A", body, time: "now", avatar: Color32::from_rgb(58, 175, 122) });
                                self.draft.clear();
                            }
                        });
                    });
                });

                egui::Frame::default().fill(PAPER).inner_margin(16.0).show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.heading(RichText::new("ONLINE — 3").size(11.0).color(MUTED));
                    ui.add_space(10.0);
                    for (name, initial, note, color) in [("Arhan", "A", "Building Victus", Color32::from_rgb(58, 175, 122)), ("Nisha", "N", "Listening", Color32::from_rgb(153, 102, 204)), ("Ravi", "R", "Playing a game", Color32::from_rgb(210, 125, 76))] {
                        ui.horizontal(|ui| { Self::avatar(ui, initial, color); ui.vertical(|ui| { ui.label(RichText::new(name).strong()); ui.label(RichText::new(note).size(11.0).color(MUTED)); }); });
                        ui.add_space(8.0);
                    }
                    ui.add_space(14.0);
                    ui.label(RichText::new("●  VICINITY").size(11.0).color(YELLOW).strong());
                    ui.add_space(8.0);
                    ui.label(RichText::new("A calm, capable community space for the Victus Cloud ecosystem.").color(MUTED));
                    ui.add_space(18.0);
                    ui.add(egui::Label::new(RichText::new("v0.1.0").size(11.0).color(MUTED)));
                });
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Vicinity — Victus Community").with_inner_size([1320.0, 820.0]), ..Default::default() };
    eframe::run_native("Vicinity", options, Box::new(|cc| Ok(Box::new(VicinityApp::new(cc)))))
}
