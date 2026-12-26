//! Rust-authored RustLite screens. RealNative generates native Android Compose UI.
use app_logic::{
    Apps, AppsEvent, FeatureRow, Home, HomeEvent, HomeVm, ModuleDetail, ModuleDetailVm,
    ModuleEvent, ModuleRow, Settings, SettingsEvent, SettingsVm, ThemeChoiceVm,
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
    list(&vm.modules, |item| module_tile(item, vm, ui))
        .columns(2)
        .column_gap(12.0)
        .row_gap(12.0)
        .content_padding(18.0)
        .header(
            vstack![
                hstack![
                    vstack![
                        text("RUSTLITE / 02").font(theme::EYEBROW).color(rgb(vm.accent_color)),
                        text("Make room\nfor more.").font(theme::DISPLAY).color(rgb(vm.text_color)),
                    ].gap(5.0).flex(1.0),
                    pressable(
                        text("SETTINGS").font(theme::SMALL_LABEL).color(rgb(vm.accent_color))
                            .padding(12.0)
                            .background(rgb(vm.surface_alt_color))
                            .corner_radius(12.0)
                    ).on_press(ui.push(settings)),
                ].align(Align::Center),
                text("A lighter software suite, designed to respect the hardware you already own.")
                    .font(theme::BODY).color(rgb(vm.muted_color)),
                vstack![
                    text("BUILT FOR THE LONG RUN").font(theme::EYEBROW).color(rgb(0xE4D7FF)),
                    text("Less overhead.\nMore possibility.").font(theme::HERO).color(rgb(0xFFFFFF)),
                    text("RUST CORE  ·  NATIVE ANDROID  ·  OFFLINE FIRST")
                        .font(theme::TINY).color(rgb(0xD7CBEA)),
                ]
                .gap(8.0)
                .padding(18.0)
                .gradient(rgb(vm.hero_start_color), rgb(vm.hero_end_color))
                .corner_radius(vm.radius)
                .border(vm.border_width, rgb(vm.border_color)),
                hstack![
                    text("THE COLLECTION").font(theme::EYEBROW).color(rgb(vm.muted_color)).flex(1.0),
                    text("06 MODULES").font(theme::EYEBROW).color(rgb(vm.accent_color)),
                ].padding_v(4.0),
            ]
            .gap(16.0)
            .padding_h(18.0)
            .padding_v(20.0)
            .background(rgb(vm.page_color))
        )
        .footer(
            vstack![
                text("REMOVE WASTE, NOT FEATURES.").font(theme::EYEBROW).color(rgb(vm.accent_color)),
                text("Built with Rust. Integrated with Android. Tuned for more than one generation of hardware.")
                    .font(theme::CAPTION).color(rgb(vm.muted_color)),
                hstack![
                    text("CURRENT STYLE").font(theme::TINY).color(rgb(vm.muted_color)),
                    text(&vm.style_name).font(theme::TINY).color(rgb(vm.accent_color)),
                ].gap(6.0),
            ]
            .gap(7.0)
            .padding(18.0)
            .background(rgb(vm.page_color))
        )
        .background(rgb(vm.page_color))
}

#[rn::component]
pub fn module_tile(item: &ModuleRow, vm: &HomeVm, _ui: &Ui<HomeEvent>) -> View {
    pressable(
        vstack![
            hstack![
                text(&item.symbol).font(theme::ICON).color(rgb(item.accent_color))
                    .padding(9.0)
                    .background(rgb(vm.surface_alt_color))
                    .corner_radius(10.0),
                text("↗").font(theme::SMALL_LABEL).color(rgb(vm.muted_color)).flex(1.0),
            ].align(Align::Center),
            text(&item.name).font(theme::CARD_TITLE).color(rgb(vm.text_color)),
            text(&item.description).font(theme::CAPTION).color(rgb(vm.muted_color)),
        ]
        .gap(10.0)
        .padding(14.0)
        .background(rgb(vm.surface_color))
        .corner_radius(vm.radius)
        .border(vm.border_width, rgb(vm.border_color))
    )
    .on_press(ui.push_with(module_detail, &item.id))
}

