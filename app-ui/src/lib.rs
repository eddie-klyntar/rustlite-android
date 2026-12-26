//! Rust-authored RustLite screens. RealNative generates native Android Compose UI.
use app_logic::{
    Apps, AppsEvent, Home, HomeEvent, HomeVm, ModuleDetail, ModuleDetailVm,
    ModuleEvent, Settings, SettingsEvent, SettingsVm,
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
    ui.background_color(theme::PAGE);
    ui.on_appear(ui.send(HomeEvent::Refresh));
    list(&vm.modules, |item| {
        pressable(
            vstack![
                hstack![
                    text(&item.symbol).font(theme::ICON).color(theme::MODULE_ACCENT)
                        .padding(9.0)
                        .background(theme::SURFACE_ALT)
                        .corner_radius(10.0),
                    text("↗").font(theme::SMALL_LABEL).color(theme::MUTED).flex(1.0),
                ].align(Align::Center),
                text(&item.name).font(theme::CARD_TITLE).color(theme::TEXT),
                text(&item.description).font(theme::CAPTION).color(theme::MUTED),
            ]
            .gap(10.0)
            .padding(14.0)
            .background(theme::SURFACE)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::BORDER)
        )
        .on_press(ui.push_with(module_detail, &item.id))
    })
    .columns(2)
    .column_gap(12.0)
    .row_gap(12.0)
    .content_padding(18.0)
    .header(
        vstack![
            hstack![
                vstack![
                    text("RUSTLITE / 02").font(theme::EYEBROW).color(theme::ACCENT),
                    text("Make room\nfor more.").font(theme::DISPLAY).color(theme::TEXT),
                ].gap(5.0).flex(1.0),
                pressable(
                    text("SETTINGS").font(theme::SMALL_LABEL).color(theme::ACCENT)
                        .padding(12.0)
                        .background(theme::SURFACE_ALT)
                        .corner_radius(12.0)
                ).on_press(ui.push(settings)),
            ].align(Align::Center),
            text("A lighter software suite, designed to respect the hardware you already own.")
                .font(theme::BODY).color(theme::MUTED),
            vstack![
                text("BUILT FOR THE LONG RUN").font(theme::EYEBROW).color(theme::HERO_LABEL),
                text("Less overhead.\nMore possibility.").font(theme::HERO).color(theme::HERO_TEXT),
                text("RUST CORE  ·  NATIVE ANDROID  ·  OFFLINE FIRST")
                    .font(theme::TINY).color(theme::HERO_MUTED),
            ]
            .gap(8.0)
            .padding(18.0)
            .gradient(theme::HERO_START, theme::HERO_END)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::BORDER),
            hstack![
                text("THE COLLECTION").font(theme::EYEBROW).color(theme::MUTED).flex(1.0),
                text("06 MODULES").font(theme::EYEBROW).color(theme::ACCENT),
            ].padding_v(4.0),
        ]
        .gap(16.0)
        .padding_h(18.0)
        .padding_v(20.0)
        .background(theme::PAGE)
    )
    .footer(
        vstack![
            text("REMOVE WASTE, NOT FEATURES.").font(theme::EYEBROW).color(theme::ACCENT),
            text("Built with Rust. Integrated with Android. Tuned for more than one generation of hardware.")
                .font(theme::CAPTION).color(theme::MUTED),
            hstack![
                text("SAVED PRESET").font(theme::TINY).color(theme::MUTED),
                text(&vm.style_name).font(theme::TINY).color(theme::ACCENT),
            ].gap(6.0),
        ]
        .gap(7.0)
        .padding(18.0)
        .background(theme::PAGE)
    )
    .background(theme::PAGE)
}

#[rn::screen(logic = Apps)]
pub fn apps(vm: &HomeVm, ui: &Ui<AppsEvent>) -> View {
    ui.background_color(theme::PAGE);
    ui.on_appear(ui.send(AppsEvent::Refresh));
    list(&vm.modules, |item| {
        pressable(
            hstack![
                vstack![
                    text(&item.symbol).font(theme::ICON).color(theme::MODULE_ACCENT),
                ]
                .justify(Justify::Center)
                .align(Align::Center)
                .width(44.0).height(44.0)
                .background(theme::SURFACE_ALT)
                .corner_radius(12.0),
                vstack![
                    text(&item.name).font(theme::CARD_TITLE).color(theme::TEXT),
                    text(&item.description).font(theme::CAPTION).color(theme::MUTED),
                ].gap(4.0).flex(1.0),
                text("›").font(theme::HEADLINE).color(theme::ACCENT),
            ]
            .gap(12.0)
            .align(Align::Center)
            .padding(14.0)
            .background(theme::SURFACE)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::BORDER)
        )
        .on_press(ui.push_with(module_detail, &item.id))
    })
    .content_padding(18.0)
    .separator(vstack![].height(10.0))
    .header(
        vstack![
            text("THE SUITE").font(theme::EYEBROW).color(theme::ACCENT),
            text("One home. Six focused tools.").font(theme::DISPLAY).color(theme::TEXT),
            text("Each module will be developed around a real use case, not bundled just to inflate the feature list.")
                .font(theme::BODY).color(theme::MUTED),
        ].gap(10.0).padding(20.0).background(theme::PAGE)
    )
    .background(theme::PAGE)
}

