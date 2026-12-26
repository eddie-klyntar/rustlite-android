//! RustLite's application state and product catalogue.
//!
//! Screens receive ready-to-render view models. User actions return updated view models.
//! Android platform details stay in small native adapters; product rules remain Rust.

use storage;
uniffi::setup_scaffolding!();

const STYLE_KEY: &str = "appearance.style";
const DEFAULT_STYLE: i32 = 5;

#[derive(Clone)]
struct Palette {
    name: &'static str,
    description: &'static str,
    page: u32,
    surface: u32,
    surface_alt: u32,
    accent: u32,
    text: u32,
    muted: u32,
    border: u32,
    hero_start: u32,
    hero_end: u32,
    radius: f64,
    border_width: f64,
}

fn palette_for(id: i32) -> Palette {
    match id {
        0 => Palette {
            name: "Classic Frost",
            description: "Cool, airy surfaces with a soft frosted-glass character.",
            page: 0xE8ECF4, surface: 0xFFFFFF, surface_alt: 0xDCE4F1,
            accent: 0x4467B8, text: 0x202838, muted: 0x65738A, border: 0xCFD9E8,
            hero_start: 0xC5D6F3, hero_end: 0xEDF3FC, radius: 22.0, border_width: 1.0,
        },
        1 => Palette {
            name: "Smoked Glass",
            description: "Deep graphite layers, quiet highlights and a restrained glow.",
            page: 0x11131A, surface: 0x20242E, surface_alt: 0x292E3A,
            accent: 0xB4C5E4, text: 0xF2F5FA, muted: 0xA0AABA, border: 0x444B5B,
            hero_start: 0x343C4E, hero_end: 0x1D222D, radius: 24.0, border_width: 1.0,
        },
        2 => Palette {
            name: "Aurora Glass",
            description: "Violet and arctic-cyan colour fields with layered depth.",
            page: 0x0B1020, surface: 0x141D35, surface_alt: 0x1D2946,
            accent: 0x9A91FF, text: 0xF4F1FF, muted: 0xA7B3D9, border: 0x39456F,
            hero_start: 0x493080, hero_end: 0x125B65, radius: 24.0, border_width: 1.0,
        },
        3 => Palette {
            name: "Crystal Glass",
            description: "Bright pearl surfaces, crisp edges and a clean accent.",
            page: 0xF4F3F8, surface: 0xFFFFFF, surface_alt: 0xEFEFF8,
            accent: 0x7562C7, text: 0x211F2D, muted: 0x777287, border: 0xDDD9EB,
            hero_start: 0xE7DDFD, hero_end: 0xD9E8F8, radius: 26.0, border_width: 1.0,
        },
        4 => Palette {
            name: "Layered Liquid",
            description: "Sculpted colour layers with a more expressive liquid-glass mood.",
            page: 0x11101A, surface: 0x211C31, surface_alt: 0x302745,
            accent: 0xD69FFF, text: 0xF8F3FF, muted: 0xB5A9C6, border: 0x57466D,
            hero_start: 0x633B91, hero_end: 0x295E77, radius: 28.0, border_width: 1.0,
        },
        6 => Palette {
            name: "Neo Brutalist",
            description: "Hard edges, strong ink, high contrast and confident colour.",
            page: 0xFFF7E9, surface: 0xFFFFFF, surface_alt: 0xFFE5A9,
            accent: 0xEE4F35, text: 0x171717, muted: 0x615448, border: 0x171717,
            hero_start: 0xFFC857, hero_end: 0xFF7A59, radius: 6.0, border_width: 2.0,
        },
        7 => Palette {
            name: "Tactile Soft 3D",
            description: "Softly raised panels, gentle depth and calm colour.",
            page: 0xE8EAF1, surface: 0xF6F7FB, surface_alt: 0xDDE1EA,
            accent: 0x5368AB, text: 0x252B3A, muted: 0x677187, border: 0xCCD2DF,
            hero_start: 0xC5D0EB, hero_end: 0xDAE7E9, radius: 24.0, border_width: 1.0,
        },
        8 => Palette {
            name: "Editorial Minimal",
            description: "Warm paper tones, confident typography and quiet structure.",
            page: 0xF7F5F0, surface: 0xFFFEFA, surface_alt: 0xEFEBE3,
            accent: 0xA4543A, text: 0x28231E, muted: 0x766C62, border: 0xDED7CE,
            hero_start: 0xE3D6C9, hero_end: 0xF0E7DC, radius: 8.0, border_width: 0.75,
        },
        _ => Palette {
            name: "Bento Minimal",
            description: "Solid, purposeful surfaces and a focused violet signal.",
            page: 0x11131B, surface: 0x1A1F2A, surface_alt: 0x242B38,
            accent: 0xA78BFA, text: 0xF5F7FB, muted: 0xA3ADBC, border: 0x303949,
            hero_start: 0x3C3262, hero_end: 0x1E4452, radius: 18.0, border_width: 1.0,
        },
    }
}

