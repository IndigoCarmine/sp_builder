//! Visual themes ported from the design mock's `THEMES` table.
//!
//! Each theme recolours the egui chrome (menu/status bars, panels, accents) so
//! the app reads like the Blender-style mock. The 3D viewport keeps its own CPK
//! atom colours (owned by `moleucle_3dview_rs`); themes drive everything else.

use egui::Color32;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// One palette.
#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    /// Main editor / central background.
    pub app_bg: Color32,
    /// Menu bar, tab strip and status bar fill.
    pub header: Color32,
    /// Accent (active tab underline, selection, highlights).
    pub accent: Color32,
    /// Node-selection glow colour (used for the snarl style).
    pub node_sel: Color32,
    /// Node body background in the editor.
    pub node_bg: Color32,
}

/// The selectable themes, in menu order.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Classic,
    Amber,
    Studio,
    Violet,
    Lime,
    Holo,
    Blueprint,
}

impl ThemeId {
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Classic,
        ThemeId::Amber,
        ThemeId::Studio,
        ThemeId::Violet,
        ThemeId::Lime,
        ThemeId::Holo,
        ThemeId::Blueprint,
    ];

    pub fn theme(self) -> Theme {
        match self {
            ThemeId::Classic => Theme {
                name: "Classic",
                app_bg: rgb(0x1d, 0x1d, 0x1d),
                header: rgb(0x2b, 0x2b, 0x2e),
                accent: rgb(0x4f, 0x7c, 0xc4),
                node_sel: rgb(0xe0, 0x8a, 0x3c),
                node_bg: rgb(0x2c, 0x2c, 0x2c),
            },
            ThemeId::Amber => Theme {
                name: "Amber",
                app_bg: rgb(0x1e, 0x1c, 0x19),
                header: rgb(0x2c, 0x2a, 0x26),
                accent: rgb(0xcf, 0x8f, 0x38),
                node_sel: rgb(0xe0, 0xa8, 0x3c),
                node_bg: rgb(0x2b, 0x28, 0x22),
            },
            ThemeId::Studio => Theme {
                name: "Studio Cyan",
                app_bg: rgb(0x14, 0x14, 0x16),
                header: rgb(0x20, 0x1f, 0x24),
                accent: rgb(0x33, 0xaa, 0xbd),
                node_sel: rgb(0x3f, 0xc8, 0xdd),
                node_bg: rgb(0x22, 0x22, 0x26),
            },
            ThemeId::Violet => Theme {
                name: "Studio Violet",
                app_bg: rgb(0x15, 0x13, 0x1c),
                header: rgb(0x21, 0x1d, 0x2c),
                accent: rgb(0x8b, 0x6c, 0xf0),
                node_sel: rgb(0xb0, 0x8c, 0xff),
                node_bg: rgb(0x24, 0x20, 0x30),
            },
            ThemeId::Lime => Theme {
                name: "Studio Lime",
                app_bg: rgb(0x13, 0x16, 0x0f),
                header: rgb(0x1d, 0x21, 0x17),
                accent: rgb(0x86, 0xc9, 0x3a),
                node_sel: rgb(0xa6, 0xe2, 0x4a),
                node_bg: rgb(0x20, 0x24, 0x18),
            },
            ThemeId::Holo => Theme {
                name: "Holographic",
                app_bg: rgb(0x0a, 0x0e, 0x1c),
                header: rgb(0x12, 0x1a, 0x34),
                accent: rgb(0x36, 0xe0, 0xff),
                node_sel: rgb(0x36, 0xe0, 0xff),
                node_bg: rgb(0x10, 0x18, 0x30),
            },
            ThemeId::Blueprint => Theme {
                name: "Blueprint",
                app_bg: rgb(0x08, 0x18, 0x2a),
                header: rgb(0x0c, 0x22, 0x36),
                accent: rgb(0x48, 0xb6, 0xe0),
                node_sel: rgb(0x7f, 0xe0, 0xff),
                node_bg: rgb(0x0a, 0x1e, 0x30),
            },
        }
    }
}

/// Apply a theme to the egui context (called each frame; cheap).
pub fn apply(ctx: &egui::Context, t: &Theme) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = t.app_bg;
    v.window_fill = t.header;
    v.faint_bg_color = t.node_bg;
    v.extreme_bg_color = Color32::from_rgb(
        t.app_bg.r().saturating_sub(6),
        t.app_bg.g().saturating_sub(6),
        t.app_bg.b().saturating_sub(6),
    );
    v.selection.bg_fill = t.accent.gamma_multiply(0.55);
    v.selection.stroke.color = t.node_sel;
    v.hyperlink_color = t.accent;
    v.widgets.hovered.bg_stroke.color = t.accent;
    v.widgets.active.bg_stroke.color = t.accent;
    ctx.set_visuals(v);
}

/// A panel frame using the theme's header colour (for menu / tab / status bars).
pub fn header_frame(ctx: &egui::Context, t: &Theme) -> egui::Frame {
    egui::Frame::side_top_panel(&ctx.global_style()).fill(t.header)
}
