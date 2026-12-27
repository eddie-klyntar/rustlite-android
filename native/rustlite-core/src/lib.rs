use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring};
use jni::JNIEnv;

#[derive(Clone, Copy)]
struct Theme {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    background: &'static str,
    surface: &'static str,
    raised: &'static str,
    accent: &'static str,
    text: &'static str,
    muted: &'static str,
    border: &'static str,
    mode: &'static str,
    radius: u8,
    font_style: &'static str,
    card_style: &'static str,
    layout_style: &'static str,
    icon_style: &'static str,
    motion_style: &'static str,
}

const THEMES: [Theme; 9] = [
    Theme {
        id: "classic-frosted",
        name: "Classic Frosted",
        description: "Milky translucent surfaces and gentle depth.",
        background: "11101B",
        surface: "252238",
        raised: "332E4B",
        accent: "BE8BFF",
        text: "F8F5FF",
        muted: "B8B0C8",
        border: "665A83",
        mode: "frosted",
        radius: 22,
        font_style: "geometric-sans",
        card_style: "frosted-panel",
        layout_style: "spacious",
        icon_style: "rounded-outline",
        motion_style: "soft-float",
    },
    Theme {
        id: "smoked-dark",
        name: "Smoked Dark",
        description: "Deep charcoal glass with controlled highlights.",
        background: "0A0B11",
        surface: "171923",
        raised: "222431",
        accent: "AF76FF",
        text: "F7F5FC",
        muted: "A3A2B3",
        border: "333344",
        mode: "smoked",
        radius: 20,
        font_style: "industrial-sans",
        card_style: "smoked-surface",
        layout_style: "compact",
        icon_style: "monoline",
        motion_style: "crisp-fade",
    },
    Theme {
        id: "aurora-glass",
        name: "Aurora Glass",
        description: "Cool colour shifts with subtle luminous edges.",
        background: "0A1420",
        surface: "142438",
        raised: "20384D",
        accent: "79D7FF",
        text: "F5FBFF",
        muted: "A4BDCD",
        border: "527A94",
        mode: "aurora",
        radius: 24,
        font_style: "rounded-sans",
        card_style: "aurora-gradient",
        layout_style: "layered",
        icon_style: "gradient-line",
        motion_style: "aurora-flow",
    },
    Theme {
        id: "crystal-clear",
        name: "Crystal Clear",
        description: "Precise transparent layers and crisp contrast.",
        background: "0E1220",
        surface: "252C40",
        raised: "36425A",
        accent: "92B9FF",
        text: "F8FBFF",
        muted: "AEBBD2",
        border: "7186AB",
        mode: "crystal",
        radius: 18,
        font_style: "humanist-sans",
        card_style: "crystal-surface",
        layout_style: "precise",
        icon_style: "precision-outline",
        motion_style: "crossfade",
    },
    Theme {
        id: "layered-liquid",
        name: "Layered Liquid",
        description: "Stacked translucent panels with soft depth.",
        background: "100D1E",
        surface: "261D3D",
        raised: "39285A",
        accent: "C58AFF",
        text: "FAF6FF",
        muted: "B8AACD",
        border: "795FA7",
        mode: "layered",
        radius: 26,
        font_style: "geometric-sans",
        card_style: "stacked-surface",
        layout_style: "depth",
        icon_style: "layered-solid",
        motion_style: "parallax-lite",
    },
    Theme {
        id: "bento-minimal",
        name: "Bento Minimal",
        description: "Bright modular cards and generous spacing.",
        background: "F3F1F8",
        surface: "FFFFFF",
        raised: "E9E5F1",
        accent: "6F3CE5",
        text: "17131F",
        muted: "686273",
        border: "D8D2E3",
        mode: "bento",
        radius: 22,
        font_style: "modern-sans",
        card_style: "bento-tile",
        layout_style: "modular",
        icon_style: "filled-grid",
        motion_style: "spring",
    },
    Theme {
        id: "neo-brutalist",
        name: "Neo-Brutalist",
        description: "Bold outlines, direct typography and strong contrast.",
        background: "FBF7EA",
        surface: "FFFFFF",
        raised: "FFE16A",
        accent: "6637F3",
        text: "16131B",
        muted: "4F4A42",
        border: "16131B",
        mode: "brutal",
        radius: 8,
        font_style: "grotesk",
        card_style: "hard-block",
        layout_style: "grid",
        icon_style: "bold-cutout",
        motion_style: "snap",
    },
    Theme {
        id: "tactile-soft-3d",
        name: "Tactile Soft 3D",
        description: "Softly raised surfaces and physical controls.",
        background: "E8E9F1",
        surface: "F5F6FC",
        raised: "FFFFFF",
        accent: "6555C8",
        text: "252337",
        muted: "77758A",
        border: "D5D6E4",
        mode: "soft3d",
        radius: 26,
        font_style: "rounded-sans",
        card_style: "tactile-raised",
        layout_style: "tactile",
        icon_style: "soft-relief",
        motion_style: "spring-soft",
    },
    Theme {
        id: "editorial-minimal",
        name: "Editorial Minimal",
        description: "Typography-led, quiet and content-first.",
        background: "F7F4EF",
        surface: "FFFFFF",
        raised: "F1ECE4",
        accent: "4D3A30",
        text: "1C1916",
        muted: "766D65",
        border: "D8CFC4",
        mode: "editorial",
        radius: 12,
        font_style: "editorial-serif",
        card_style: "editorial-paper",
        layout_style: "editorial",
        icon_style: "editorial-ink",
        motion_style: "dissolve",
    },
];

