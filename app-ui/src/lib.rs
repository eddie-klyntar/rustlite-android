//! Rust-authored RustLite screens and its nine-direction theme engine.
use app_logic::{
    Apps, AppsEvent, Home, HomeEvent, HomeVm, ModuleDetail, ModuleDetailVm,
    ModuleEvent, Settings, SettingsEvent, SettingsVm, Text, TextEvent, TextVm,
};
use realnative::prelude::*;

pub mod theme;

#[rn::app]
pub fn app() -> App {
    tabs![
        tab(home, "Home"),
        tab(apps, "Apps"),
        tab(settings, "Settings"),
    ]
}

// Text and button components are intentionally limited to RealNative's supported component args.
#[rn::component]
pub fn theme_heading(value: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        text(value).font(theme::FROST_DISPLAY_FONT).color(theme::FROST_TEXT)
    } else if is_smoked {
        text(value).font(theme::SMOKED_DISPLAY_FONT).color(theme::SMOKED_TEXT)
    } else if is_aurora {
        text(value).font(theme::AURORA_DISPLAY_FONT).color(theme::AURORA_TEXT)
    } else if is_crystal {
        text(value).font(theme::CRYSTAL_DISPLAY_FONT).color(theme::CRYSTAL_TEXT)
    } else if is_liquid {
        text(value).font(theme::LIQUID_DISPLAY_FONT).color(theme::LIQUID_TEXT)
    } else if is_bento {
        text(value).font(theme::BENTO_DISPLAY_FONT).color(theme::BENTO_TEXT)
    } else if is_brutal {
        text(value).font(theme::BRUTAL_DISPLAY_FONT).color(theme::BRUTAL_TEXT)
    } else if is_tactile {
        text(value).font(theme::TACTILE_DISPLAY_FONT).color(theme::TACTILE_TEXT)
    } else if is_editorial {
        text(value).font(theme::EDITORIAL_DISPLAY_FONT).color(theme::EDITORIAL_TEXT)
    } else {
        text(value).font(theme::BENTO_DISPLAY_FONT).color(theme::BENTO_TEXT)
    }
}

#[rn::component]
pub fn theme_text(value: Str, muted: bool,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        if muted { text(value).font(theme::CAPTION).color(theme::FROST_MUTED) } else { text(value).font(theme::BODY).color(theme::FROST_TEXT) }
    } else if is_smoked {
        if muted { text(value).font(theme::CAPTION).color(theme::SMOKED_MUTED) } else { text(value).font(theme::BODY).color(theme::SMOKED_TEXT) }
    } else if is_aurora {
        if muted { text(value).font(theme::CAPTION).color(theme::AURORA_MUTED) } else { text(value).font(theme::BODY).color(theme::AURORA_TEXT) }
    } else if is_crystal {
        if muted { text(value).font(theme::CAPTION).color(theme::CRYSTAL_MUTED) } else { text(value).font(theme::BODY).color(theme::CRYSTAL_TEXT) }
    } else if is_liquid {
        if muted { text(value).font(theme::CAPTION).color(theme::LIQUID_MUTED) } else { text(value).font(theme::BODY).color(theme::LIQUID_TEXT) }
    } else if is_bento {
        if muted { text(value).font(theme::CAPTION).color(theme::BENTO_MUTED) } else { text(value).font(theme::BODY).color(theme::BENTO_TEXT) }
    } else if is_brutal {
        if muted { text(value).font(theme::CAPTION).color(theme::BRUTAL_MUTED) } else { text(value).font(theme::BODY).color(theme::BRUTAL_TEXT) }
    } else if is_tactile {
        if muted { text(value).font(theme::CAPTION).color(theme::TACTILE_MUTED) } else { text(value).font(theme::BODY).color(theme::TACTILE_TEXT) }
    } else if is_editorial {
        if muted { text(value).font(theme::CAPTION).color(theme::EDITORIAL_MUTED) } else { text(value).font(theme::BODY).color(theme::EDITORIAL_TEXT) }
    } else {
        if muted { text(value).font(theme::CAPTION).color(theme::BENTO_MUTED) } else { text(value).font(theme::BODY).color(theme::BENTO_TEXT) }
    }
}

