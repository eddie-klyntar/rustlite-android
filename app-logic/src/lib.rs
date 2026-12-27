//! RustLite's application state and product catalogue.
//!
//! Screens receive ready-to-render view models. User actions return updated view models.
//! Android platform details stay in small native adapters; product rules remain Rust.

use storage;
uniffi::setup_scaffolding!();

const STYLE_KEY: &str = "appearance.style";
const ICON_KEY: &str = "appearance.icon";
const DEFAULT_STYLE: i32 = 5;
const DEFAULT_ICON: i32 = 5;

#[derive(uniffi::Record, Clone, Debug)]
pub struct ThemeFlags {
    pub is_frost: bool,
    pub is_smoked: bool,
    pub is_aurora: bool,
    pub is_crystal: bool,
    pub is_liquid: bool,
    pub is_bento: bool,
    pub is_brutal: bool,
    pub is_tactile: bool,
    pub is_editorial: bool,
}

fn theme_flags(id: i32) -> ThemeFlags {
    ThemeFlags {
        is_frost: id == 0,
        is_smoked: id == 1,
        is_aurora: id == 2,
        is_crystal: id == 3,
        is_liquid: id == 4,
        is_bento: id == 5,
        is_brutal: id == 6,
        is_tactile: id == 7,
        is_editorial: id == 8,
    }
}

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

fn icon_slug(id: i32) -> &'static str {
    match id {
        0 => "frost",
        1 => "smoked",
        2 => "aurora",
        3 => "crystal",
        4 => "liquid",
        6 => "brutal",
        7 => "tactile",
        8 => "editorial",
        _ => "bento",
    }
}

fn current_icon_id() -> i32 {
    storage::kv()
        .ok()
        .and_then(|kv| kv.get::<i32>(ICON_KEY))
        .or_else(|| {
            storage::app_paths().ok().and_then(|paths| {
                std::fs::read_to_string(PathBuf::from(paths.data_dir()).join("icon-selection"))
                    .ok()
                    .and_then(|value| value.trim().parse::<i32>().ok())
            })
        })
        .filter(|id| (0..=8).contains(id))
        .unwrap_or(DEFAULT_ICON)
}

