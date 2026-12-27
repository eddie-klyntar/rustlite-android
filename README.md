# RustLite Android

**Modern, lightweight Android software. Built Rust-first.**

RustLite is an application ecosystem for devices across generations: from low-memory ARMv7 phones to modern ARM64 hardware.

> Remove waste, not features.

## v0.2 — Rust-first UI refactor

This branch experiments with [RealNative](https://realnative.dev/), an alpha framework that lets us author screens and application logic in Rust and generate native Jetpack Compose UI for Android.

- UI screen definitions and app state live in Rust.
- Android UI is generated as native Compose source at build time.
- Native navigation and platform controls are provided by the generated host app.
- Local appearance preferences use the Rust storage module.
- Nine complete visual directions are applied across the app with paired Light/Dark palettes.
- Kotlin is kept to the Android application entry point and platform-specific adapters.

RealNative is currently alpha; this branch is an architecture experiment and is not yet the production default.

## Visual identity

The default appearance is **Bento Minimal**: solid dark surfaces, deliberate typography, compact information hierarchy and a restrained violet accent.

The Appearance Studio offers nine complete visual directions, each with its own palette, typography, card geometry and Light/Dark colours:
1. Classic Frost — cool, airy blue-grey surfaces and rounded cards
2. Smoked Glass — graphite layers with muted blue highlights
3. Aurora Glass — deep navy, violet and arctic-cyan accents
4. Crystal Glass — pearl surfaces, crisp borders and violet details
5. Layered Liquid — expressive violet and lilac gradients
6. Bento Minimal — solid, purposeful surfaces and restrained violet
7. Neo Brutalist — cream, ink, hard edges and confident orange
8. Tactile Soft 3D — soft neutral surfaces with gentle depth
9. Editorial Minimal — warm paper tones and restrained terracotta

The glass-inspired directions use lightweight layered surfaces. Heavy live blur is not required, so older devices remain first-class targets.

## Device and Android targets

- Minimum Android: 7.0 / API 24
- Compile SDK: API 37.2 (Android 17 QPR2)
- Target SDK: API 36 (runtime behavior opt-in remains separate)
- ABIs: ARMv7 (armeabi-v7a), ARM64 (arm64-v8a), x86 and x86_64

The same app is intended to adapt across older 1–2 GB phones and newer 6–12 GB devices. Physical-device profiling remains required.

## Build in CI

GitHub Actions installs Rust, Android SDK/NDK, RealNative CLI and Gradle, then:

1. Generates the native host projects.
2. Validates the Rust-authored UI.
3. Builds the Rust Android libraries for ARMv7, ARM64, x86 and x86_64.
4. Assembles the debug APK.
5. Uploads the APK as a workflow artifact.

## Current scope

The dashboard, module navigation, module detail pages, system colour-scheme selection and local preset persistence are functional. All nine visual directions apply across Home, Apps, module details, Settings and Text through static palette tokens selected by Rust view-model flags. Every direction has separate Light and Dark values, typography, surface colours, accents and card geometry. Text is the first usable product module: it creates, opens, edits, saves and deletes local plain-text files; imports and exports through native Android document pickers; shares text; and keeps recoverable drafts when the editor loses focus. Files, Fetch, Audio, Reader and Tools remain separate product milestones.

## Status

Experimental v0.2 branch. Do not merge into main until CI and physical-device validation are complete.