#[rn::screen(logic = Apps)]
pub fn apps(vm: &HomeVm, ui: &Ui<AppsEvent>) -> View {
    list(&vm.modules, |item| {
        pressable(
            hstack![
                text(&item.symbol).font(theme::ICON).color(rgb(item.accent_color))
                    .width(44.0).height(44.0)
                    .background(rgb(vm.surface_alt_color))
                    .corner_radius(12.0)
                    .align(Align::Center),
                vstack![
                    text(&item.name).font(theme::CARD_TITLE).color(rgb(vm.text_color)),
                    text(&item.description).font(theme::CAPTION).color(rgb(vm.muted_color)),
                ].gap(4.0).flex(1.0),
                text("›").font(theme::HEADLINE).color(rgb(vm.accent_color)),
            ]
            .gap(12.0)
            .align(Align::Center)
            .padding(14.0)
            .background(rgb(vm.surface_color))
            .corner_radius(vm.radius)
            .border(vm.border_width, rgb(vm.border_color))
        )
        .on_press(ui.push_with(module_detail, &item.id))
    })
    .content_padding(18.0)
    .separator(vstack![].height(10.0))
    .header(
        vstack![
            text("THE SUITE").font(theme::EYEBROW).color(rgb(vm.accent_color)),
            text("One home. Six focused tools.").font(theme::DISPLAY).color(rgb(vm.text_color)),
            text("Each module will be developed around a real use case, not bundled just to inflate the feature list.")
                .font(theme::BODY).color(rgb(vm.muted_color)),
        ].gap(10.0).padding(20.0).background(rgb(vm.page_color))
    )
    .background(rgb(vm.page_color))
}

#[rn::screen(logic = ModuleDetail)]
pub fn module_detail(vm: &ModuleDetailVm, ui: &Ui<ModuleEvent>) -> View {
    ui.title(&vm.name);
    scroll(
        vstack![
            text(&vm.category).font(theme::EYEBROW).color(rgb(vm.accent_color)),
            text(&vm.name).font(theme::DISPLAY).color(rgb(vm.text_color)),
            text(&vm.description).font(theme::BODY).color(rgb(vm.muted_color)),
            text(&vm.status).font(theme::TINY).color(rgb(vm.accent_color))
                .padding(10.0)
                .background(rgb(vm.surface_alt_color))
                .corner_radius(8.0),
            text("PLANNED CAPABILITIES").font(theme::EYEBROW).color(rgb(vm.muted_color)),
            each(&vm.features, |feature| feature_row(feature, vm)),
            vstack![
                text("THIS MODULE IS NOT IMPLEMENTED YET").font(theme::SMALL_LABEL).color(rgb(vm.text_color)),
                text("The navigation is live; the actual file, editor, media or utility engine will arrive in its own development milestone.")
                    .font(theme::CAPTION).color(rgb(vm.muted_color)),
            ]
            .gap(8.0)
            .padding(16.0)
            .background(rgb(vm.surface_color))
            .corner_radius(vm.radius)
            .border(vm.border_width, rgb(vm.border_color)),
            button("Back to the suite").on_press(ui.pop()),
        ]
        .gap(16.0)
        .padding(20.0)
        .background(rgb(vm.page_color))
    )
    .flex(1.0)
}

#[rn::component]
pub fn feature_row(feature: &FeatureRow, vm: &ModuleDetailVm) -> View {
    hstack![
        text("•").font(theme::HEADLINE).color(rgb(vm.accent_color)),
        vstack![
            text(&feature.title).font(theme::CARD_TITLE).color(rgb(vm.text_color)),
            text(&feature.detail).font(theme::CAPTION).color(rgb(vm.muted_color)),
        ].gap(4.0).flex(1.0),
    ]
    .gap(12.0)
    .padding(14.0)
    .background(rgb(vm.surface_color))
    .corner_radius(vm.radius)
    .border(vm.border_width, rgb(vm.border_color))
}