fn current_style_id() -> i32 {
    storage::kv()
        .ok()
        .and_then(|kv| kv.get::<i32>(STYLE_KEY))
        .filter(|id| (0..=8).contains(id))
        .unwrap_or(DEFAULT_STYLE)
}

fn store_style_id(id: i32) {
    if let Ok(kv) = storage::kv() {
        let _ = kv.set(STYLE_KEY, &id);
    }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct ModuleRow {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub accent_color: u32,
}

fn modules() -> Vec<ModuleRow> {
    vec![
        ModuleRow { id: "files".into(), name: "Files".into(), symbol: "01".into(), description: "Storage, archives and file operations".into(), accent_color: 0xF2B96E },
        ModuleRow { id: "text".into(), name: "Text".into(), symbol: "02".into(), description: "Notes, plain text and documents".into(), accent_color: 0x8EB6FF },
        ModuleRow { id: "fetch".into(), name: "Fetch".into(), symbol: "03".into(), description: "Downloads, queues and scheduling".into(), accent_color: 0xB89AFF },
        ModuleRow { id: "audio".into(), name: "Audio".into(), symbol: "04".into(), description: "Offline music and playlists".into(), accent_color: 0xF18CB8 },
        ModuleRow { id: "reader".into(), name: "Reader".into(), symbol: "05".into(), description: "PDFs, ebooks and reading".into(), accent_color: 0xE9A47C },
        ModuleRow { id: "tools".into(), name: "Tools".into(), symbol: "06".into(), description: "Small utilities for everyday work".into(), accent_color: 0x77CBB8 },
    ]
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct HomeVm {
    pub modules: Vec<ModuleRow>,
    pub style_name: String,
    pub page_color: u32,
    pub surface_color: u32,
    pub surface_alt_color: u32,
    pub accent_color: u32,
    pub text_color: u32,
    pub muted_color: u32,
    pub border_color: u32,
    pub hero_start_color: u32,
    pub hero_end_color: u32,
    pub radius: f64,
    pub border_width: f64,
}

fn home_vm() -> HomeVm {
    let p = palette_for(current_style_id());
    HomeVm {
        modules: modules(),
        style_name: p.name.into(),
        page_color: p.page,
        surface_color: p.surface,
        surface_alt_color: p.surface_alt,
        accent_color: p.accent,
        text_color: p.text,
        muted_color: p.muted,
        border_color: p.border,
        hero_start_color: p.hero_start,
        hero_end_color: p.hero_end,
        radius: p.radius,
        border_width: p.border_width,
    }
}

#[derive(uniffi::Enum, Clone, Copy, Debug)]
pub enum HomeEvent { Refresh }

#[derive(uniffi::Object, Default)]
pub struct Home;

#[uniffi::export]
impl Home {
    #[uniffi::constructor]
    pub fn new() -> Self { Self }
    pub fn view(&self) -> HomeVm { home_vm() }
    pub fn handle(&self, _event: HomeEvent) -> HomeVm { self.view() }
}

#[derive(uniffi::Enum, Clone, Copy, Debug)]
pub enum AppsEvent { Refresh }

#[derive(uniffi::Object, Default)]
pub struct Apps;

#[uniffi::export]
impl Apps {
    #[uniffi::constructor]
    pub fn new() -> Self { Self }
    pub fn view(&self) -> HomeVm { home_vm() }
    pub fn handle(&self, _event: AppsEvent) -> HomeVm { self.view() }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct FeatureRow {
    pub id: String,
    pub title: String,
    pub detail: String,
}

fn module_copy(id: &str) -> (&'static str, &'static str, &'static str, Vec<FeatureRow>) {
    let feature = |id: &str, title: &str, detail: &str| FeatureRow {
        id: id.into(), title: title.into(), detail: detail.into()
    };
    match id {
        "files" => ("Files", "A capable file workspace without the unnecessary weight.", "STORAGE & FILE OPERATIONS", vec![
            feature("browse", "Browse storage", "Navigate folders with clear file details and sorting."),
            feature("manage", "Move and organise", "Copy, move, rename, delete and batch-select items."),
            feature("archives", "Work with archives", "Create and extract common archive formats."),
        ]),
        "text" => ("Text", "A quiet, fast space for writing and working with plain text.", "WRITING & DOCUMENTS", vec![
            feature("edit", "Plain-text editing", "Open and save TXT, Markdown, LOG and CSV files."),
            feature("find", "Find and replace", "Search documents and move through matches."),
            feature("recovery", "Autosave and recovery", "Protect drafts from accidental loss."),
        ]),
        "fetch" => ("Fetch", "A focused download manager with dependable queues.", "NETWORK & DOWNLOADS", vec![
            feature("queue", "Download queues", "Pause, resume, retry and organise downloads."),
            feature("schedule", "Scheduling", "Queue work for a more convenient time."),
            feature("verify", "File verification", "Check downloaded content with hashes."),
        ]),
        "audio" => ("Audio", "Your local music library, without the streaming baggage.", "MEDIA & PLAYBACK", vec![
            feature("library", "Local library", "Browse tracks, albums, artists and folders."),
            feature("playlists", "Playlists", "Build queues and save favourite collections."),
            feature("controls", "Playback controls", "Use headset, lock-screen and notification controls."),
        ]),
        "reader" => ("Reader", "A comfortable home for books and documents.", "READING & DOCUMENTS", vec![
            feature("pdf", "PDF reading", "Navigate pages and search document text."),
            feature("epub", "Ebook support", "Read EPUB books with adjustable presentation."),
            feature("marks", "Bookmarks", "Keep your place and return to important sections."),
        ]),
        _ => ("Tools", "Small, useful utilities that work without an account.", "OFFLINE UTILITIES", vec![
            feature("convert", "Converters", "Convert common units and number formats."),
            feature("qr", "QR tools", "Scan and generate QR codes."),
            feature("hash", "File checksums", "Inspect file hashes and metadata."),
        ]),
    }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct ModuleDetailVm {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub status: String,
    pub features: Vec<FeatureRow>,
    pub page_color: u32,
    pub surface_color: u32,
    pub surface_alt_color: u32,
    pub accent_color: u32,
    pub text_color: u32,
    pub muted_color: u32,
    pub border_color: u32,
    pub radius: f64,
    pub border_width: f64,
}

#[derive(uniffi::Enum, Clone, Copy, Debug)]
pub enum ModuleEvent { OpenSettings }

#[derive(uniffi::Object)]
pub struct ModuleDetail {
    id: String,
}

#[uniffi::export]
impl ModuleDetail {
    #[uniffi::constructor]
    pub fn new(id: String) -> Self { Self { id } }

    pub fn view(&self) -> ModuleDetailVm {
        let p = palette_for(current_style_id());
        let (name, description, category, features) = module_copy(&self.id);
        ModuleDetailVm {
            id: self.id.clone(),
            name: name.into(),
            description: description.into(),
            category: category.into(),
            status: "PLANNED · NOT IMPLEMENTED YET".into(),
            features,
            page_color: p.page,
            surface_color: p.surface,
            surface_alt_color: p.surface_alt,
            accent_color: p.accent,
            text_color: p.text,
            muted_color: p.muted,
            border_color: p.border,
            radius: p.radius,
            border_width: p.border_width,
        }
    }

    pub fn handle(&self, _event: ModuleEvent) -> ModuleDetailVm { self.view() }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct ThemeChoiceVm {
    pub id: i32,
    pub name: String,
    pub group: String,
    pub description: String,
    pub accent_color: u32,
    pub surface_color: u32,
    pub selected: bool,
    pub is_classic_frost: bool,
    pub is_smoked_glass: bool,
    pub is_aurora_glass: bool,
    pub is_crystal_glass: bool,
    pub is_layered_liquid: bool,
    pub is_bento_minimal: bool,
    pub is_neo_brutalist: bool,
    pub is_tactile_soft_3d: bool,
    pub is_editorial_minimal: bool,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct SettingsVm {
    pub styles: Vec<ThemeChoiceVm>,
    pub current_style: String,
    pub page_color: u32,
    pub surface_color: u32,
    pub accent_color: u32,
    pub text_color: u32,
    pub muted_color: u32,
    pub border_color: u32,
    pub radius: f64,
    pub border_width: f64,
}

fn settings_vm() -> SettingsVm {
    let selected = current_style_id();
    let current = palette_for(selected);
    let styles = (0..=8).map(|id| {
        let p = palette_for(id);
        ThemeChoiceVm {
            id,
            name: p.name.into(),
            group: if id <= 4 { "GLASS SERIES".into() } else { "SOLID & EDITORIAL".into() },
            description: p.description.into(),
            accent_color: p.accent,
            surface_color: p.surface,
            selected: selected == id,
            is_classic_frost: id == 0,
            is_smoked_glass: id == 1,
            is_aurora_glass: id == 2,
            is_crystal_glass: id == 3,
            is_layered_liquid: id == 4,
            is_bento_minimal: id == 5,
            is_neo_brutalist: id == 6,
            is_tactile_soft_3d: id == 7,
            is_editorial_minimal: id == 8,
        }
    }).collect();

    SettingsVm {
        styles,
        current_style: current.name.into(),
        page_color: current.page,
        surface_color: current.surface,
        accent_color: current.accent,
        text_color: current.text,
        muted_color: current.muted,
        border_color: current.border,
        radius: current.radius,
        border_width: current.border_width,
    }
}

#[derive(uniffi::Enum, Clone, Copy, Debug)]
pub enum SettingsEvent {
    ChooseStyle(i32),
    ResetStyle,
}

#[derive(uniffi::Object, Default)]
pub struct Settings;

#[uniffi::export]
impl Settings {
    #[uniffi::constructor]
    pub fn new() -> Self { Self }
    pub fn view(&self) -> SettingsVm { settings_vm() }

    pub fn handle(&self, event: SettingsEvent) -> SettingsVm {
        match event {
            SettingsEvent::ChooseStyle(id) if (0..=8).contains(&id) => store_style_id(id),
            SettingsEvent::ResetStyle => store_style_id(DEFAULT_STYLE),
            _ => {},
        }
        self.view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_distinct_appearance_presets_exist() {
        let names: Vec<_> = (0..=8).map(|id| palette_for(id).name).collect();
        assert_eq!(names.len(), 9);
        assert_eq!(names.iter().collect::<std::collections::HashSet<_>>().len(), 9);
        assert_eq!(palette_for(DEFAULT_STYLE).name, "Bento Minimal");
    }

    #[test]
    fn module_catalogue_has_six_unique_entries() {
        let entries = modules();
        assert_eq!(entries.len(), 6);
        let ids: std::collections::HashSet<_> = entries.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids.len(), entries.len());
    }
}
