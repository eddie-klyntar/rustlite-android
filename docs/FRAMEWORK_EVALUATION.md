# RustLite UI architecture evaluation

## Goal

Reduce hand-authored platform UI code while keeping the application native, lightweight and maintainable. RustLite must support both legacy ARMv7 devices and modern ARM64 phones.

## Working baseline: v0.1

The `main` branch contains the verified Kotlin/Jetpack Compose host with a Rust JNI library. It successfully built in GitHub Actions and was manually launched on a Galaxy M01 Core and Galaxy A33.

Keep this baseline available until an alternative passes CI and physical-device checks.

## v0.2 experiment: RealNative

The `v0.2-rust-first` branch evaluates [RealNative](https://realnative.dev/), an alpha framework that lets us author UI screens and application logic in Rust and generates native Jetpack Compose UI for Android. Rust application logic is connected through UniFFI; there is no WebView or JavaScript runtime.

This branch moves:
- Screen definitions and component composition into Rust.
- App catalogue, view models, events and theme definitions into Rust.
- Local appearance preferences into the Rust storage module.
- Android-specific lifecycle, permissions and platform adapters into a small native host.

The generated Android UI is still Jetpack Compose. The goal is to reduce handwritten Kotlin and centralise product UI/state in Rust—not to claim the Android app has no Kotlin code.

## Acceptance criteria before replacing the baseline

- Reproducible GitHub Actions build.
- Android 7 / API 24 compatibility.
- ARMv7 and ARM64 APK contents.
- Status-bar, navigation-bar and cutout safe-area correctness.
- Working Home, Apps, module detail and Settings navigation.
- Nine theme choices, with selection persisted across process restart.
- No expensive live blur required for the glass-inspired options.
- No material regression in cold start, memory, scroll smoothness or battery use on the M01 Core.
- Correct adaptive layout and touch/typography scaling on the Galaxy A33.
- UI changes remain maintainable without editing generated files.

## Decision

Do not merge the experiment into `main` merely because CI passes. Compare both branches on the same physical phones and retain the simpler architecture if the Rust-first path does not deliver a meaningful maintenance or performance benefit.