const MODULES: [&str; 6] = [
    "files|Files|Make storage feel simple|Browse, organise and inspect local files.|folder",
    "text|Text|A calm space for words|Create and edit plain-text documents offline.|text",
    "fetch|Fetch|Downloads without the fuss|Manage downloads, queues and file transfers.|download",
    "audio|Audio|Your music, kept local|A focused player for your offline music library.|audio",
    "reader|Reader|Read without distractions|Open documents and books in a clean reading space.|book",
    "tools|Tools|Small tools, done properly|A compact collection of practical utilities.|tools",
];

fn theme_by_id(id: &str) -> &'static Theme {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .unwrap_or(&THEMES[1])
}

fn make_java_string(env: &mut JNIEnv, value: &str) -> jstring {
    env.new_string(value)
        .map(|string| string.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeEngineStatus(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    make_java_string(&mut env, "Rust engine online · v0.2 · JNI connected")
}

#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeThemeCatalog(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let catalog = THEMES
        .iter()
        .map(|theme| format!("{}|{}|{}", theme.id, theme.name, theme.description))
        .collect::<Vec<_>>()
        .join("\n");
    make_java_string(&mut env, &catalog)
}

#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeThemeTokens(
    mut env: JNIEnv,
    _class: JClass,
    theme_id: JString,
) -> jstring {
    let id = env
        .get_string(&theme_id)
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    let theme = theme_by_id(&id);
    let tokens = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        theme.id,
        theme.name,
        theme.background,
        theme.surface,
        theme.raised,
        theme.accent,
        theme.text,
        theme.muted,
        theme.border,
        theme.mode,
        theme.radius,
        theme.font_style,
        theme.card_style,
        theme.layout_style,
        theme.icon_style,
        theme.motion_style
    );
    make_java_string(&mut env, &tokens)
}

#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeModuleCatalog(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    make_java_string(&mut env, &MODULES.join("\n"))
}

#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeDeviceProfile(
    mut env: JNIEnv,
    _class: JClass,
    low_ram: jboolean,
    memory_class_mb: jint,
) -> jstring {
    let profile = if low_ram != 0 || memory_class_mb <= 128 {
        "Lean · visual effects reduced for memory headroom"
    } else if memory_class_mb <= 256 {
        "Balanced · adaptive rendering and moderate effects"
    } else {
        "Full · modern device profile"
    };
    make_java_string(&mut env, profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_ids_are_unique() {
        for (index, theme) in THEMES.iter().enumerate() {
            assert!(!THEMES[index + 1..].iter().any(|other| other.id == theme.id));
        }
    }

    #[test]
    fn every_theme_has_valid_palette_tokens() {
        for theme in THEMES {
            for token in [
                theme.background,
                theme.surface,
                theme.raised,
                theme.accent,
                theme.text,
                theme.muted,
                theme.border,
            ] {
                assert_eq!(token.len(), 6);
                assert!(token.chars().all(|character| character.is_ascii_hexdigit()));
            }
        }
    }

    #[test]
    fn module_catalog_has_six_distinct_modules() {
        assert_eq!(MODULES.len(), 6);
        for (index, module) in MODULES.iter().enumerate() {
            let id = module.split('|').next().unwrap();
            assert!(!MODULES[index + 1..]
                .iter()
                .any(|other| other.split('|').next() == Some(id)));
        }
    }

    #[test]
    fn all_nine_themes_have_distinct_visual_language_tokens() {
        assert_eq!(THEMES.len(), 9);
        for (index, theme) in THEMES.iter().enumerate() {
            assert!(!theme.font_style.is_empty());
            assert!(!theme.card_style.is_empty());
            assert!(!theme.layout_style.is_empty());
            assert!(!theme.icon_style.is_empty());
            assert!(!theme.motion_style.is_empty());
            assert!(!THEMES[index + 1..].iter().any(|other| {
                other.card_style == theme.card_style
                    || other.layout_style == theme.layout_style
                    || other.icon_style == theme.icon_style
                    || other.motion_style == theme.motion_style
            }));
        }
    }


    #[test]
    fn native_catalogs_use_real_newline_record_separators() {
        let theme_catalog = THEMES
            .iter()
            .map(|theme| format!("{}|{}|{}", theme.id, theme.name, theme.description))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(theme_catalog.lines().count(), 9);
        assert!(!theme_catalog.contains("\\n"));

        let module_catalog = MODULES.join("\n");
        assert_eq!(module_catalog.lines().count(), 6);
        assert!(!module_catalog.contains("\\n"));
    }

    #[test]
    fn unknown_theme_falls_back_to_smoked_dark() {
        assert_eq!(theme_by_id("unknown").id, "smoked-dark");
    }
}
