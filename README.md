# RustLite Android

Modern Android software that respects limited hardware without compromising on design or useful features.

**Project principle: Remove waste, not features.**

## v0.2 — Design and architecture refactor

This release replaces the starter-style dashboard with a custom RustLite interface, a persistent nine-style appearance system, working navigation, adaptive device profiles and a Rust-owned catalog/token layer.

### What's included

- Custom RustLite visual identity and launcher icon.
- Working Home, Apps, Settings, Appearance, About and module-detail navigation.
- Nine appearance presets: Classic Frosted, Smoked Dark, Aurora Glass, Crystal Clear, Layered Liquid, Bento Minimal, Neo-Brutalist, Tactile Soft 3D and Editorial Minimal.
- Theme catalog, palette tokens and app catalog owned by the Rust core and exposed through JNI.
- Persistent appearance and performance preferences.
- Edge-to-edge layout with safe drawing insets and display-cutout handling.
- Low-memory fallback that avoids expensive blur and reduces decorative effects.
- ARMv7, ARM64 and x86_64 native build targets.
- Android API 24 minimum, API 37 compile SDK and API 36 target SDK.

The glass presets use restrained translucent layers rather than live backdrop blur. This keeps the visual language available without making a blur pipeline mandatory on low-memory devices.

## Architecture

- **Rust core:** theme catalog, palette tokens, module catalog and device-profile decisions.
- **Android host:** lifecycle, system bars, permissions and platform integration.
- **UI layer:** a custom component system with no Material 3 widgets; Compose Foundation is currently used as the native drawing/input host while the Rust-authored UI experiment is evaluated separately.

Frameworks are selected per product requirement. The project is not committed to one universal UI framework.

## Build

The GitHub Actions workflow:
1. Runs Rust formatting, unit tests and Clippy.
2. Installs Android SDK/NDK and Rust Android targets.
3. Builds Rust shared libraries for ARMv7, ARM64 and x86_64.
4. Packages a debug APK and uploads it as an artifact.

## Compatibility strategy

- Minimum: Android 7.0 / API 24.
- Modern compile SDK: API 37.
- Target SDK: API 36.
- Device profiles adapt decorative effects to memory class and Android low-RAM device classification.

The Galaxy M01 Core remains the low-memory stress device. The Galaxy J7 Pro covers older Android compatibility, while the Galaxy A33 validates modern screen dimensions, system insets and adaptive presentation.

## Status

Early development. v0.2 is a functional interface foundation; the individual Files, Text, Fetch, Audio, Reader and Tools products are still separate implementation milestones.
