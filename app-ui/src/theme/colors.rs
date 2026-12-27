//! Complete nine-direction palette system. Every role has Light and Dark values.
use realnative::prelude::*;

// Framework roles used by native controls when available.
pub const PAGE: Color = rgb(0xF3F2F8).dark(0x11131B);
pub const PRIMARY: Color = rgb(0x6D50C7).dark(0xA78BFA);
pub const BORDER: Color = rgb(0xDED8EC).dark(0x303949);
pub const INPUT_BACKGROUND: Color = rgb(0xFFFFFF).dark(0x1A1F2A);
pub const PLACEHOLDER: Color = rgb(0x8F879B).dark(0x8F99A8);
pub const DISABLED: Color = rgb(0xE1DDE8).dark(0x394150);
pub const ON_DISABLED: Color = rgb(0x817A8D).dark(0x9BA5B4);

pub const FROST_PAGE: Color = rgb(0xE8ECF4).dark(0x141C2B);
pub const FROST_SURFACE: Color = rgb(0xFFFFFF).dark(0x1E2B40);
pub const FROST_SURFACE_ALT: Color = rgb(0xDCE4F1).dark(0x2A3A52);
pub const FROST_ACCENT: Color = rgb(0x4467B8).dark(0x88AEFF);
pub const FROST_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x101B2E);
pub const FROST_TEXT: Color = rgb(0x202838).dark(0xF0F4FC);
pub const FROST_MUTED: Color = rgb(0x65738A).dark(0xA8B6CF);
pub const FROST_BORDER: Color = rgb(0xCFD9E8).dark(0x3C506E);
pub const FROST_HERO_START: Color = rgb(0xC5D6F3).dark(0x354E7B);
pub const FROST_HERO_END: Color = rgb(0xEDF3FC).dark(0x1F3558);

pub const SMOKED_PAGE: Color = rgb(0xF1F3F6).dark(0x0D1118);
pub const SMOKED_SURFACE: Color = rgb(0xE2E7EE).dark(0x1A222E);
pub const SMOKED_SURFACE_ALT: Color = rgb(0xCED6E2).dark(0x263243);
pub const SMOKED_ACCENT: Color = rgb(0x526987).dark(0xB4C5E4);
pub const SMOKED_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x111722);
pub const SMOKED_TEXT: Color = rgb(0x1E2A39).dark(0xF2F5FA);
pub const SMOKED_MUTED: Color = rgb(0x667386).dark(0xA0AABA);
pub const SMOKED_BORDER: Color = rgb(0x9EADBF).dark(0x444B5B);
pub const SMOKED_HERO_START: Color = rgb(0x9BAEC5).dark(0x343C4E);
pub const SMOKED_HERO_END: Color = rgb(0xE8EDF3).dark(0x1D222D);

pub const AURORA_PAGE: Color = rgb(0xF3F1FF).dark(0x0B1020);
pub const AURORA_SURFACE: Color = rgb(0xFFFFFF).dark(0x141D35);
pub const AURORA_SURFACE_ALT: Color = rgb(0xE4E0FF).dark(0x1D2946);
pub const AURORA_ACCENT: Color = rgb(0x6357CC).dark(0x9A91FF);
pub const AURORA_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x15102B);
pub const AURORA_TEXT: Color = rgb(0x252344).dark(0xF4F1FF);
pub const AURORA_MUTED: Color = rgb(0x7471A0).dark(0xA7B3D9);
pub const AURORA_BORDER: Color = rgb(0xD3CFF5).dark(0x39456F);
pub const AURORA_HERO_START: Color = rgb(0xB9AEFF).dark(0x493080);
pub const AURORA_HERO_END: Color = rgb(0xB7E7F0).dark(0x125B65);

pub const CRYSTAL_PAGE: Color = rgb(0xF4F3F8).dark(0x151523);
pub const CRYSTAL_SURFACE: Color = rgb(0xFFFFFF).dark(0x25253A);
pub const CRYSTAL_SURFACE_ALT: Color = rgb(0xEFEFF8).dark(0x33334B);
pub const CRYSTAL_ACCENT: Color = rgb(0x7562C7).dark(0xB7A6FF);
pub const CRYSTAL_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x21183D);
pub const CRYSTAL_TEXT: Color = rgb(0x211F2D).dark(0xF5F2FC);
pub const CRYSTAL_MUTED: Color = rgb(0x777287).dark(0xB6B0C9);
pub const CRYSTAL_BORDER: Color = rgb(0xDDD9EB).dark(0x45415C);
pub const CRYSTAL_HERO_START: Color = rgb(0xE7DDFD).dark(0x544A7C);
pub const CRYSTAL_HERO_END: Color = rgb(0xD9E8F8).dark(0x293F61);

pub const LIQUID_PAGE: Color = rgb(0xF7F0FB).dark(0x11101A);
pub const LIQUID_SURFACE: Color = rgb(0xFFFAFF).dark(0x211C31);
pub const LIQUID_SURFACE_ALT: Color = rgb(0xF0DDFB).dark(0x302745);
pub const LIQUID_ACCENT: Color = rgb(0xB05DD6).dark(0xD69FFF);
pub const LIQUID_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x281136);
pub const LIQUID_TEXT: Color = rgb(0x34243E).dark(0xF8F3FF);
pub const LIQUID_MUTED: Color = rgb(0x806D92).dark(0xB5A9C6);
pub const LIQUID_BORDER: Color = rgb(0xD8BDE8).dark(0x57466D);
pub const LIQUID_HERO_START: Color = rgb(0xE1C0F4).dark(0x633B91);
pub const LIQUID_HERO_END: Color = rgb(0xBDE8F2).dark(0x295E77);

