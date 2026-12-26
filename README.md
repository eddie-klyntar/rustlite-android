# RustLite Android

Modern, lightweight Android applications built with Rust and native platform technologies.

**Project principle:** Remove waste, not features.

## First milestone — v0.1

The initial build establishes:
- A native Android application shell with a modern RustLite dashboard.
- A small Rust shared library called through JNI.
- A GitHub Actions workflow that builds a debug APK for ARM64 and 32-bit ARM.
- A baseline suitable for testing on older Android hardware.

## Technology

- Kotlin + Jetpack Compose for the Android UI and platform integration.
- Rust for portable application logic, exposed through JNI.
- Gradle and Android SDK/NDK for Android packaging.
- GitHub Actions for repeatable CI builds.

Framework choices remain per-application; this repository is the first Android app foundation, not a commitment to one UI framework for the entire ecosystem.

## Build

The CI workflow installs the Android SDK/NDK and Rust Android targets, builds the Rust shared library, then packages the Android app.

The generated debug APK is uploaded as a GitHub Actions artifact.

## Compatibility target

The initial app targets Android 7.0 (API 24) and builds ARM64 (`arm64-v8a`) and 32-bit ARM (`armeabi-v7a`) native libraries. Actual compatibility and performance must be verified on physical devices.

## Status

Early development. Not a production release.

## CI

Pushes to `main` and pull requests run the Android CI workflow. The workflow publishes a debug APK artifact when the build succeeds.