fn store_icon_id(id: i32) {
    if !(0..=8).contains(&id) { return; }
    if let Ok(kv) = storage::kv() {
        let _ = kv.set(ICON_KEY, &id);
    }
    if let Ok(paths) = storage::app_paths() {
        let data_dir = PathBuf::from(paths.data_dir());
        let _ = std::fs::create_dir_all(&data_dir);
        // MainActivity watches this small file and switches the enabled launcher alias.
        let _ = std::fs::write(data_dir.join("icon-selection"), id.to_string());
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
        ModuleRow { id: "files".into(), name: "Files".into(), symbol: "▤".into(), description: "Storage, archives and file operations".into(), accent_color: 0xF2B96E },
        ModuleRow { id: "text".into(), name: "Text".into(), symbol: "✎".into(), description: "Notes, plain text and documents".into(), accent_color: 0x8EB6FF },
        ModuleRow { id: "fetch".into(), name: "Fetch".into(), symbol: "↓".into(), description: "Downloads, queues and scheduling".into(), accent_color: 0xB89AFF },
        ModuleRow { id: "audio".into(), name: "Audio".into(), symbol: "♫".into(), description: "Offline music and playlists".into(), accent_color: 0xF18CB8 },
        ModuleRow { id: "reader".into(), name: "Reader".into(), symbol: "▥".into(), description: "PDFs, ebooks and reading".into(), accent_color: 0xE9A47C },
        ModuleRow { id: "tools".into(), name: "Tools".into(), symbol: "✣".into(), description: "Small utilities for everyday work".into(), accent_color: 0x77CBB8 },
    ]
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct HomeVm {
    pub theme: ThemeFlags,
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
    let style_id = current_style_id();
    let p = palette_for(style_id);
    HomeVm {
        theme: theme_flags(style_id),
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
            feature("edit", "Plain-text editing", "Create, open and save TXT, SRT, LOG, CSV, Markdown, JSON and source text files."),
            feature("import", "Import and export", "Import local text files and export copies through Android document pickers."),
            feature("recovery", "Draft recovery", "Recover unsaved edits saved when the editor loses focus or the app is left."),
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
    pub theme: ThemeFlags,
    pub is_text_module: bool,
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
pub enum ModuleEvent { OpenSettings, Refresh }

#[derive(uniffi::Object)]
pub struct ModuleDetail {
    id: String,
}

#[uniffi::export]
impl ModuleDetail {
    #[uniffi::constructor]
    pub fn new(id: String) -> Self { Self { id } }

    pub fn view(&self) -> ModuleDetailVm {
        let style_id = current_style_id();
        let p = palette_for(style_id);
        let (name, description, category, features) = module_copy(&self.id);
        ModuleDetailVm {
            theme: theme_flags(style_id),
            is_text_module: self.id == "text",
            id: self.id.clone(),
            name: name.into(),
            description: description.into(),
            category: category.into(),
            status: if self.id == "text" { "AVAILABLE · TEXT WORKSPACE".into() } else { "PLANNED · NOT IMPLEMENTED YET".into() },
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
pub struct IconChoiceVm {
    pub id: i32,
    pub name: String,
    pub glyph: String,
    pub selected: bool,
}

fn icon_choices(selected: i32) -> Vec<IconChoiceVm> {
    let options = [
        ("Classic Frost", "❖"),
        ("Smoked Glass", "◈"),
        ("Aurora Glass", "✧"),
        ("Crystal Glass", "◇"),
        ("Layered Liquid", "◉"),
        ("Bento Minimal", "▦"),
        ("Neo Brutalist", "▣"),
        ("Tactile Soft 3D", "●"),
        ("Editorial Minimal", "R"),
    ];
    options.iter().enumerate().map(|(id, (name, glyph))| IconChoiceVm {
        id: id as i32,
        name: (*name).into(),
        glyph: (*glyph).into(),
        selected: selected == id as i32,
    }).collect()
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct SettingsVm {
    pub theme: ThemeFlags,
    pub styles: Vec<ThemeChoiceVm>,
    pub icons: Vec<IconChoiceVm>,
    pub current_style: String,
    pub current_icon: String,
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
    let selected_icon = current_icon_id();
    let icons = icon_choices(selected_icon);
    let current_icon = icons.iter().find(|icon| icon.selected)
        .map(|icon| icon.name.clone())
        .unwrap_or_else(|| "Bento Minimal".into());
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
        theme: theme_flags(selected),
        styles,
        icons,
        current_style: current.name.into(),
        current_icon,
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
    ChooseIcon(i32),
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
            SettingsEvent::ChooseIcon(id) if (0..=8).contains(&id) => store_icon_id(id),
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
    fn launcher_icon_catalogue_has_nine_unique_choices() {
        let entries = icon_choices(DEFAULT_ICON);
        assert_eq!(entries.len(), 9);
        assert_eq!(entries.iter().map(|entry| entry.name.as_str()).collect::<std::collections::HashSet<_>>().len(), 9);
        assert_eq!(entries.iter().filter(|entry| entry.selected).count(), 1);
        assert_eq!(entries[DEFAULT_ICON as usize].name, "Bento Minimal");
    }

    #[test]
    fn module_catalogue_has_six_unique_entries() {
        let entries = modules();
        assert_eq!(entries.len(), 6);
        let ids: std::collections::HashSet<_> = entries.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids.len(), entries.len());
    }
}


// -----------------------------------------------------------------------------
// Text — a real plain-text workspace, not a module-detail placeholder.
// Files remain ordinary UTF-8 files in the app's private data directory.
// -----------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(uniffi::Record, Clone, Debug)]
pub struct TextDocumentRow {
    pub id: String,
    pub name: String,
    pub detail: String,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct TextVm {
    pub theme: ThemeFlags,
    pub documents: Vec<TextDocumentRow>,
    pub document_name: String,
    pub content: String,
    pub status: String,
    pub has_active_document: bool,
    pub is_dirty: bool,
    pub can_save: bool,
    pub can_export: bool,
    pub has_recovery: bool,
    pub recovery_name: String,
    pub has_message: bool,
    pub message: String,
    pub is_empty: bool,
}

#[derive(uniffi::Enum, Clone, Debug)]
pub enum TextEvent {
    Refresh,
    NewDocument,
    Open(String),
    NameChanged(String),
    ContentChanged(String),
    Save,
    AutoSave,
    RecoverDraft,
    DiscardRecovery,
    Delete(String),
    Import,
    Export,
    Share,
}

struct TextState {
    document_name: String,
    file_name: Option<String>,
    content: String,
    dirty: bool,
    message: String,
}

impl Default for TextState {
    fn default() -> Self {
        Self {
            document_name: "Untitled.txt".into(),
            file_name: None,
            content: String::new(),
            dirty: false,
            message: String::new(),
        }
    }
}

fn text_directory() -> PathBuf {
    let base = storage::app_paths().map_or_else(
        || std::env::temp_dir().join("rustlite-text-tests"),
        |paths| PathBuf::from(paths.data_dir()),
    );
    let dir = base.join("text");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn recovery_file() -> PathBuf { text_directory().join(".editor-recovery") }
fn recovery_name_file() -> PathBuf { text_directory().join(".editor-recovery-name") }
fn recovery_target_file() -> PathBuf { text_directory().join(".editor-recovery-target") }

fn safe_text_name(raw: &str) -> String {
    let cleaned: String = raw.chars()
        .filter(|c| !"/\\\\:*?\\\"<>|".contains(*c) && !c.is_control())
        .take(100)
        .collect();
    let cleaned = cleaned.trim().trim_matches('.');
    let cleaned = if cleaned.is_empty() { "Untitled" } else { cleaned };
    if Path::new(cleaned).extension().is_some() {
        cleaned.to_string()
    } else {
        format!("{cleaned}.txt")
    }
}

fn is_text_file(name: &str) -> bool {
    matches!(Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),
        "txt" | "srt" | "log" | "csv" | "md" | "json" | "xml" | "html" | "css" | "js" | "rs" | "toml" | "ini" | "yaml" | "yml" | "conf" | "cfg")
}

fn unique_text_name(dir: &Path, requested: &str, current: Option<&str>) -> String {
    let requested = safe_text_name(requested);
    if current == Some(requested.as_str()) || !dir.join(&requested).exists() {
        return requested;
    }
    let path = Path::new(&requested);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("txt");
    for index in 1_u32.. {
        let candidate = format!("{stem} ({index}).{ext}");
        if !dir.join(&candidate).exists() { return candidate; }
    }
    unreachable!("a unique name is always found before the u32 range is exhausted")
}

fn text_documents() -> Vec<TextDocumentRow> {
    let mut rows = Vec::new();
    if let Ok(entries) = std::fs::read_dir(text_directory()) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else { continue };
            if !is_text_file(&name) { continue; }
            let Ok(metadata) = entry.metadata() else { continue };
            if !metadata.is_file() { continue; }
            let bytes = metadata.len();
            let size = if bytes < 1024 { format!("{bytes} B") }
                else if bytes < 1024 * 1024 { format!("{:.1} KB", bytes as f64 / 1024.0) }
                else { format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)) };
            let kind = Path::new(&name).extension().and_then(|s| s.to_str()).unwrap_or("TEXT").to_ascii_uppercase();
            rows.push(TextDocumentRow { id: name.clone(), name, detail: format!("{kind} · {size}") });
        }
    }
    rows.sort_by_key(|row| row.name.to_lowercase());
    rows
}

fn persist_recovery(state: &TextState) -> Result<(), String> {
    let dir = text_directory();
    std::fs::write(recovery_file(), &state.content).map_err(|e| e.to_string())?;
    std::fs::write(recovery_name_file(), &state.document_name).map_err(|e| e.to_string())?;
    std::fs::write(recovery_target_file(), state.file_name.as_deref().unwrap_or(""))
        .map_err(|e| e.to_string())?;
    let _ = dir;
    Ok(())
}

fn discard_recovery() {
    let _ = std::fs::remove_file(recovery_file());
    let _ = std::fs::remove_file(recovery_name_file());
    let _ = std::fs::remove_file(recovery_target_file());
}

fn clear_recovery_for(name: &str) {
    let recovery_name = std::fs::read_to_string(recovery_name_file()).unwrap_or_default();
    let recovery_target = std::fs::read_to_string(recovery_target_file()).unwrap_or_default();
    if recovery_name == name || recovery_target == name {
        discard_recovery();
    }
}

fn save_text_state(state: &mut TextState) -> Result<PathBuf, String> {
    let dir = text_directory();
    let name = unique_text_name(&dir, &state.document_name, state.file_name.as_deref());
    let path = dir.join(&name);
    std::fs::write(&path, &state.content).map_err(|e| format!("Could not save {name}: {e}"))?;
    if let Some(old) = state.file_name.clone() {
        if old != name {
            let _ = std::fs::remove_file(dir.join(old));
        }
    }
    state.file_name = Some(name.clone());
    state.document_name = name.clone();
    state.dirty = false;
    state.message = format!("Saved {name}");
    clear_recovery_for(&name);
    Ok(path)
}

fn text_error(error: impl std::fmt::Display) -> String {
    format!("Text could not complete that action: {error}")
}

#[derive(uniffi::Object, Default)]
pub struct Text {
    state: Mutex<TextState>,
}

#[uniffi::export]
impl Text {
    #[uniffi::constructor]
    pub fn new() -> Self { Self::default() }

    pub fn view(&self) -> TextVm {
        let state = self.state.lock().unwrap();
        let documents = text_documents();
        let has_recovery = recovery_file().is_file();
        let recovery_name = std::fs::read_to_string(recovery_name_file())
            .unwrap_or_else(|_| "Recovered draft".into());
        let has_active_document = state.file_name.is_some() || state.dirty || !state.content.is_empty();
        let status = if state.dirty { "UNSAVED CHANGES" }
            else if state.file_name.is_some() { "SAVED DOCUMENT" }
            else { "NEW DOCUMENT" };
        TextVm {
            theme: theme_flags(current_style_id()),
            is_empty: documents.is_empty(),
            documents,
            document_name: state.document_name.clone(),
            content: state.content.clone(),
            status: status.into(),
            has_active_document,
            is_dirty: state.dirty,
            can_save: state.dirty || !state.content.is_empty(),
            can_export: state.file_name.is_some(),
            has_recovery,
            recovery_name,
            has_message: !state.message.is_empty(),
            message: state.message.clone(),
        }
    }

    pub async fn handle(&self, event: TextEvent) -> TextVm {
        match event {
            TextEvent::Refresh => {},
            TextEvent::NewDocument => {
                let mut state = self.state.lock().unwrap();
                if state.dirty { let _ = persist_recovery(&state); }
                *state = TextState::default();
                state.message = "Ready for a new document".into();
            }
            TextEvent::Open(name) => {
                let mut state = self.state.lock().unwrap();
                if state.dirty { let _ = persist_recovery(&state); }
                let safe_name = safe_text_name(&name);
                match std::fs::read_to_string(text_directory().join(&safe_name)) {
                    Ok(content) => {
                        state.document_name = safe_name.clone();
                        state.file_name = Some(safe_name.clone());
                        state.content = content;
                        state.dirty = false;
                        state.message = format!("Opened {safe_name}");
                    }
                    Err(e) => state.message = text_error(e),
                }
            }
            TextEvent::NameChanged(name) => {
                let mut state = self.state.lock().unwrap();
                state.document_name = name;
                state.dirty = true;
            }
            TextEvent::ContentChanged(content) => {
                let mut state = self.state.lock().unwrap();
                state.content = content;
                state.dirty = true;
                state.message.clear();
            }
            TextEvent::AutoSave => {
                let mut state = self.state.lock().unwrap();
                if state.dirty {
                    state.message = match persist_recovery(&state) {
                        Ok(()) => "Recovery draft updated".into(),
                        Err(e) => text_error(e),
                    };
                }
            }
            TextEvent::Save => {
                let mut state = self.state.lock().unwrap();
                if let Err(e) = save_text_state(&mut state) { state.message = e; }
            }
            TextEvent::RecoverDraft => {
                let mut state = self.state.lock().unwrap();
                match std::fs::read_to_string(recovery_file()) {
                    Ok(content) => {
                        state.content = content;
                        state.document_name = std::fs::read_to_string(recovery_name_file())
                            .unwrap_or_else(|_| "Recovered.txt".into());
                        let target = std::fs::read_to_string(recovery_target_file()).unwrap_or_default();
                        state.file_name = if target.is_empty() { None } else { Some(target) };
                        state.dirty = true;
                        state.message = "Draft recovered. Save it to keep your changes.".into();
                    }
                    Err(e) => state.message = text_error(e),
                }
            }
            TextEvent::DiscardRecovery => {
                discard_recovery();
                self.state.lock().unwrap().message = "Recovery draft discarded".into();
            }
            TextEvent::Delete(name) => {
                let safe_name = safe_text_name(&name);
                let path = text_directory().join(&safe_name);
                let mut state = self.state.lock().unwrap();
                match std::fs::remove_file(&path) {
                    Ok(()) => {
                        if state.file_name.as_deref() == Some(safe_name.as_str()) {
                            *state = TextState::default();
                        }
                        state.message = format!("Deleted {safe_name}");
                    }
                    Err(e) => state.message = text_error(e),
                }
            }
            TextEvent::Import => {
                match files::pick_many(&["text/*"]).await {
                    Ok(picked) if picked.is_empty() => self.state.lock().unwrap().message = "No files imported".into(),
                    Ok(picked) => {
                        let dir = text_directory();
                        let mut imported = 0usize;
                        let mut last_error = None;
                        for file in picked {
                            let name = unique_text_name(&dir, &file.name, None);
                            match std::fs::copy(&file.path, dir.join(&name)) {
                                Ok(_) => { imported += 1; let _ = std::fs::remove_file(&file.path); }
                                Err(e) => last_error = Some(format!("{name}: {e}")),
                            }
                        }
                        let mut state = self.state.lock().unwrap();
                        state.message = match last_error {
                            Some(e) => format!("Imported {imported} file(s); {e}"),
                            None => format!("Imported {imported} file(s)"),
                        };
                    }
                    Err(e) => self.state.lock().unwrap().message = text_error(e),
                }
            }
            TextEvent::Export => {
                let path = {
                    let mut state = self.state.lock().unwrap();
                    save_text_state(&mut state)
                };
                match path {
                    Ok(path) => match files::save(path.to_string_lossy().as_ref()).await {
                        Ok(true) => self.state.lock().unwrap().message = "Exported a copy".into(),
                        Ok(false) => self.state.lock().unwrap().message = "Export cancelled".into(),
                        Err(e) => self.state.lock().unwrap().message = text_error(e),
                    },
                    Err(e) => self.state.lock().unwrap().message = e,
                }
            }
            TextEvent::Share => {
                let content = self.state.lock().unwrap().content.clone();
                match files::share_text(&content).await {
                    Ok(result) if result.completed => self.state.lock().unwrap().message = "Shared text".into(),
                    Ok(_) => self.state.lock().unwrap().message = "Share cancelled".into(),
                    Err(e) => self.state.lock().unwrap().message = text_error(e),
                }
            }
        }
        self.view()
    }
}

#[cfg(test)]
mod text_tests {
    use super::*;

    #[test]
    fn text_names_are_safe_and_get_a_default_extension() {
        assert_eq!(safe_text_name("  Shopping: milk/bread  "), "Shopping milkbread.txt");
        assert_eq!(safe_text_name("captions.srt"), "captions.srt");
        assert_eq!(safe_text_name("   "), "Untitled.txt");
    }

    #[test]
    fn supported_plain_text_formats_are_recognised() {
        for name in ["notes.txt", "captions.srt", "server.log", "data.csv", "settings.toml", "source.rs"] {
            assert!(is_text_file(name), "{name}");
        }
        assert!(!is_text_file("cover.png"));
        assert!(!is_text_file("movie.mp4"));
    }
}
