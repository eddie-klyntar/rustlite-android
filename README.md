<p align="center"><img src="branding/hero.svg" alt="RustLite Android custom hero banner" width="100%" /></p>

<div align="center">
  <h1><img src="branding/logo.svg" width="48" height="48" alt="" /> RustLite Android</h1>
  <p><strong>A Rust-backed Android interface foundation exploring lightweight, adaptive software for constrained hardware.</strong></p>
  <img alt="Platform: Android" src="https://img.shields.io/badge/Platform-Android-3DDC84?style=for-the-badge&logo=android&logoColor=white" />
  <img alt="Stack: Rust" src="https://img.shields.io/badge/Stack-Rust-000000?style=for-the-badge&logo=rust&logoColor=white" />
  <img alt="Stack: Jetpack Compose" src="https://img.shields.io/badge/Stack-Jetpack%20Compose-4285F4?style=for-the-badge" />
  <img alt="Status: v0.2 foundation" src="https://img.shields.io/badge/Status-v0.2%20foundation-8957E5?style=for-the-badge" />
  <img alt="GitHub stars" src="https://img.shields.io/github/stars/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="Open issues" src="https://img.shields.io/github/issues/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="Last commit" src="https://img.shields.io/github/last-commit/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="GitHub forks" src="https://img.shields.io/github/forks/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="GitHub watchers" src="https://img.shields.io/github/watchers/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="Top language" src="https://img.shields.io/github/languages/top/eddie-klyntar/rustlite-android?style=flat-square" />
  <img alt="Monthly commit activity" src="https://img.shields.io/github/commit-activity/m/eddie-klyntar/rustlite-android?style=flat-square" />
</div>

<p align="center"><img src="branding/project-map.svg" alt="RUSTLITE ANDROID project profile infographic" width="100%" /></p>


---

## Lightweight architecture

RustLite explores a split where the Rust core owns reusable product data and decisions, while Android provides lifecycle and platform integration and Compose supplies the current drawing/input host.

```mermaid
flowchart TD
 A[Android host and lifecycle] --> B[Compose drawing and input]
 B --> C[JNICALL bridge]
 C --> D[Rust core]
 D --> E[Theme and palette registry]
 D --> F[Module catalogue]
 D --> G[Device-profile decisions]
 H[Saved preferences] --> A
```

### v0.2 foundation snapshot

| Area | Current foundation |
|---|---|
| Visual languages | Nine authored presets |
| Navigation | Home, Apps, Settings, Appearance, About and module detail |
| Launcher identity | Nine selectable launcher icons |
| Device adaptation | Low-memory fallback and adaptive profiles |
| Native targets | ARMv7, ARM64 and x86_64 |
| Minimum Android | API 24 |

### Honest maturity boundary

The six module entries are previews in the suite shell, not six completed standalone applications. The current milestone is an interface and architecture foundation; standalone product work is tracked separately in the linked strategy document.


Modern Android software that respects limited hardware without compromising on design or useful features.

**Project principle: Remove waste, not features.**

## v0.2 — Design and architecture refactor

This release replaces the starter-style dashboard with a custom RustLite interface, a persistent nine-style appearance system, working navigation, adaptive device profiles and a Rust-owned catalog/token layer.

### What's included

- Custom RustLite visual identity and launcher icon.
- Working Home, Apps, Settings, Appearance, About and module-detail navigation.
- Nine distinct visual-language presets: each has its own typography, card treatment, layout rhythm, icon language and motion profile authored in Rust.
- Compact floating Home / Apps / Settings navigation with theme-aware surfaces and animated selection.
- Nine individually designed adaptive launcher icons, selectable independently from the active interface theme.
- Theme catalog, palette and visual-language tokens, and app catalog owned by the Rust core and exposed through JNI.
- Normalized newline handling for native theme and module catalogs, with regression coverage for newline-delimited records.
- Persistent appearance, performance, motion and launcher-icon preferences.
- Edge-to-edge layout with safe drawing insets and display-cutout handling.
- Low-memory fallback that avoids expensive blur and reduces decorative effects.
- ARMv7, ARM64 and x86_64 native build targets.
- Android API 24 minimum, API 37 compile SDK and API 36 target SDK.

The glass presets use restrained translucent layers rather than live backdrop blur. This keeps the visual language available without making a blur pipeline mandatory on low-memory devices. Every preset also changes more than palette and corner radius: the Rust theme contract controls typography, surfaces, layout, icon drawing and transition behavior.

The six module entries remain previews in the v0.2 suite shell; they are not yet standalone, feature-complete products. See [the standalone application strategy](docs/standalone-apps.md) for the planned separation.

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
