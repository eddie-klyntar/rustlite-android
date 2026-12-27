# RustLite device testing

## Current physical devices

| Device | Test role | Current baseline |
|---|---|---|
| Galaxy M01 Core | Low-memory and slower-GPU stress profile | v0.1 launched successfully |
| Galaxy J7 Pro | Older Android and legacy compatibility | Available for testing |
| Galaxy A33 | Modern screen, insets and responsive layout | v0.1 launched successfully |

## Smoke-test checklist

- [ ] App launches without a crash.
- [ ] Status bar icons and content do not overlap.
- [ ] Navigation bar does not cover bottom navigation.
- [ ] Home, Apps and Settings navigation works.
- [ ] Every module tile opens its detail page.
- [ ] Appearance page loads all nine presets.
- [ ] All nine visual directions change page, surface, accent, typography and card geometry.
- [ ] Each visual direction has a readable Light and Dark variant.
- [ ] Selecting a theme immediately updates Home, Apps, Settings, module details and Text.
- [ ] Selected theme survives app restart.
- [ ] Text can create, edit, save, reopen and delete TXT/SRT/LOG/CSV files.
- [ ] Text import/export invokes Android's native document picker.
- [ ] Text recovery draft survives leaving the editor and process recreation after a blur event.
- [ ] System / Light / Dark choice behaves as expected.
- [ ] Text remains readable at larger system font scales.
- [ ] Portrait and landscape layouts remain usable.
- [ ] No unwanted blur or transparency effects are forced on low-end hardware.

## Useful ADB checks

```bash
adb shell dumpsys meminfo dev.rustlite.app
adb shell am start -W dev.rustlite.app/.MainActivity
adb shell getprop ro.build.version.sdk
adb shell getprop ro.product.cpu.abilist
```

Capture results separately for each device and compare cold starts, peak/idle memory and interaction smoothness. Do not infer performance from APK build success alone.

The v0.2 experimental package must be evaluated independently; a successful v0.1 install does not prove compatibility or performance for the new UI stack.