#[rn::component]
pub fn theme_accent(value: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        text(value).font(theme::SMALL_LABEL).color(theme::FROST_ACCENT)
    } else if is_smoked {
        text(value).font(theme::SMALL_LABEL).color(theme::SMOKED_ACCENT)
    } else if is_aurora {
        text(value).font(theme::SMALL_LABEL).color(theme::AURORA_ACCENT)
    } else if is_crystal {
        text(value).font(theme::SMALL_LABEL).color(theme::CRYSTAL_ACCENT)
    } else if is_liquid {
        text(value).font(theme::SMALL_LABEL).color(theme::LIQUID_ACCENT)
    } else if is_bento {
        text(value).font(theme::SMALL_LABEL).color(theme::BENTO_ACCENT)
    } else if is_brutal {
        text(value).font(theme::SMALL_LABEL).color(theme::BRUTAL_ACCENT)
    } else if is_tactile {
        text(value).font(theme::SMALL_LABEL).color(theme::TACTILE_ACCENT)
    } else if is_editorial {
        text(value).font(theme::SMALL_LABEL).color(theme::EDITORIAL_ACCENT)
    } else {
        text(value).font(theme::SMALL_LABEL).color(theme::BENTO_ACCENT)
    }
}

#[rn::component]
pub fn theme_button(label: Str, enabled: bool, action: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::FROST_ON_ACCENT).padding(12.0).background(theme::FROST_ACCENT).corner_radius(22.0).border(1.0, theme::FROST_BORDER)).enabled(enabled).on_press(action)
    } else if is_smoked {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::SMOKED_ON_ACCENT).padding(12.0).background(theme::SMOKED_ACCENT).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)).enabled(enabled).on_press(action)
    } else if is_aurora {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::AURORA_ON_ACCENT).padding(12.0).background(theme::AURORA_ACCENT).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)).enabled(enabled).on_press(action)
    } else if is_crystal {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::CRYSTAL_ON_ACCENT).padding(12.0).background(theme::CRYSTAL_ACCENT).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)).enabled(enabled).on_press(action)
    } else if is_liquid {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::LIQUID_ON_ACCENT).padding(12.0).background(theme::LIQUID_ACCENT).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)).enabled(enabled).on_press(action)
    } else if is_bento {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BENTO_ON_ACCENT).padding(12.0).background(theme::BENTO_ACCENT).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)).enabled(enabled).on_press(action)
    } else if is_brutal {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BRUTAL_ON_ACCENT).padding(12.0).background(theme::BRUTAL_ACCENT).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)).enabled(enabled).on_press(action)
    } else if is_tactile {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::TACTILE_ON_ACCENT).padding(12.0).background(theme::TACTILE_ACCENT).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)).enabled(enabled).on_press(action)
    } else if is_editorial {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::EDITORIAL_ON_ACCENT).padding(12.0).background(theme::EDITORIAL_ACCENT).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)).enabled(enabled).on_press(action)
    } else {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BENTO_ON_ACCENT).padding(12.0).background(theme::BENTO_ACCENT).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)).enabled(enabled).on_press(action)
    }
}

