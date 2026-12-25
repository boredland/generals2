//! The interface's look (docs/STYLE.md, "Interface"): one set of colours, corners and type that
//! the menus, the HUD and everything drawn over the battlefield share. Dark translucent surfaces
//! with a hairline edge and rounded corners, white type in sentence case, one accent for what is
//! active, ready or the next thing to press. Team colours mark sides and nothing else.

use bevy::prelude::*;
use bevy::text::{FontFeatureTag, FontFeatures};

/// The one accent: the main button of a page, what is on, what is ready, progress.
pub const ACCENT: Color = Color::srgb_u8(200, 243, 86);
/// Type and icons on the accent.
pub const ON_ACCENT: Color = Color::srgb_u8(4, 7, 2);
pub const TEXT: Color = Color::srgb_u8(240, 244, 247);
/// Descriptions, column heads, status lines.
pub const MUTED: Color = Color::srgb_u8(164, 176, 187);
/// What can't be used, and hints.
pub const FAINT: Color = Color::srgb_u8(112, 124, 135);
pub const GOOD: Color = Color::srgb_u8(74, 222, 128);
pub const WARN: Color = Color::srgb_u8(251, 191, 60);
pub const BAD: Color = Color::srgb_u8(255, 107, 96);

/// A panel over the battlefield, and a card on a menu page.
pub const SURFACE: Color = Color::srgba(0.032, 0.043, 0.057, 0.93);
/// Behind a menu page, over the battlefield.
pub const SCRIM: Color = Color::srgba(0.018, 0.025, 0.034, 0.86);
/// What opens over a page or the HUD: lists and tooltips.
pub const RAISED: Color = Color::srgb(0.060, 0.077, 0.098);
/// The edge of a surface.
pub const HAIRLINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.055);
/// An empty meter.
pub const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.09);

/// White at strength `a`: a control's fill or edge on a surface. The interface is blended in linear
/// light, where a little white over black shows as much; the power brings `a` near what it shows as.
pub fn veil(a: f32) -> Color {
    Color::srgba(1.0, 1.0, 1.0, a.powf(1.7))
}

/// Corners of panels and of the controls in them, in layout pixels.
pub const ROUND: f32 = 12.0;
pub const ROUND_SMALL: f32 = 8.0;

/// The typeface: Sofia Sans Semi Condensed (SIL Open Font License), which has the Greek and
/// Cyrillic letters a player's name may bring.
#[derive(Resource)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
}

pub fn load_fonts(mut commands: Commands, fonts: Option<ResMut<Assets<Font>>>) {
    let Some(mut fonts) = fonts else { return };
    let regular = include_bytes!("../assets/fonts/SofiaSansSemiCondensed-Medium.ttf");
    let bold = include_bytes!("../assets/fonts/SofiaSansSemiCondensed-Bold.ttf");
    // Text that names no font is set in it too, in place of the engine's monospace.
    let _ = fonts.insert(AssetId::default(), Font::from_bytes(regular.to_vec()));
    let fonts = Fonts {
        regular: fonts.add(Font::from_bytes(regular.to_vec())),
        bold: fonts.add(Font::from_bytes(bold.to_vec())),
    };
    commands.insert_resource(fonts);
}

/// Type at `size`, with figures of one width, so a running clock or counter doesn't shiver.
pub fn font(fonts: Option<&Fonts>, size: FontSize, bold: bool) -> TextFont {
    let mut font =
        TextFont { font_size: size, font_features: FontFeatures::from([FontFeatureTag::TABULAR_FIGURES]), ..default() };
    if let Some(f) = fonts {
        font.font = (if bold { f.bold.clone() } else { f.regular.clone() }).into();
    }
    font
}

/// `node` as a panel over the battlefield, `k` the HUD's scale.
pub fn panel(mut node: Node, fill: Color, k: f32) -> impl Bundle {
    node.border = UiRect::all(px(1));
    node.border_radius = BorderRadius::all(px(ROUND * k));
    (node, BackgroundColor(fill), BorderColor::all(HAIRLINE))
}

/// A tight shadow for type straight on the battlefield; the 4 px default reads as a double.
pub fn shadow() -> TextShadow {
    TextShadow { offset: Vec2::splat(1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.85) }
}
