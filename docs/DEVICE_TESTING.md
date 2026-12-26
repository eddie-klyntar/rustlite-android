# RustLite device testing

## Current physical devices

| Device | Test role |
|---|---|
| Galaxy M01 Core | Low-memory and slower-GPU stress profile |
| Galaxy J7 Pro | Older Android and legacy compatibility |
| Galaxy A33 | Modern screen, insets and responsive layout |

## Smoke-test checklist

- [ ] App launches without a crash.
- [ ] Status bar icons and content do not overlap.
- [ ] Navigation bar does not cover the bottom navigation.
- [ ] Home, Apps and Settings navigation works.
- [ ] Every module tile opens its detail page.
- [ ] Appearance page loads all nine presets.
- [ ] Selecting a theme immediately updates the interface.
- [ ] Selected theme survives app restart.
- [ ] Performance profile and Reduce Motion survive app restart.
- [ ] Low-RAM device receives the reduced-effects profile.
- [ ] Text remains readable at larger system font scales.
- [ ] Portrait and landscape layouts remain usable.

## Useful ADB checks

```bash
adb shell dumpsys meminfo dev.rustlite.app
adb shell am start -W dev.rustlite.app/.MainActivity
adb shell getprop ro.build.version.sdk
adb shell getprop ro.product.cpu.abilist
```

Capture results separately for each device and compare cold starts, peak/idle memory and interaction smoothness. Do not infer performance from APK build success alone.