#[rn::component]
pub fn theme_preview(
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::FROST_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::FROST_SURFACE).corner_radius(4.0).border(1.0, theme::FROST_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::FROST_PAGE).corner_radius(4.0).border(1.0, theme::FROST_BORDER),
        ].gap(7.0)
    } else if is_smoked {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::SMOKED_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::SMOKED_SURFACE).corner_radius(4.0).border(1.0, theme::SMOKED_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::SMOKED_PAGE).corner_radius(4.0).border(1.0, theme::SMOKED_BORDER),
        ].gap(7.0)
    } else if is_aurora {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::AURORA_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::AURORA_SURFACE).corner_radius(4.0).border(1.0, theme::AURORA_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::AURORA_PAGE).corner_radius(4.0).border(1.0, theme::AURORA_BORDER),
        ].gap(7.0)
    } else if is_crystal {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::CRYSTAL_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::CRYSTAL_SURFACE).corner_radius(4.0).border(1.0, theme::CRYSTAL_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::CRYSTAL_PAGE).corner_radius(4.0).border(1.0, theme::CRYSTAL_BORDER),
        ].gap(7.0)
    } else if is_liquid {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::LIQUID_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::LIQUID_SURFACE).corner_radius(4.0).border(1.0, theme::LIQUID_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::LIQUID_PAGE).corner_radius(4.0).border(1.0, theme::LIQUID_BORDER),
        ].gap(7.0)
    } else if is_bento {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::BENTO_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::BENTO_SURFACE).corner_radius(4.0).border(1.0, theme::BENTO_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::BENTO_PAGE).corner_radius(4.0).border(1.0, theme::BENTO_BORDER),
        ].gap(7.0)
    } else if is_brutal {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::BRUTAL_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::BRUTAL_SURFACE).corner_radius(4.0).border(1.0, theme::BRUTAL_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::BRUTAL_PAGE).corner_radius(4.0).border(1.0, theme::BRUTAL_BORDER),
        ].gap(7.0)
    } else if is_tactile {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::TACTILE_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::TACTILE_SURFACE).corner_radius(4.0).border(1.0, theme::TACTILE_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::TACTILE_PAGE).corner_radius(4.0).border(1.0, theme::TACTILE_BORDER),
        ].gap(7.0)
    } else if is_editorial {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::EDITORIAL_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::EDITORIAL_SURFACE).corner_radius(4.0).border(1.0, theme::EDITORIAL_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::EDITORIAL_PAGE).corner_radius(4.0).border(1.0, theme::EDITORIAL_BORDER),
        ].gap(7.0)
    } else {
        hstack![
            vstack![].width(34.0).height(9.0).background(theme::BENTO_ACCENT).corner_radius(4.0),
            vstack![].width(34.0).height(9.0).background(theme::BENTO_SURFACE).corner_radius(4.0).border(1.0, theme::BENTO_BORDER),
            vstack![].width(34.0).height(9.0).background(theme::BENTO_PAGE).corner_radius(4.0).border(1.0, theme::BENTO_BORDER),
        ].gap(7.0)
    }
}

