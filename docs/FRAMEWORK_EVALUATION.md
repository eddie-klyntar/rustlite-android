# Rust-authored UI framework evaluation

## Goal

Reduce hand-authored platform UI code without adding a heavy runtime, WebView or custom rendering engine to every RustLite application.

## Current v0.2 decision

The tested Android host remains in place for this release. The UI is intentionally built from a small custom component layer rather than Material 3 widgets. Theme definitions, palette tokens and module metadata are owned by the Rust core.

This is a transition step, not a decision to make Kotlin the long-term product architecture.

## Candidate: RealNative

RealNative is being evaluated as a separate Rust-authored UI option. It generates Jetpack Compose and SwiftUI source from a Rust UI subset and routes application logic through UniFFI. Its published documentation currently labels the framework alpha.

Before adoption, a proof of concept must:
- Build reproducibly in GitHub Actions.
- Keep Android 7 / API 24 compatibility.
- Expose the interactions and layout primitives needed by RustLite.
- Pass M01 Core and J7 Pro smoke tests.
- Avoid increasing startup time or memory use materially against the v0.2 baseline.
- Demonstrate that UI changes can be maintained without generated-source drift.

Do not replace the working production path until those checks pass.
