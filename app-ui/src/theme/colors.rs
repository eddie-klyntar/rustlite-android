//! Compile-time theme tokens. RealNative deliberately requires static Color tokens in screens.
//! The system light/dark choice selects the paired colour value without runtime colour conversion.
use realnative::prelude::*;

pub const PAGE: Color = rgb(0xF4F2F8).dark(0x11131B);
pub const SURFACE: Color = rgb(0xFFFFFF).dark(0x1A1F2A);
pub const SURFACE_ALT: Color = rgb(0xEAE6F2).dark(0x242B38);
pub const ACCENT: Color = rgb(0x6D50C7).dark(0xA78BFA);
pub const TEXT: Color = rgb(0x241F32).dark(0xF5F7FB);
pub const MUTED: Color = rgb(0x6E687A).dark(0xA3ADBC);
pub const BORDER: Color = rgb(0xDED8EC).dark(0x303949);
pub const HERO_START: Color = rgb(0x5D4C93).dark(0x3C3262);
pub const HERO_END: Color = rgb(0x35737A).dark(0x1E4452);
pub const MODULE_ACCENT: Color = rgb(0x5368AB).dark(0x9CC5FF);
pub const HERO_LABEL: Color = rgb(0xE4D7FF).dark(0xE4D7FF);
pub const HERO_TEXT: Color = rgb(0xFFFFFF).dark(0xFFFFFF);
pub const HERO_MUTED: Color = rgb(0xE6DBF8).dark(0xD7CBEA);

// Palette preview tokens used by Appearance Studio. These are intentionally static swatches.
pub const PREVIEW_FROST: Color = rgb(0x4467B8);
pub const PREVIEW_SMOKED: Color = rgb(0xB4C5E4);
pub const PREVIEW_AURORA: Color = rgb(0x9A91FF);
pub const PREVIEW_CRYSTAL: Color = rgb(0x7562C7);
pub const PREVIEW_LIQUID: Color = rgb(0xD69FFF);
pub const PREVIEW_BENTO: Color = rgb(0xA78BFA);
pub const PREVIEW_BRUTAL: Color = rgb(0xEE4F35);
pub const PREVIEW_TACTILE: Color = rgb(0x5368AB);
pub const PREVIEW_EDITORIAL: Color = rgb(0xA4543A);

pub const DISABLED: Color = rgb(0xE1DDE8).dark(0x394150);
pub const ON_DISABLED: Color = rgb(0x817A8D).dark(0x9BA5B4);
pub const INPUT_BACKGROUND: Color = rgb(0xFFFFFF).dark(0x1A1F2A);
pub const PLACEHOLDER: Color = rgb(0x8F879B).dark(0x8F99A8);
