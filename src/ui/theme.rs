use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePreference {
    Dark,
    Light,
    MatchSystem,
}

impl ThemePreference {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::MatchSystem => "Match system",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccentColor {
    Violet,
    Magenta,
    Cyan,
    Emerald,
    Amber,
    Coral,
}

impl AccentColor {
    pub const ALL: [Self; 6] = [
        Self::Violet,
        Self::Magenta,
        Self::Cyan,
        Self::Emerald,
        Self::Amber,
        Self::Coral,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Magenta => "Magenta",
            Self::Cyan => "Cyan",
            Self::Emerald => "Emerald",
            Self::Amber => "Amber",
            Self::Coral => "Coral",
        }
    }

    pub fn swatch(self) -> u32 {
        match self {
            Self::Violet => 0x8b5cf6,
            Self::Magenta => 0xd946ef,
            Self::Cyan => 0x22d3ee,
            Self::Emerald => 0x22c55e,
            Self::Amber => 0xf59e0b,
            Self::Coral => 0xf43f5e,
        }
    }

    pub fn primary(self) -> u32 {
        match self {
            Self::Violet => 0x9b4dff,
            Self::Magenta => 0xd946ef,
            Self::Cyan => 0x06b6d4,
            Self::Emerald => 0x10b981,
            Self::Amber => 0xf59e0b,
            Self::Coral => 0xf43f5e,
        }
    }

    pub fn secondary(self) -> u32 {
        match self {
            Self::Violet => 0xc855ff,
            Self::Magenta => 0xf06bff,
            Self::Cyan => 0x38e4ff,
            Self::Emerald => 0x34d399,
            Self::Amber => 0xfbbf24,
            Self::Coral => 0xfb7185,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageDensity {
    Comfortable,
    Compact,
}

impl MessageDensity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Palette {
    pub is_dark: bool,
    pub rail_top: u32,
    pub rail_bottom: u32,
    pub sidebar_top: u32,
    pub sidebar_bottom: u32,
    pub sidebar_active: u32,
    pub sidebar_active_border: u32,
    pub sidebar_hover: u32,
    pub topbar_bg: u32,
    pub topbar_border: u32,
    pub canvas_bg: u32,
    pub card_bg: u32,
    pub card_border: u32,
    pub danger_card_bg: u32,
    pub danger_card_border: u32,
    pub input_bg: u32,
    pub input_border: u32,
    pub divider: u32,
    pub right_panel_bg: u32,
    pub right_panel_border: u32,
    pub stat_row_bg: u32,
    pub stat_row_border: u32,
    pub btn_secondary_bg: u32,
    pub btn_secondary_border: u32,
    pub btn_secondary_hover: u32,
    pub switch_off_bg: u32,
    pub waveform_left: u32,
    pub waveform_right: u32,
    pub user_footer_bg: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    pub sidebar_text: u32,
    pub sidebar_text_muted: u32,
    pub status_green: u32,
    pub status_amber: u32,
    pub status_red: u32,
    pub accent_primary: u32,
    pub accent_secondary: u32,
    pub density: MessageDensity,
    pub text_scale: f32,
    pub reduce_motion: bool,
}

impl Palette {
    pub fn resolve(
        theme: ThemePreference,
        accent: AccentColor,
        density: MessageDensity,
        text_size_pct: f32,
        reduce_motion: bool,
        system_dark: bool,
    ) -> Self {
        let is_dark = match theme {
            ThemePreference::Dark => true,
            ThemePreference::Light => false,
            ThemePreference::MatchSystem => system_dark,
        };
        let text_scale = (0.88 + (text_size_pct.clamp(0., 100.) / 100.) * 0.24).clamp(0.88, 1.12);

        if is_dark {
            Self {
                is_dark: true,
                rail_top: 0x3b2f66,
                rail_bottom: 0x4b3d79,
                sidebar_top: 0x625688,
                sidebar_bottom: 0x7a6e9e,
                sidebar_active: 0x322758,
                sidebar_active_border: 0x4b3f77,
                sidebar_hover: 0x574b7d,
                topbar_bg: 0x222440,
                topbar_border: 0x313457,
                canvas_bg: 0x1e203b,
                card_bg: 0x252746,
                card_border: 0x35385b,
                danger_card_bg: 0x29213b,
                danger_card_border: 0x623249,
                input_bg: 0x191b34,
                input_border: 0x333658,
                divider: 0x313457,
                right_panel_bg: 0x232543,
                right_panel_border: 0x313457,
                stat_row_bg: 0x2b2e4f,
                stat_row_border: 0x383b61,
                btn_secondary_bg: 0x313458,
                btn_secondary_border: 0x454973,
                btn_secondary_hover: 0x3b3f68,
                switch_off_bg: 0x383b5e,
                waveform_left: 0x241d42,
                waveform_right: 0x4a2f72,
                user_footer_bg: 0x1c1934,
                text_primary: 0xf4f4fb,
                text_secondary: 0xa2a5c7,
                text_muted: 0x7c80a5,
                sidebar_text: 0xffffff,
                sidebar_text_muted: 0xe3dcf4,
                status_green: 0x3fd8a2,
                status_amber: 0xf4b64c,
                status_red: 0xf0758c,
                accent_primary: accent.primary(),
                accent_secondary: accent.secondary(),
                density,
                text_scale,
                reduce_motion,
            }
        } else {
            Self {
                is_dark: false,
                rail_top: 0x3b2f66,
                rail_bottom: 0x4b3d79,
                sidebar_top: 0x625688,
                sidebar_bottom: 0x7a6e9e,
                sidebar_active: 0x322758,
                sidebar_active_border: 0x4b3f77,
                sidebar_hover: 0x574b7d,
                topbar_bg: 0xf4f1fb,
                topbar_border: 0xe2dcf0,
                canvas_bg: 0xf8f6fd,
                card_bg: 0xffffff,
                card_border: 0xe2dcf0,
                danger_card_bg: 0xfff5f7,
                danger_card_border: 0xf0c2cd,
                input_bg: 0xf5f2fc,
                input_border: 0xd8d0ea,
                divider: 0xebe6f5,
                right_panel_bg: 0xf1edf9,
                right_panel_border: 0xe2dcf0,
                stat_row_bg: 0xffffff,
                stat_row_border: 0xe2dcf0,
                btn_secondary_bg: 0xede8f8,
                btn_secondary_border: 0xd5cce9,
                btn_secondary_hover: 0xe2daf4,
                switch_off_bg: 0xcbc4df,
                waveform_left: 0x241d42,
                waveform_right: 0x4a2f72,
                user_footer_bg: 0x1c1934,
                text_primary: 0x1d182b,
                text_secondary: 0x56506b,
                text_muted: 0x7c7594,
                sidebar_text: 0xffffff,
                sidebar_text_muted: 0xe3dcf4,
                status_green: 0x16a374,
                status_amber: 0xd9861b,
                status_red: 0xc93b56,
                accent_primary: accent.primary(),
                accent_secondary: accent.secondary(),
                density,
                text_scale,
                reduce_motion,
            }
        }
    }

    pub fn fs(&self, base: f32) -> Pixels {
        px((base * self.text_scale).round())
    }

    pub fn card_pad(&self) -> Pixels {
        match self.density {
            MessageDensity::Comfortable => px(18.),
            MessageDensity::Compact => px(13.),
        }
    }

    pub fn row_gap(&self) -> Pixels {
        match self.density {
            MessageDensity::Comfortable => px(14.),
            MessageDensity::Compact => px(10.),
        }
    }
}