#[rn::screen(logic = Settings)]
pub fn settings(vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    list(&vm.styles, |style| theme_choice(style, vm, ui))
        .content_padding(18.0)
        .separator(vstack![].height(10.0))
        .header(
            vstack![
                text("APPEARANCE STUDIO").font(theme::EYEBROW).color(rgb(vm.accent_color)),
                text("Make it yours.").font(theme::DISPLAY).color(rgb(vm.text_color)),
                text("Choose a visual direction. Your selection is stored on this device.")
                    .font(theme::BODY).color(rgb(vm.muted_color)),
                vstack![
                    text("CURRENT STYLE").font(theme::TINY).color(rgb(vm.muted_color)),
                    text(&vm.current_style).font(theme::CARD_TITLE).color(rgb(vm.text_color)),
                ]
                .gap(5.0)
                .padding(14.0)
                .background(rgb(vm.surface_color))
                .corner_radius(vm.radius)
                .border(vm.border_width, rgb(vm.border_color)),
                text("SYSTEM APPEARANCE").font(theme::EYEBROW).color(rgb(vm.muted_color)),
                hstack![
                    button("System").on_press(ui.set_color_scheme(ColorScheme::System)).flex(1.0),
                    button("Light").on_press(ui.set_color_scheme(ColorScheme::Light)).flex(1.0),
                    button("Dark").on_press(ui.set_color_scheme(ColorScheme::Dark)).flex(1.0),
                ].gap(8.0),
                text("NINE VISUAL DIRECTIONS").font(theme::EYEBROW).color(rgb(vm.muted_color)),
                text("The five glass-inspired directions use lightweight layered surfaces; live blur is intentionally not required for older devices.")
                    .font(theme::CAPTION).color(rgb(vm.muted_color)),
            ]
            .gap(13.0)
            .padding(20.0)
            .background(rgb(vm.page_color))
        )
        .footer(
            vstack![
                text("RUSTLITE  ·  VERSION 0.2.0").font(theme::TINY).color(rgb(vm.muted_color)),
                text("Appearance settings are stored locally using the Rust storage module.")
                    .font(theme::CAPTION).color(rgb(vm.muted_color)),
                button("Reset visual style").on_press(ui.send(SettingsEvent::ResetStyle)),
            ]
            .gap(8.0)
            .padding(20.0)
            .background(rgb(vm.page_color))
        )
        .background(rgb(vm.page_color))
}

#[rn::component]
pub fn theme_choice(style: &ThemeChoiceVm, vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    pressable(
        vstack![
            hstack![
                vstack![
                    text(&style.group).font(theme::TINY).color(rgb(style.accent_color)),
                    text(&style.name).font(theme::CARD_TITLE).color(rgb(vm.text_color)),
                ].gap(4.0).flex(1.0),
                if style.selected {
                    text("ACTIVE").font(theme::TINY).color(rgb(style.accent_color))
                } else {
                    text("APPLY").font(theme::TINY).color(rgb(vm.muted_color))
                },
            ].align(Align::Center),
            text(&style.description).font(theme::CAPTION).color(rgb(vm.muted_color)),
            hstack![
                vstack![].width(34.0).height(8.0).background(rgb(style.accent_color)).corner_radius(4.0),
                vstack![].width(34.0).height(8.0).background(rgb(style.surface_color)).corner_radius(4.0),
                vstack![].width(34.0).height(8.0).background(rgb(vm.page_color)).corner_radius(4.0),
            ].gap(7.0),
        ]
        .gap(10.0)
        .padding(15.0)
        .background(rgb(vm.surface_color))
        .corner_radius(vm.radius)
        .border(vm.border_width, rgb(style.accent_color))
    )
    .on_press(ui.send(SettingsEvent::ChooseStyle(style.id)))
}
