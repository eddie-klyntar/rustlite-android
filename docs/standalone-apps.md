# Standalone application strategy

## Current v0.2 boundary

RustLite v0.2 remains a single suite shell. The Home, Apps and Settings surfaces provide one place to explore the product family, configure the shared appearance system, and inspect the six module concepts.

The Files, Text, Fetch, Audio, Reader and Tools entries are currently product previews. They are not yet six independently installable, feature-complete apps. The v0.2 completion work should not pretend otherwise.

## Intended product split

Each product should eventually ship as its own Android application with:

- A dedicated application ID, launcher entry, name and icon.
- Its own navigation graph, preferences and permissions.
- A focused feature set and release cadence.
- The same shared Rust capability layer where it is useful.
- Reusable Android presentation components without forcing the six products into one runtime shell.

The suite app can remain as an optional hub and discovery surface. It should not be a mandatory dependency for installing or using any individual product.

## Suggested workspace structure

The following is a target architecture, not a claim that these Gradle modules already exist:

```text
RustLite/
├── app-suite/              # Optional family hub
├── app-files/              # Standalone Files app
├── app-text/               # Standalone Text app
├── app-fetch/              # Standalone Fetch app
├── app-audio/              # Standalone Audio app
├── app-reader/             # Standalone Reader app
├── app-tools/              # Standalone Tools app
├── android-design-system/  # Shared Compose components and themes
└── native/rustlite-core/   # Shared Rust logic and JNI boundary
```

## Extraction rules

1. Move shared theme tokens, palette parsing, motion profiles and reusable controls into the design-system module before splitting screens.
2. Keep feature-specific permissions inside the relevant product. For example, the audio app should not request file-management permissions on behalf of the reader app.
3. Keep module functionality independent; avoid a shared monolithic activity that branches on a global module ID.
4. Reuse the Rust core as a library, not by copying Rust source into every application.
5. Keep the suite's links to standalone apps optional. A standalone product must work when the suite app is not installed.

## Sequencing

The v0.2 goal is a finished, coherent design and interaction foundation. The standalone app extraction should follow as its own architecture milestone, once the shared design system is stable and each product's functional scope is defined.