pub const BENTO_PAGE: Color = rgb(0xF3F2F8).dark(0x11131B);
pub const BENTO_SURFACE: Color = rgb(0xFFFFFF).dark(0x1A1F2A);
pub const BENTO_SURFACE_ALT: Color = rgb(0xEAE6F2).dark(0x242B38);
pub const BENTO_ACCENT: Color = rgb(0x6D50C7).dark(0xA78BFA);
pub const BENTO_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x21163D);
pub const BENTO_TEXT: Color = rgb(0x241F32).dark(0xF5F7FB);
pub const BENTO_MUTED: Color = rgb(0x6E687A).dark(0xA3ADBC);
pub const BENTO_BORDER: Color = rgb(0xDED8EC).dark(0x303949);
pub const BENTO_HERO_START: Color = rgb(0xC7B8F0).dark(0x3C3262);
pub const BENTO_HERO_END: Color = rgb(0xC3E3E6).dark(0x1E4452);

pub const BRUTAL_PAGE: Color = rgb(0xFFF7E9).dark(0x181511);
pub const BRUTAL_SURFACE: Color = rgb(0xFFFFFF).dark(0x28231D);
pub const BRUTAL_SURFACE_ALT: Color = rgb(0xFFE5A9).dark(0x403126);
pub const BRUTAL_ACCENT: Color = rgb(0xEE4F35).dark(0xFF795F);
pub const BRUTAL_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x25100B);
pub const BRUTAL_TEXT: Color = rgb(0x171717).dark(0xFFF9EE);
pub const BRUTAL_MUTED: Color = rgb(0x615448).dark(0xC9BBA8);
pub const BRUTAL_BORDER: Color = rgb(0x171717).dark(0xFFF2D8);
pub const BRUTAL_HERO_START: Color = rgb(0xFFC857).dark(0x8C4B20);
pub const BRUTAL_HERO_END: Color = rgb(0xFF7A59).dark(0x5E2C33);

pub const TACTILE_PAGE: Color = rgb(0xE8EAF1).dark(0x171A22);
pub const TACTILE_SURFACE: Color = rgb(0xF6F7FB).dark(0x222A37);
pub const TACTILE_SURFACE_ALT: Color = rgb(0xDDE1EA).dark(0x2B3545);
pub const TACTILE_ACCENT: Color = rgb(0x5368AB).dark(0x9CC5FF);
pub const TACTILE_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x11243E);
pub const TACTILE_TEXT: Color = rgb(0x252B3A).dark(0xF3F5FA);
pub const TACTILE_MUTED: Color = rgb(0x677187).dark(0xB3BDD0);
pub const TACTILE_BORDER: Color = rgb(0xCCD2DF).dark(0x3B465A);
pub const TACTILE_HERO_START: Color = rgb(0xC5D0EB).dark(0x3A506F);
pub const TACTILE_HERO_END: Color = rgb(0xDAE7E9).dark(0x253F48);

pub const EDITORIAL_PAGE: Color = rgb(0xF7F5F0).dark(0x1C1916);
pub const EDITORIAL_SURFACE: Color = rgb(0xFFFEFA).dark(0x2A2520);
pub const EDITORIAL_SURFACE_ALT: Color = rgb(0xEFEBE3).dark(0x38312A);
pub const EDITORIAL_ACCENT: Color = rgb(0xA4543A).dark(0xD08B6F);
pub const EDITORIAL_ON_ACCENT: Color = rgb(0xFFFFFF).dark(0x2A1410);
pub const EDITORIAL_TEXT: Color = rgb(0x28231E).dark(0xF4ECE3);
pub const EDITORIAL_MUTED: Color = rgb(0x766C62).dark(0xBBAE9F);
pub const EDITORIAL_BORDER: Color = rgb(0xDED7CE).dark(0x55483C);
pub const EDITORIAL_HERO_START: Color = rgb(0xE3D6C9).dark(0x5A4636);
pub const EDITORIAL_HERO_END: Color = rgb(0xF0E7DC).dark(0x342D39);

// Small preview swatches are also real theme tokens, not decorative hard-coded values.
pub const PREVIEW_FROST: Color = rgb(0x4467B8);
pub const PREVIEW_SMOKED: Color = rgb(0x526987);
pub const PREVIEW_AURORA: Color = rgb(0x6357CC);
pub const PREVIEW_CRYSTAL: Color = rgb(0x7562C7);
pub const PREVIEW_LIQUID: Color = rgb(0xB05DD6);
pub const PREVIEW_BENTO: Color = rgb(0x6D50C7);
pub const PREVIEW_BRUTAL: Color = rgb(0xEE4F35);
pub const PREVIEW_TACTILE: Color = rgb(0x5368AB);
pub const PREVIEW_EDITORIAL: Color = rgb(0xA4543A);
