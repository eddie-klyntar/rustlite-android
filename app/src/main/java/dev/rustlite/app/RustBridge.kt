package dev.rustlite.app

import androidx.compose.ui.graphics.Color

internal data class RustTheme(
    val id: String,
    val name: String,
    val background: Color,
    val surface: Color,
    val raised: Color,
    val accent: Color,
    val text: Color,
    val muted: Color,
    val border: Color,
    val mode: String,
    val radius: Int,
    val fontStyle: String,
    val cardStyle: String,
    val layoutStyle: String,
    val iconStyle: String,
    val motionStyle: String
)

internal data class ThemeInfo(val id: String, val name: String, val description: String)

internal data class AppModule(
    val id: String,
    val name: String,
    val tagline: String,
    val description: String,
    val glyph: String
)

internal object RustBridge {
    private val loaded: Boolean = runCatching {
        System.loadLibrary("rustlite_core")
    }.isSuccess

    fun status(): String =
        if (loaded) runCatching { nativeEngineStatus() }.getOrDefault("Rust core loaded")
        else "Rust core unavailable — fallback mode"

    fun themes(): List<ThemeInfo> {
        if (!loaded) return fallbackThemes
        return runCatching {
            nativeThemeCatalog().replace("\\n", "\n").lineSequence()
                .filter { it.isNotBlank() }
                .mapNotNull { line ->
                    val p = line.split("|")
                    if (p.size < 3) null else ThemeInfo(p[0], p[1], p[2])
                }.toList()
        }.getOrDefault(fallbackThemes).ifEmpty { fallbackThemes }
    }

    fun theme(id: String): RustTheme {
        val raw = if (loaded) runCatching { nativeThemeTokens(id) }.getOrNull() else null
        val p = raw?.split("|")
        if (p == null || p.size < 16) return fallbackTheme
        return RustTheme(
            p[0], p[1],
            color(p[2], 0xFF0A0B11), color(p[3], 0xFF171923),
            color(p[4], 0xFF222431), color(p[5], 0xFFAF76FF),
            color(p[6], 0xFFF7F5FC), color(p[7], 0xFFA3A2B3),
            color(p[8], 0xFF333344), p[9], p[10].toIntOrNull() ?: 20,
            p[11], p[12], p[13], p[14], p[15]
        )
    }

    fun modules(): List<AppModule> {
        if (!loaded) return fallbackModules
        return runCatching {
            nativeModuleCatalog().replace("\\n", "\n").lineSequence()
                .filter { it.isNotBlank() }
                .mapNotNull { line ->
                    val p = line.split("|")
                    if (p.size < 5) null else AppModule(p[0], p[1], p[2], p[3], p[4])
                }.toList()
        }.getOrDefault(fallbackModules).ifEmpty { fallbackModules }
    }

    fun deviceProfile(lowRam: Boolean, memoryClassMb: Int): String =
        if (loaded) runCatching { nativeDeviceProfile(lowRam, memoryClassMb) }
            .getOrDefault("Adaptive profile")
        else if (lowRam || memoryClassMb <= 128) "Lean · low-memory profile"
        else "Balanced · adaptive profile"

    private fun color(hex: String, fallback: Long): Color =
        runCatching { Color(android.graphics.Color.parseColor("#" + hex.removePrefix("#"))) }
            .getOrElse { Color(fallback) }

    private external fun nativeEngineStatus(): String
    private external fun nativeThemeCatalog(): String
    private external fun nativeThemeTokens(themeId: String): String
    private external fun nativeModuleCatalog(): String
    private external fun nativeDeviceProfile(lowRam: Boolean, memoryClassMb: Int): String

    private val fallbackTheme = RustTheme(
        "smoked-dark", "Smoked Dark Glass",
        Color(0xFF0A0B11), Color(0xFF171923), Color(0xFF222431),
        Color(0xFFAF76FF), Color(0xFFF7F5FC), Color(0xFFA3A2B3),
        Color(0xFF333344), "smoked", 20,
        "industrial-sans", "smoked-surface", "compact", "monoline", "crisp-fade"
    )

    private val fallbackThemes = listOf(
        ThemeInfo("classic-frosted", "Classic Frosted", "Milky translucent surfaces and gentle depth."),
        ThemeInfo("smoked-dark", "Smoked Dark", "Deep charcoal glass with controlled highlights."),
        ThemeInfo("aurora-glass", "Aurora Glass", "Cool colour shifts with subtle luminous edges."),
        ThemeInfo("crystal-clear", "Crystal Clear", "Precise transparent layers and crisp contrast."),
        ThemeInfo("layered-liquid", "Layered Liquid", "Stacked translucent panels with soft depth."),
        ThemeInfo("bento-minimal", "Bento Minimal", "Bright modular cards and generous spacing."),
        ThemeInfo("neo-brutalist", "Neo-Brutalist", "Bold outlines, direct typography and strong contrast."),
        ThemeInfo("tactile-soft-3d", "Tactile Soft 3D", "Softly raised surfaces and physical controls."),
        ThemeInfo("editorial-minimal", "Editorial Minimal", "Typography-led, quiet and content-first.")
    )

    private val fallbackModules = listOf(
        AppModule("files", "Files", "Make storage feel simple", "Browse, organise and inspect local files.", "folder"),
        AppModule("text", "Text", "A calm space for words", "Create and edit plain-text documents offline.", "text"),
        AppModule("fetch", "Fetch", "Downloads without the fuss", "Manage downloads, queues and file transfers.", "download"),
        AppModule("audio", "Audio", "Your music, kept local", "A focused player for your offline music library.", "audio"),
        AppModule("reader", "Reader", "Read without distractions", "Open documents and books in a clean reading space.", "book"),
        AppModule("tools", "Tools", "Small tools, done properly", "A compact collection of practical utilities.", "tools")
    )
}