#[rn::component]
pub fn theme_module_card(symbol: Str, name: Str, description: Str, go: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::FROST_ACCENT).padding(9.0).background(theme::FROST_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
        ).on_press(go)
    } else if is_smoked {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::SMOKED_ACCENT).padding(9.0).background(theme::SMOKED_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
        ).on_press(go)
    } else if is_aurora {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::AURORA_ACCENT).padding(9.0).background(theme::AURORA_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
        ).on_press(go)
    } else if is_crystal {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::CRYSTAL_ACCENT).padding(9.0).background(theme::CRYSTAL_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
        ).on_press(go)
    } else if is_liquid {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::LIQUID_ACCENT).padding(9.0).background(theme::LIQUID_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
        ).on_press(go)
    } else if is_bento {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::BENTO_ACCENT).padding(9.0).background(theme::BENTO_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(go)
    } else if is_brutal {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::BRUTAL_ACCENT).padding(9.0).background(theme::BRUTAL_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
        ).on_press(go)
    } else if is_tactile {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::TACTILE_ACCENT).padding(9.0).background(theme::TACTILE_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
        ).on_press(go)
    } else if is_editorial {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::EDITORIAL_ACCENT).padding(9.0).background(theme::EDITORIAL_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
        ).on_press(go)
    } else {
        pressable(
            vstack![
                hstack![
                    text(symbol).font(theme::ICON).color(theme::BENTO_ACCENT).padding(9.0).background(theme::BENTO_SURFACE_ALT).corner_radius(10.0),
                    theme_accent("↗", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                ].align(Align::Center),
                theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(go)
    }
}

#[rn::component]
pub fn theme_app_row(symbol: Str, name: Str, description: Str, go: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::FROST_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::FROST_SURFACE)
                .corner_radius(22.0).border(1.0, theme::FROST_BORDER)
        ).on_press(go)
    } else if is_smoked {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::SMOKED_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::SMOKED_SURFACE)
                .corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
        ).on_press(go)
    } else if is_aurora {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::AURORA_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::AURORA_SURFACE)
                .corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
        ).on_press(go)
    } else if is_crystal {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::CRYSTAL_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::CRYSTAL_SURFACE)
                .corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
        ).on_press(go)
    } else if is_liquid {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::LIQUID_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::LIQUID_SURFACE)
                .corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
        ).on_press(go)
    } else if is_bento {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::BENTO_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::BENTO_SURFACE)
                .corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(go)
    } else if is_brutal {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::BRUTAL_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::BRUTAL_SURFACE)
                .corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
        ).on_press(go)
    } else if is_tactile {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::TACTILE_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::TACTILE_SURFACE)
                .corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
        ).on_press(go)
    } else if is_editorial {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::EDITORIAL_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::EDITORIAL_SURFACE)
                .corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
        ).on_press(go)
    } else {
        pressable(
            hstack![
                vstack![theme_accent(symbol, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].justify(Justify::Center).align(Align::Center)
                    .width(44.0).height(44.0).background(theme::BENTO_SURFACE_ALT).corner_radius(12.0),
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                theme_accent("›", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(12.0).align(Align::Center).padding(14.0).background(theme::BENTO_SURFACE)
                .corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(go)
    }
}

#[rn::component]
pub fn theme_hero_card(eyebrow: Str, title: Str, caption: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::FROST_HERO_START, theme::FROST_HERO_END).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if is_smoked {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::SMOKED_HERO_START, theme::SMOKED_HERO_END).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if is_aurora {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::AURORA_HERO_START, theme::AURORA_HERO_END).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if is_crystal {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::CRYSTAL_HERO_START, theme::CRYSTAL_HERO_END).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if is_liquid {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::LIQUID_HERO_START, theme::LIQUID_HERO_END).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if is_bento {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::BENTO_HERO_START, theme::BENTO_HERO_END).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if is_brutal {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::BRUTAL_HERO_START, theme::BRUTAL_HERO_END).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if is_tactile {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::TACTILE_HERO_START, theme::TACTILE_HERO_END).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if is_editorial {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::EDITORIAL_HERO_START, theme::EDITORIAL_HERO_END).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        vstack![
            theme_accent(eyebrow, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(caption, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(18.0).gradient(theme::BENTO_HERO_START, theme::BENTO_HERO_END).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

#[rn::component]
pub fn theme_status_card(status: Str, description: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::FROST_SURFACE_ALT).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if is_smoked {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::SMOKED_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if is_aurora {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::AURORA_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if is_crystal {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::CRYSTAL_SURFACE_ALT).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if is_liquid {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::LIQUID_SURFACE_ALT).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if is_bento {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if is_brutal {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::BRUTAL_SURFACE_ALT).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if is_tactile {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::TACTILE_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if is_editorial {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::EDITORIAL_SURFACE_ALT).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        vstack![
            theme_accent(status, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(8.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

#[rn::component]
pub fn theme_feature_card(title: Str, detail: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if is_smoked {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if is_aurora {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if is_crystal {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if is_liquid {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if is_bento {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if is_brutal {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if is_tactile {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if is_editorial {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        vstack![
            theme_heading(title, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

#[rn::component]
pub fn theme_current_card(name: Str,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::FROST_SURFACE_ALT).corner_radius(22.0).border(1.0, theme::FROST_ACCENT)
    } else if is_smoked {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::SMOKED_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::SMOKED_ACCENT)
    } else if is_aurora {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::AURORA_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::AURORA_ACCENT)
    } else if is_crystal {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::CRYSTAL_SURFACE_ALT).corner_radius(26.0).border(1.0, theme::CRYSTAL_ACCENT)
    } else if is_liquid {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::LIQUID_SURFACE_ALT).corner_radius(28.0).border(1.0, theme::LIQUID_ACCENT)
    } else if is_bento {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
    } else if is_brutal {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::BRUTAL_SURFACE_ALT).corner_radius(6.0).border(2.0, theme::BRUTAL_ACCENT)
    } else if is_tactile {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::TACTILE_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::TACTILE_ACCENT)
    } else if is_editorial {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::EDITORIAL_SURFACE_ALT).corner_radius(8.0).border(1.0, theme::EDITORIAL_ACCENT)
    } else {
        vstack![
            theme_accent("CURRENT VISUAL DIRECTION", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(5.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
    }
}

#[rn::component]
pub fn theme_style_choice(group: Str, name: Str, description: Str, selected: bool, action: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
        ).on_press(action)
    } else if is_smoked {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
        ).on_press(action)
    } else if is_aurora {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
        ).on_press(action)
    } else if is_crystal {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
        ).on_press(action)
    } else if is_liquid {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
        ).on_press(action)
    } else if is_bento {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(action)
    } else if is_brutal {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
        ).on_press(action)
    } else if is_tactile {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
        ).on_press(action)
    } else if is_editorial {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
        )
    } else {
        pressable(
            vstack![
                hstack![
                    vstack![theme_accent(group, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(4.0).flex(1.0),
                    if selected { theme_accent("ACTIVE", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) } else { theme_text("APPLY", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial) },
                ].align(Align::Center),
                theme_text(description, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
                theme_preview(is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].gap(10.0).padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        ).on_press(action)
    }
}

#[rn::component]
pub fn theme_recovery_card(name: Str, recover: Handler, discard: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::FROST_SURFACE_ALT).corner_radius(22.0).border(1.0, theme::FROST_ACCENT)
    } else if is_smoked {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::SMOKED_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::SMOKED_ACCENT)
    } else if is_aurora {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::AURORA_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::AURORA_ACCENT)
    } else if is_crystal {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::CRYSTAL_SURFACE_ALT).corner_radius(26.0).border(1.0, theme::CRYSTAL_ACCENT)
    } else if is_liquid {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::LIQUID_SURFACE_ALT).corner_radius(28.0).border(1.0, theme::LIQUID_ACCENT)
    } else if is_bento {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
    } else if is_brutal {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::BRUTAL_SURFACE_ALT).corner_radius(6.0).border(2.0, theme::BRUTAL_ACCENT)
    } else if is_tactile {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::TACTILE_SURFACE_ALT).corner_radius(24.0).border(1.0, theme::TACTILE_ACCENT)
    } else if is_editorial {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::EDITORIAL_SURFACE_ALT).corner_radius(8.0).border(1.0, theme::EDITORIAL_ACCENT)
    } else {
        vstack![
            theme_accent("RECOVERABLE DRAFT", is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            theme_text("An earlier editing session was saved for recovery.", true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            hstack![
                theme_button("Recover draft", true, recover, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
                theme_button("Discard", true, discard, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial).flex(1.0),
            ].gap(8.0),
        ].gap(9.0).padding(15.0).background(theme::BENTO_SURFACE_ALT).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
    }
}

#[rn::component]
pub fn theme_document_row(name: Str, detail: Str, open: Handler, delete: Handler,
    is_frost: bool,
    is_smoked: bool,
    is_aurora: bool,
    is_crystal: bool,
    is_liquid: bool,
    is_bento: bool,
    is_brutal: bool,
    is_tactile: bool,
    is_editorial: bool
) -> View {
    if is_frost {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if is_smoked {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if is_aurora {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if is_crystal {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if is_liquid {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if is_bento {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if is_brutal {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if is_tactile {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if is_editorial {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        vstack![
            hstack![
                vstack![theme_heading(name, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial), theme_text(detail, true, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial)].gap(3.0).flex(1.0),
                theme_button("Open", true, open, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
            ].align(Align::Center),
            theme_button("Delete file", true, delete, is_frost, is_smoked, is_aurora, is_crystal, is_liquid, is_bento, is_brutal, is_tactile, is_editorial),
        ].gap(9.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

// Screen fragments keep the data/list composition in one place; roots select a static page token.
#[rn::fragment]
pub fn home_content(vm: &HomeVm, ui: &Ui<HomeEvent>) -> View {
    list(&vm.modules, |item| {
        theme_module_card(&item.symbol, &item.name, &item.description, ui.push_with(module_detail, &item.id), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
    })
    .columns(2)
    .column_gap(12.0)
    .row_gap(12.0)
    .content_padding(18.0)
    .header(
        vstack![
            hstack![
                vstack![theme_accent("RUSTLITE / 02", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial), theme_heading("Make room\\nfor more.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)].gap(5.0).flex(1.0),
                theme_button("SETTINGS", true, ui.push(settings), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].align(Align::Center),
            theme_text("A lighter software suite, designed to respect the hardware you already own.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            theme_hero_card("BUILT FOR THE LONG RUN", "Less overhead.\\nMore possibility.", "RUST CORE  ·  NATIVE ANDROID  ·  OFFLINE FIRST", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            hstack![theme_accent("THE COLLECTION", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0), theme_accent("06 MODULES", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)].padding_v(4.0),
        ].gap(16.0).padding_h(18.0).padding_v(20.0)
    )
    .footer(
        vstack![
            theme_accent("REMOVE WASTE, NOT FEATURES.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            theme_text("Built with Rust. Integrated with Android. Tuned for more than one generation of hardware.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            theme_text(&vm.style_name, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        ].gap(7.0).padding(18.0)
    )
}

#[rn::fragment]
pub fn apps_content(vm: &HomeVm, ui: &Ui<AppsEvent>) -> View {
    list(&vm.modules, |item| {
        theme_app_row(&item.symbol, &item.name, &item.description, ui.push_with(module_detail, &item.id), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
    })
    .content_padding(18.0)
    .separator(vstack![].height(10.0))
    .header(vstack![
        theme_accent("THE SUITE", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_heading("One home. Six focused tools.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_text("Each module is being developed around a real use case, not bundled just to inflate the feature list.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
    ].gap(10.0).padding(20.0))
}

#[rn::fragment]
pub fn detail_content(vm: &ModuleDetailVm, ui: &Ui<ModuleEvent>) -> View {
    scroll(vstack![
        theme_accent(&vm.category, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_heading(&vm.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_text(&vm.description, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        if vm.is_text_module {
            theme_status_card(&vm.status, "Text is available. Edit local plain-text documents, import files, export copies and recover unsaved drafts.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
        } else {
            theme_status_card(&vm.status, "This product is a planned module. Its working engine will be delivered in a separate milestone.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
        },
        theme_accent("PLANNED CAPABILITIES", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        each(&vm.features, |feature| theme_feature_card(&feature.title, &feature.detail, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)),
        if vm.is_text_module { theme_button("Open Text editor", true, ui.push(text_editor), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) } else { empty() },
        theme_button("Back", true, ui.pop(), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
    ].gap(16.0).padding(20.0))
}

#[rn::fragment]
pub fn settings_content(vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    list(&vm.styles, |style| {
        theme_style_choice(&style.group, &style.name, &style.description, style.selected,
            ui.send(SettingsEvent::ChooseStyle(style.id)),
            style.is_classic_frost, style.is_smoked_glass, style.is_aurora_glass, style.is_crystal_glass,
            style.is_layered_liquid, style.is_bento_minimal, style.is_neo_brutalist,
            style.is_tactile_soft_3d, style.is_editorial_minimal)
    })
    .content_padding(18.0)
    .separator(vstack![].height(10.0))
    .header(vstack![
        theme_accent("APPEARANCE STUDIO", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_heading("Nine directions. Nine real interfaces.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_text("Choose a complete visual system. Your selection is applied throughout RustLite and saved locally.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_current_card(&vm.current_style, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_accent("SYSTEM COLOUR SCHEME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        hstack![
            theme_button("System", true, ui.set_color_scheme(ColorScheme::System), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
            theme_button("Light", true, ui.set_color_scheme(ColorScheme::Light), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
            theme_button("Dark", true, ui.set_color_scheme(ColorScheme::Dark), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
        ].gap(8.0),
        theme_text("Glass-inspired directions use layered solid surfaces and gradients rather than requiring a live blur pipeline on low-memory devices.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
    ].gap(13.0).padding(20.0))
    .footer(vstack![
        theme_text("RUSTLITE · VERSION 0.2.0", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_button("Reset visual direction", true, ui.send(SettingsEvent::ResetStyle), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
    ].gap(8.0).padding(20.0))
}

#[rn::fragment]
pub fn text_inputs(vm: &TextVm, ui: &Ui<TextEvent>) -> View {
    if vm.theme.is_frost {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::FROST_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::FROST_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if vm.theme.is_smoked {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::SMOKED_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::SMOKED_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if vm.theme.is_aurora {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::AURORA_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::AURORA_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if vm.theme.is_crystal {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::CRYSTAL_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::CRYSTAL_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if vm.theme.is_liquid {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::LIQUID_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::LIQUID_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if vm.theme.is_bento {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::BENTO_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::BENTO_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if vm.theme.is_brutal {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::BRUTAL_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::BRUTAL_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if vm.theme.is_tactile {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::TACTILE_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::TACTILE_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if vm.theme.is_editorial {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::EDITORIAL_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::EDITORIAL_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        vstack![
            theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.document_name).placeholder("Untitled.txt").placeholder_color(theme::BENTO_MUTED).plain().on_change(ui.send_with(TextEvent::NameChanged)),
            theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            input(&vm.content).placeholder("Start writing…").placeholder_color(theme::BENTO_MUTED).plain().multiline().min_height(280.0)
                .on_change(ui.send_with(TextEvent::ContentChanged)).on_blur(ui.send(TextEvent::AutoSave)),
        ].gap(10.0).padding(14.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

#[rn::fragment]
pub fn text_content(vm: &TextVm, ui: &Ui<TextEvent>) -> View {
    scroll(vstack![
        theme_accent("TEXT · PLAIN-TEXT WORKSPACE", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_heading("Write without the weight.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        hstack![theme_text(&vm.status, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0), if vm.is_dirty { theme_accent("● UNSAVED", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) } else { theme_text("LOCAL FILES", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) }].align(Align::Center),
        if vm.has_message { theme_text(&vm.message, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) } else { empty() },
        if vm.has_recovery {
            theme_recovery_card(&vm.recovery_name, ui.send(TextEvent::RecoverDraft), ui.send(TextEvent::DiscardRecovery), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
        } else { empty() },
        text_inputs(vm, ui),
        hstack![
            theme_button("Save", vm.can_save && !ui.busy(), ui.send(TextEvent::Save), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
            theme_button("New", !ui.busy(), ui.send(TextEvent::NewDocument), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
            theme_button("Share", vm.has_active_document && !ui.busy(), ui.send(TextEvent::Share), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
        ].gap(8.0),
        hstack![
            theme_button("Import text", !ui.busy(), ui.send(TextEvent::Import), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
            theme_button("Export copy", vm.can_export && !ui.busy(), ui.send(TextEvent::Export), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
        ].gap(8.0),
        theme_accent("LOCAL DOCUMENTS", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        if vm.is_empty { theme_text("No documents yet. Save your first file or import a text document.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) } else { empty() },
        each(&vm.documents, |doc| theme_document_row(&doc.name, &doc.detail,
            ui.send(TextEvent::Open(doc.id.clone())), ui.send(TextEvent::Delete(doc.id.clone())), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)),
        theme_text("TXT · SRT · LOG · CSV · MD · JSON · XML · RS · TOML and other plain-text formats.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
        theme_button("Back to RustLite", true, ui.pop(), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
    ].gap(14.0).padding(18.0))
}

#[rn::screen(logic = Home)]
pub fn home(vm: &HomeVm, ui: &Ui<HomeEvent>) -> View {
    ui.on_appear(ui.send(HomeEvent::Refresh));
    if vm.theme.is_frost {
        zstack![vstack![].absolute_fill().background(theme::FROST_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_smoked {
        zstack![vstack![].absolute_fill().background(theme::SMOKED_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_aurora {
        zstack![vstack![].absolute_fill().background(theme::AURORA_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_crystal {
        zstack![vstack![].absolute_fill().background(theme::CRYSTAL_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_liquid {
        zstack![vstack![].absolute_fill().background(theme::LIQUID_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_bento {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_brutal {
        zstack![vstack![].absolute_fill().background(theme::BRUTAL_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_tactile {
        zstack![vstack![].absolute_fill().background(theme::TACTILE_PAGE), home_content(vm, ui)]
    } else if vm.theme.is_editorial {
        zstack![vstack![].absolute_fill().background(theme::EDITORIAL_PAGE), home_content(vm, ui)]
    } else {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), home_content(vm, ui)]
    }
}

#[rn::screen(logic = Apps)]
pub fn apps(vm: &HomeVm, ui: &Ui<AppsEvent>) -> View {
    ui.on_appear(ui.send(AppsEvent::Refresh));
    if vm.theme.is_frost {
        zstack![vstack![].absolute_fill().background(theme::FROST_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_smoked {
        zstack![vstack![].absolute_fill().background(theme::SMOKED_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_aurora {
        zstack![vstack![].absolute_fill().background(theme::AURORA_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_crystal {
        zstack![vstack![].absolute_fill().background(theme::CRYSTAL_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_liquid {
        zstack![vstack![].absolute_fill().background(theme::LIQUID_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_bento {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_brutal {
        zstack![vstack![].absolute_fill().background(theme::BRUTAL_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_tactile {
        zstack![vstack![].absolute_fill().background(theme::TACTILE_PAGE), apps_content(vm, ui)]
    } else if vm.theme.is_editorial {
        zstack![vstack![].absolute_fill().background(theme::EDITORIAL_PAGE), apps_content(vm, ui)]
    } else {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), apps_content(vm, ui)]
    }
}

#[rn::screen(logic = ModuleDetail)]
pub fn module_detail(vm: &ModuleDetailVm, ui: &Ui<ModuleEvent>) -> View {
    ui.title(&vm.name);
    ui.on_appear(ui.send(ModuleEvent::Refresh));
    if vm.theme.is_frost {
        zstack![vstack![].absolute_fill().background(theme::FROST_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_smoked {
        zstack![vstack![].absolute_fill().background(theme::SMOKED_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_aurora {
        zstack![vstack![].absolute_fill().background(theme::AURORA_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_crystal {
        zstack![vstack![].absolute_fill().background(theme::CRYSTAL_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_liquid {
        zstack![vstack![].absolute_fill().background(theme::LIQUID_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_bento {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_brutal {
        zstack![vstack![].absolute_fill().background(theme::BRUTAL_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_tactile {
        zstack![vstack![].absolute_fill().background(theme::TACTILE_PAGE), detail_content(vm, ui)]
    } else if vm.theme.is_editorial {
        zstack![vstack![].absolute_fill().background(theme::EDITORIAL_PAGE), detail_content(vm, ui)]
    } else {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), detail_content(vm, ui)]
    }
}

#[rn::screen(logic = Settings)]
pub fn settings(vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    if vm.theme.is_frost {
        zstack![vstack![].absolute_fill().background(theme::FROST_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_smoked {
        zstack![vstack![].absolute_fill().background(theme::SMOKED_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_aurora {
        zstack![vstack![].absolute_fill().background(theme::AURORA_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_crystal {
        zstack![vstack![].absolute_fill().background(theme::CRYSTAL_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_liquid {
        zstack![vstack![].absolute_fill().background(theme::LIQUID_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_bento {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_brutal {
        zstack![vstack![].absolute_fill().background(theme::BRUTAL_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_tactile {
        zstack![vstack![].absolute_fill().background(theme::TACTILE_PAGE), settings_content(vm, ui)]
    } else if vm.theme.is_editorial {
        zstack![vstack![].absolute_fill().background(theme::EDITORIAL_PAGE), settings_content(vm, ui)]
    } else {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), settings_content(vm, ui)]
    }
}

#[rn::screen(logic = Text)]
pub fn text_editor(vm: &TextVm, ui: &Ui<TextEvent>) -> View {
    ui.title("Text");
    ui.on_appear(ui.send(TextEvent::Refresh));
    if vm.theme.is_frost {
        zstack![vstack![].absolute_fill().background(theme::FROST_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_smoked {
        zstack![vstack![].absolute_fill().background(theme::SMOKED_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_aurora {
        zstack![vstack![].absolute_fill().background(theme::AURORA_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_crystal {
        zstack![vstack![].absolute_fill().background(theme::CRYSTAL_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_liquid {
        zstack![vstack![].absolute_fill().background(theme::LIQUID_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_bento {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_brutal {
        zstack![vstack![].absolute_fill().background(theme::BRUTAL_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_tactile {
        zstack![vstack![].absolute_fill().background(theme::TACTILE_PAGE), text_content(vm, ui)]
    } else if vm.theme.is_editorial {
        zstack![vstack![].absolute_fill().background(theme::EDITORIAL_PAGE), text_content(vm, ui)]
    } else {
        zstack![vstack![].absolute_fill().background(theme::BENTO_PAGE), text_content(vm, ui)]
    }
}
