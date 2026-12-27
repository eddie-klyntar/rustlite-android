//! Rust-authored RustLite screens. The theme engine applies all nine visual directions to every screen.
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

#[rn::screen(logic = Home)]
pub fn home(vm: &HomeVm, ui: &Ui<HomeEvent>) -> View {
    ui.on_appear(ui.send(HomeEvent::Refresh));
    theme_page(
        list(&vm.modules, |item| {
            pressable(
                theme_panel(
                    vstack![
                        hstack![
                            theme_accent(&item.symbol, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            theme_accent("↗", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                        ].align(Align::Center),
                        theme_heading(&item.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_text(&item.description, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(10.0),
                    false,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                )
            ).on_press(ui.push_with(module_detail, &item.id))
        })
        .columns(2)
        .column_gap(12.0)
        .row_gap(12.0)
        .content_padding(18.0)
        .header(
            vstack![
                hstack![
                    vstack![
                        theme_accent("RUSTLITE / 02", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_heading("Make room\\nfor more.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(5.0).flex(1.0),
                    theme_button("SETTINGS", true, ui.push(settings), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                ].align(Align::Center),
                theme_text("A lighter software suite, designed to respect the hardware you already own.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_hero(
                    vstack![
                        theme_accent("BUILT FOR THE LONG RUN", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_heading("Less overhead.\\nMore possibility.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_text("RUST CORE  ·  NATIVE ANDROID  ·  OFFLINE FIRST", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(8.0),
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                ),
                hstack![
                    theme_accent("THE COLLECTION", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                    theme_accent("06 MODULES", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                ].padding_v(4.0),
            ].gap(16.0).padding_h(18.0).padding_v(20.0)
        )
        .footer(
            vstack![
                theme_accent("REMOVE WASTE, NOT FEATURES.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_text("Built with Rust. Integrated with Android. Tuned for more than one generation of hardware.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_text(&vm.style_name, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(7.0).padding(18.0)
        ),
        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
    )
}

#[rn::screen(logic = Apps)]
pub fn apps(vm: &HomeVm, ui: &Ui<AppsEvent>) -> View {
    ui.on_appear(ui.send(AppsEvent::Refresh));
    theme_page(
        list(&vm.modules, |item| {
            pressable(
                theme_panel(
                    hstack![
                        vstack![theme_accent(&item.symbol, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)]
                            .justify(Justify::Center).align(Align::Center)
                            .width(44.0).height(44.0),
                        vstack![
                            theme_heading(&item.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            theme_text(&item.description, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        ].gap(4.0).flex(1.0),
                        theme_accent("›", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(12.0).align(Align::Center),
                    false,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                )
            ).on_press(ui.push_with(module_detail, &item.id))
        })
        .content_padding(18.0)
        .separator(vstack![].height(10.0))
        .header(
            vstack![
                theme_accent("THE SUITE", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_heading("One home. Six focused tools.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_text("Each module is being developed around a real use case, not bundled just to inflate the feature list.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(10.0).padding(20.0)
        ),
        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
    )
}

#[rn::screen(logic = ModuleDetail)]
pub fn module_detail(vm: &ModuleDetailVm, ui: &Ui<ModuleEvent>) -> View {
    ui.title(&vm.name);
    theme_page(
        scroll(
            vstack![
                theme_accent(&vm.category, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_heading(&vm.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_text(&vm.description, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_panel(
                    vstack![
                        theme_accent(&vm.status, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_text("The navigation is working. This product's actual engine is developed as a separate milestone.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(8.0),
                    false,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                ),
                theme_accent("PLANNED CAPABILITIES", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                each(&vm.features, |feature| {
                    theme_panel(
                        vstack![
                            theme_heading(&feature.title, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            theme_text(&feature.detail, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        ].gap(4.0),
                        false,
                        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                    )
                }),
                if vm.is_text_module {
                    theme_button("Open Text editor", true, ui.push(text_editor), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
                } else { empty() },
                theme_button("Back", true, ui.pop(), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(16.0).padding(20.0)
        ),
        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
    )
}

#[rn::screen(logic = Settings)]
pub fn settings(vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    theme_page(
        list(&vm.styles, |style| {
            pressable(
                theme_panel(
                    vstack![
                        hstack![
                            vstack![
                                theme_accent(&style.group, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                                theme_heading(&style.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            ].gap(4.0).flex(1.0),
                            if style.selected {
                                theme_accent("ACTIVE", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
                            } else {
                                theme_accent("APPLY", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
                            },
                        ].align(Align::Center),
                        theme_text(&style.description, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_preview(
                            style.is_classic_frost, style.is_smoked_glass, style.is_aurora_glass,
                            style.is_crystal_glass, style.is_layered_liquid, style.is_bento_minimal,
                            style.is_neo_brutalist, style.is_tactile_soft_3d, style.is_editorial_minimal
                        ),
                    ].gap(10.0),
                    style.selected,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                )
            ).on_press(ui.send(SettingsEvent::ChooseStyle(style.id)))
        })
        .content_padding(18.0)
        .separator(vstack![].height(10.0))
        .header(
            vstack![
                theme_accent("APPEARANCE STUDIO", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_heading("Nine directions. Nine real interfaces.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_text("Choose a complete visual system. Your selection is applied throughout RustLite and saved locally.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_panel(
                    vstack![
                        theme_accent("CURRENT VISUAL DIRECTION", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        theme_heading(&vm.current_style, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                    ].gap(5.0),
                    true,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                ),
                theme_accent("SYSTEM COLOUR SCHEME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                hstack![
                    theme_button("System", true, ui.set_color_scheme(ColorScheme::System), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                    theme_button("Light", true, ui.set_color_scheme(ColorScheme::Light), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                    theme_button("Dark", true, ui.set_color_scheme(ColorScheme::Dark), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                ].gap(8.0),
                theme_text("Glass-inspired directions use layered solid surfaces and gradients rather than requiring a live blur pipeline on low-memory devices.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(13.0).padding(20.0)
        )
        .footer(
            vstack![
                theme_text("RUSTLITE · VERSION 0.2.0", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_button("Reset visual direction", true, ui.send(SettingsEvent::ResetStyle), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(8.0).padding(20.0)
        ),
        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
    )
}

#[rn::screen(logic = Text)]
pub fn text_editor(vm: &TextVm, ui: &Ui<TextEvent>) -> View {
    ui.title("Text");
    ui.on_appear(ui.send(TextEvent::Refresh));
    theme_page(
        scroll(
            vstack![
                theme_accent("TEXT · PLAIN-TEXT WORKSPACE", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_heading("Write without the weight.", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                hstack![
                    theme_text(&vm.status, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                    if vm.is_dirty { theme_accent("● UNSAVED", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) } else { theme_text("LOCAL FILES", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial) },
                ].align(Align::Center),
                if vm.has_message {
                    theme_panel(theme_text(&vm.message, false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial), false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
                } else { empty() },
                if vm.has_recovery {
                    theme_panel(
                        vstack![
                            theme_accent("RECOVERABLE DRAFT", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            theme_heading(&vm.recovery_name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            theme_text("An earlier editing session was saved for recovery.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            hstack![
                                theme_button("Recover draft", true, ui.send(TextEvent::RecoverDraft), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                                theme_button("Discard", true, ui.send(TextEvent::DiscardRecovery), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                            ].gap(8.0),
                        ].gap(9.0),
                        true,
                        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                    )
                } else { empty() },
                theme_panel(
                    vstack![
                        theme_accent("DOCUMENT NAME", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        input(&vm.document_name).placeholder("Untitled.txt").on_change(ui.send_with(TextEvent::NameChanged)),
                        theme_accent("EDITOR", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        input(&vm.content).placeholder("Start writing…").multiline().min_height(280.0)
                            .on_change(ui.send_with(TextEvent::ContentChanged))
                            .on_blur(ui.send(TextEvent::AutoSave)),
                        hstack![
                            theme_button("Save", vm.can_save && !ui.busy(), ui.send(TextEvent::Save), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                            theme_button("New", !ui.busy(), ui.send(TextEvent::NewDocument), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                            theme_button("Share", vm.has_active_document && !ui.busy(), ui.send(TextEvent::Share), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                        ].gap(8.0),
                        hstack![
                            theme_button("Import text", !ui.busy(), ui.send(TextEvent::Import), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                            theme_button("Export copy", vm.can_export && !ui.busy(), ui.send(TextEvent::Export), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial).flex(1.0),
                        ].gap(8.0),
                    ].gap(10.0),
                    false,
                    vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                ),
                theme_accent("LOCAL DOCUMENTS", vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                if vm.is_empty {
                    theme_panel(theme_text("No documents yet. Save your first file or import a text document.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial), false, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial)
                } else { empty() },
                each(&vm.documents, |doc| {
                    theme_panel(
                        vstack![
                            hstack![
                                vstack![
                                    theme_heading(&doc.name, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                                    theme_text(&doc.detail, true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                                ].gap(3.0).flex(1.0),
                                theme_button("Open", !ui.busy(), ui.send(TextEvent::Open(doc.id.clone())), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                            ].align(Align::Center),
                            theme_button("Delete file", !ui.busy(), ui.send(TextEvent::Delete(doc.id.clone())), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                        ].gap(9.0),
                        false,
                        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
                    )
                }),
                theme_text("Supported plain-text formats: TXT · SRT · LOG · CSV · MD · JSON · XML · RS · TOML and more.", true, vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
                theme_button("Back to RustLite", true, ui.pop(), vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial),
            ].gap(14.0).padding(18.0)
        ),
        vm.theme.is_frost, vm.theme.is_smoked, vm.theme.is_aurora, vm.theme.is_crystal, vm.theme.is_liquid, vm.theme.is_bento, vm.theme.is_brutal, vm.theme.is_tactile, vm.theme.is_editorial
    )
}



// Reusable, runtime-selected theme components. Every branch references a static token.
#[rn::component]
pub fn theme_page(view: View,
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
        view.background(theme::FROST_PAGE)
    } else if is_smoked {
        view.background(theme::SMOKED_PAGE)
    } else if is_aurora {
        view.background(theme::AURORA_PAGE)
    } else if is_crystal {
        view.background(theme::CRYSTAL_PAGE)
    } else if is_liquid {
        view.background(theme::LIQUID_PAGE)
    } else if is_bento {
        view.background(theme::BENTO_PAGE)
    } else if is_brutal {
        view.background(theme::BRUTAL_PAGE)
    } else if is_tactile {
        view.background(theme::TACTILE_PAGE)
    } else if is_editorial {
        view.background(theme::EDITORIAL_PAGE)
    } else {
        view.background(theme::BENTO_PAGE)
    }
}

#[rn::component]
pub fn theme_panel(view: View, selected: bool,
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
        if selected {
            view.padding(15.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_ACCENT)
        } else {
            view.padding(15.0).background(theme::FROST_SURFACE).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
        }
    } else if is_smoked {
        if selected {
            view.padding(15.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_ACCENT)
        } else {
            view.padding(15.0).background(theme::SMOKED_SURFACE).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
        }
    } else if is_aurora {
        if selected {
            view.padding(15.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_ACCENT)
        } else {
            view.padding(15.0).background(theme::AURORA_SURFACE).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
        }
    } else if is_crystal {
        if selected {
            view.padding(15.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_ACCENT)
        } else {
            view.padding(15.0).background(theme::CRYSTAL_SURFACE).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
        }
    } else if is_liquid {
        if selected {
            view.padding(15.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_ACCENT)
        } else {
            view.padding(15.0).background(theme::LIQUID_SURFACE).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
        }
    } else if is_bento {
        if selected {
            view.padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
        } else {
            view.padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        }
    } else if is_brutal {
        if selected {
            view.padding(15.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_ACCENT)
        } else {
            view.padding(15.0).background(theme::BRUTAL_SURFACE).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
        }
    } else if is_tactile {
        if selected {
            view.padding(15.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_ACCENT)
        } else {
            view.padding(15.0).background(theme::TACTILE_SURFACE).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
        }
    } else if is_editorial {
        if selected {
            view.padding(15.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_ACCENT)
        } else {
            view.padding(15.0).background(theme::EDITORIAL_SURFACE).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
        }
    } else {
        if selected {
            view.padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_ACCENT)
        } else {
            view.padding(15.0).background(theme::BENTO_SURFACE).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
        }
    }
}

#[rn::component]
pub fn theme_hero(view: View,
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
        view.padding(18.0).gradient(theme::FROST_HERO_START, theme::FROST_HERO_END).corner_radius(22.0).border(1.0, theme::FROST_BORDER)
    } else if is_smoked {
        view.padding(18.0).gradient(theme::SMOKED_HERO_START, theme::SMOKED_HERO_END).corner_radius(24.0).border(1.0, theme::SMOKED_BORDER)
    } else if is_aurora {
        view.padding(18.0).gradient(theme::AURORA_HERO_START, theme::AURORA_HERO_END).corner_radius(24.0).border(1.0, theme::AURORA_BORDER)
    } else if is_crystal {
        view.padding(18.0).gradient(theme::CRYSTAL_HERO_START, theme::CRYSTAL_HERO_END).corner_radius(26.0).border(1.0, theme::CRYSTAL_BORDER)
    } else if is_liquid {
        view.padding(18.0).gradient(theme::LIQUID_HERO_START, theme::LIQUID_HERO_END).corner_radius(28.0).border(1.0, theme::LIQUID_BORDER)
    } else if is_bento {
        view.padding(18.0).gradient(theme::BENTO_HERO_START, theme::BENTO_HERO_END).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    } else if is_brutal {
        view.padding(18.0).gradient(theme::BRUTAL_HERO_START, theme::BRUTAL_HERO_END).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)
    } else if is_tactile {
        view.padding(18.0).gradient(theme::TACTILE_HERO_START, theme::TACTILE_HERO_END).corner_radius(24.0).border(1.0, theme::TACTILE_BORDER)
    } else if is_editorial {
        view.padding(18.0).gradient(theme::EDITORIAL_HERO_START, theme::EDITORIAL_HERO_END).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)
    } else {
        view.padding(18.0).gradient(theme::BENTO_HERO_START, theme::BENTO_HERO_END).corner_radius(18.0).border(1.0, theme::BENTO_BORDER)
    }
}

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
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::FROST_ON_ACCENT).padding(12.0).background(theme::FROST_ACCENT).corner_radius(14.0).border(1.0, theme::FROST_BORDER)).enabled(enabled).on_press(action)
    } else if is_smoked {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::SMOKED_ON_ACCENT).padding(12.0).background(theme::SMOKED_ACCENT).corner_radius(14.0).border(1.0, theme::SMOKED_BORDER)).enabled(enabled).on_press(action)
    } else if is_aurora {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::AURORA_ON_ACCENT).padding(12.0).background(theme::AURORA_ACCENT).corner_radius(14.0).border(1.0, theme::AURORA_BORDER)).enabled(enabled).on_press(action)
    } else if is_crystal {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::CRYSTAL_ON_ACCENT).padding(12.0).background(theme::CRYSTAL_ACCENT).corner_radius(14.0).border(1.0, theme::CRYSTAL_BORDER)).enabled(enabled).on_press(action)
    } else if is_liquid {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::LIQUID_ON_ACCENT).padding(12.0).background(theme::LIQUID_ACCENT).corner_radius(14.0).border(1.0, theme::LIQUID_BORDER)).enabled(enabled).on_press(action)
    } else if is_bento {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BENTO_ON_ACCENT).padding(12.0).background(theme::BENTO_ACCENT).corner_radius(12.0).border(1.0, theme::BENTO_BORDER)).enabled(enabled).on_press(action)
    } else if is_brutal {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BRUTAL_ON_ACCENT).padding(12.0).background(theme::BRUTAL_ACCENT).corner_radius(6.0).border(2.0, theme::BRUTAL_BORDER)).enabled(enabled).on_press(action)
    } else if is_tactile {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::TACTILE_ON_ACCENT).padding(12.0).background(theme::TACTILE_ACCENT).corner_radius(14.0).border(1.0, theme::TACTILE_BORDER)).enabled(enabled).on_press(action)
    } else if is_editorial {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::EDITORIAL_ON_ACCENT).padding(12.0).background(theme::EDITORIAL_ACCENT).corner_radius(8.0).border(1.0, theme::EDITORIAL_BORDER)).enabled(enabled).on_press(action)
    } else {
        pressable(text(label).font(theme::SMALL_LABEL).color(theme::BENTO_ON_ACCENT).padding(12.0).background(theme::BENTO_ACCENT).corner_radius(12.0).border(1.0, theme::BENTO_BORDER)).enabled(enabled).on_press(action)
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