#[rn::screen(logic = ModuleDetail)]
pub fn module_detail(vm: &ModuleDetailVm, ui: &Ui<ModuleEvent>) -> View {
    ui.background_color(theme::PAGE);
    ui.title(&vm.name);
    scroll(
        vstack![
            text(&vm.category).font(theme::EYEBROW).color(theme::ACCENT),
            text(&vm.name).font(theme::DISPLAY).color(theme::TEXT),
            text(&vm.description).font(theme::BODY).color(theme::MUTED),
            text(&vm.status).font(theme::TINY).color(theme::ACCENT)
                .padding(10.0)
                .background(theme::SURFACE_ALT)
                .corner_radius(8.0),
            text("PLANNED CAPABILITIES").font(theme::EYEBROW).color(theme::MUTED),
            each(&vm.features, |feature| {
                hstack![
                    text("•").font(theme::HEADLINE).color(theme::ACCENT),
                    vstack![
                        text(&feature.title).font(theme::CARD_TITLE).color(theme::TEXT),
                        text(&feature.detail).font(theme::CAPTION).color(theme::MUTED),
                    ].gap(4.0).flex(1.0),
                ]
                .gap(12.0)
                .padding(14.0)
                .background(theme::SURFACE)
                .corner_radius(theme::CARD_RADIUS)
                .border(theme::CARD_BORDER_WIDTH, theme::BORDER)
            }),
            vstack![
                text("THIS MODULE IS NOT IMPLEMENTED YET").font(theme::SMALL_LABEL).color(theme::TEXT),
                text("The navigation is live; the actual file, editor, media or utility engine will arrive in its own development milestone.")
                    .font(theme::CAPTION).color(theme::MUTED),
            ]
            .gap(8.0)
            .padding(16.0)
            .background(theme::SURFACE)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::BORDER),
            button("Back to the suite").on_press(ui.pop()),
        ]
        .gap(16.0)
        .padding(20.0)
        .background(theme::PAGE)
    )
    .flex(1.0)
}

#[rn::screen(logic = Settings)]
pub fn settings(vm: &SettingsVm, ui: &Ui<SettingsEvent>) -> View {
    ui.background_color(theme::PAGE);
    list(&vm.styles, |style| {
        pressable(
            vstack![
                hstack![
                    vstack![
                        text(&style.group).font(theme::TINY).color(theme::ACCENT),
                        text(&style.name).font(theme::CARD_TITLE).color(theme::TEXT),
                    ].gap(4.0).flex(1.0),
                    if style.selected {
                        text("ACTIVE").font(theme::TINY).color(theme::ACCENT)
                    } else {
                        text("APPLY").font(theme::TINY).color(theme::MUTED)
                    },
                ].align(Align::Center),
                text(&style.description).font(theme::CAPTION).color(theme::MUTED),
                if style.is_classic_frost {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_FROST).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_smoked_glass {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_SMOKED).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_aurora_glass {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_AURORA).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_crystal_glass {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_CRYSTAL).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_layered_liquid {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_LIQUID).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_bento_minimal {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_BENTO).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_neo_brutalist {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_BRUTAL).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else if style.is_tactile_soft_3d {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_TACTILE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                } else {
                    hstack![
                        vstack![].width(34.0).height(8.0).background(theme::PREVIEW_EDITORIAL).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::SURFACE).corner_radius(4.0),
                        vstack![].width(34.0).height(8.0).background(theme::PAGE).corner_radius(4.0),
                    ].gap(7.0)
                },
            ]
            .gap(10.0)
            .padding(15.0)
            .background(theme::SURFACE)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::ACCENT)
        )
        .on_press(ui.send(SettingsEvent::ChooseStyle(style.id)))
    })
    .content_padding(18.0)
    .separator(vstack![].height(10.0))
    .header(
        vstack![
            text("APPEARANCE STUDIO").font(theme::EYEBROW).color(theme::ACCENT),
            text("Make it yours.").font(theme::DISPLAY).color(theme::TEXT),
            text("Choose a visual direction. Your selection is saved locally. The current screen palette uses the Bento base while full preset rendering is being integrated.")
                .font(theme::BODY).color(theme::MUTED),
            vstack![
                text("SAVED PRESET").font(theme::TINY).color(theme::MUTED),
                text(&vm.current_style).font(theme::CARD_TITLE).color(theme::TEXT),
            ]
            .gap(5.0)
            .padding(14.0)
            .background(theme::SURFACE)
            .corner_radius(theme::CARD_RADIUS)
            .border(theme::CARD_BORDER_WIDTH, theme::BORDER),
            text("SYSTEM APPEARANCE").font(theme::EYEBROW).color(theme::MUTED),
            hstack![
                button("System").on_press(ui.set_color_scheme(ColorScheme::System)).flex(1.0),
                button("Light").on_press(ui.set_color_scheme(ColorScheme::Light)).flex(1.0),
                button("Dark").on_press(ui.set_color_scheme(ColorScheme::Dark)).flex(1.0),
            ].gap(8.0),
            text("NINE VISUAL DIRECTIONS").font(theme::EYEBROW).color(theme::MUTED),
            text("The five glass-inspired directions use lightweight layered surfaces; live blur is intentionally not required for older devices.")
                .font(theme::CAPTION).color(theme::MUTED),
        ]
        .gap(13.0)
        .padding(20.0)
        .background(theme::PAGE)
    )
    .footer(
        vstack![
            text("RUSTLITE  ·  VERSION 0.2.0").font(theme::TINY).color(theme::MUTED),
            text("Appearance settings are stored locally using the Rust storage module.")
                .font(theme::CAPTION).color(theme::MUTED),
            button("Reset visual style").on_press(ui.send(SettingsEvent::ResetStyle)),
        ]
        .gap(8.0)
        .padding(20.0)
        .background(theme::PAGE)
    )
    .background(theme::PAGE)
}
