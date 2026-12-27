package dev.rustlite.app

import android.app.ActivityManager
import android.content.Context
import android.content.ComponentName
import android.content.pm.PackageManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.core.tween
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

private enum class AppRoute { Home, Apps, Settings, Appearance, About, Module }

private val LocalRustLiteFontStyle = staticCompositionLocalOf { "industrial-sans" }

private val launcherAliasNames = mapOf(
    "classic-frosted" to "LauncherClassicFrosted",
    "smoked-dark" to "LauncherSmokedDark",
    "aurora-glass" to "LauncherAuroraGlass",
    "crystal-clear" to "LauncherCrystalClear",
    "layered-liquid" to "LauncherLayeredLiquid",
    "bento-minimal" to "LauncherBentoMinimal",
    "neo-brutalist" to "LauncherNeoBrutalist",
    "tactile-soft-3d" to "LauncherTactileSoft3d",
    "editorial-minimal" to "LauncherEditorialMinimal"
)

@Composable
internal fun RustLiteApp(activity: MainActivity) {
    val prefs = remember {
        activity.getSharedPreferences("rustlite-preferences", Context.MODE_PRIVATE)
    }
    var themeId by remember {
        mutableStateOf(prefs.getString("theme", "smoked-dark") ?: "smoked-dark")
    }
    var performance by remember {
        mutableStateOf(prefs.getString("performance", "auto") ?: "auto")
    }
    var reduceMotion by remember {
        mutableStateOf(prefs.getBoolean("reduce_motion", false))
    }
    var launcherIconId by remember {
        mutableStateOf(prefs.getString("launcher_icon", "smoked-dark") ?: "smoked-dark")
    }
    var route by remember { mutableStateOf(AppRoute.Home) }
    var selectedModuleId by remember { mutableStateOf("files") }

    val themes = remember { RustBridge.themes() }
    val modules = remember { RustBridge.modules() }
    val palette = remember(themeId) { RustBridge.theme(themeId) }
    val manager = remember {
        activity.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
    }
    val lowRam = remember { manager.isLowRamDevice || manager.memoryClass <= 128 }
    val memoryClass = remember { manager.memoryClass }
    val deviceProfile = remember(lowRam, memoryClass) {
        RustBridge.deviceProfile(lowRam, memoryClass)
    }
    val reduceEffects = lowRam || performance == "saver"
    val motionEnabled = !reduceMotion && !lowRam && performance != "saver"
    val selectedModule = modules.firstOrNull { it.id == selectedModuleId } ?: modules.first()

    fun selectLauncherIcon(id: String) {
        if (id !in launcherAliasNames) return
        runCatching {
            launcherAliasNames.forEach { (themeId, aliasName) ->
                activity.packageManager.setComponentEnabledSetting(
                    ComponentName(activity, "${activity.packageName}.$aliasName"),
                    if (themeId == id) PackageManager.COMPONENT_ENABLED_STATE_ENABLED
                    else PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    PackageManager.DONT_KILL_APP
                )
            }
        }.onSuccess {
            launcherIconId = id
            prefs.edit().putString("launcher_icon", id).apply()
        }
    }

    fun goBack() {
        route = when (route) {
            AppRoute.Appearance, AppRoute.About -> AppRoute.Settings
            AppRoute.Module -> AppRoute.Apps
            else -> AppRoute.Home
        }
    }

    BackHandler(enabled = route !in listOf(AppRoute.Home, AppRoute.Apps, AppRoute.Settings)) {
        goBack()
    }

    val rootBrush = when (palette.mode) {
        "aurora" -> Brush.linearGradient(
            listOf(palette.background, palette.surface, palette.accent.copy(alpha = if (reduceEffects) 0.05f else 0.22f), palette.background)
        )
        "crystal" -> Brush.verticalGradient(
            listOf(palette.raised.copy(alpha = 0.42f), palette.background, palette.surface.copy(alpha = 0.72f))
        )
        "layered" -> Brush.radialGradient(
            listOf(palette.raised.copy(alpha = if (reduceEffects) 0.14f else 0.42f), palette.surface, palette.background),
            radius = 980f
        )
        "bento" -> Brush.verticalGradient(listOf(palette.surface, palette.background, palette.raised))
        "brutal" -> Brush.linearGradient(listOf(palette.raised, palette.background, palette.surface))
        "soft3d" -> Brush.verticalGradient(listOf(palette.raised, palette.background, palette.surface))
        "editorial" -> Brush.verticalGradient(listOf(palette.surface, palette.background))
        "frosted" -> Brush.verticalGradient(listOf(palette.raised.copy(alpha = 0.54f), palette.background, palette.surface))
        else -> Brush.verticalGradient(listOf(palette.surface, palette.background, palette.background))
    }

    CompositionLocalProvider(LocalRustLiteFontStyle provides palette.fontStyle) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(rootBrush)
            .windowInsetsPadding(WindowInsets.safeDrawing)
    ) {
        AppHeader(
            route = route,
            moduleName = selectedModule.name,
            palette = palette,
            onBack = ::goBack,
            onSettings = { route = AppRoute.Settings }
        )

        if (motionEnabled) {
            AnimatedContent(
                targetState = route,
                modifier = Modifier.weight(1f),
                transitionSpec = {
                    when (palette.motionStyle) {
                        "snap" -> fadeIn(animationSpec = tween(110)) togetherWith fadeOut(animationSpec = tween(90))
                        "aurora-flow" -> (fadeIn(animationSpec = tween(360)) +
                            slideInHorizontally(animationSpec = tween(360), initialOffsetX = { it / 12 })) togetherWith
                            (fadeOut(animationSpec = tween(220)) +
                                slideOutHorizontally(animationSpec = tween(220), targetOffsetX = { -it / 18 }))
                        "spring", "spring-soft", "soft-float" -> (fadeIn(animationSpec = tween(260)) +
                            slideInVertically(animationSpec = tween(260), initialOffsetY = { it / 18 })) togetherWith
                            (fadeOut(animationSpec = tween(180)) +
                                slideOutVertically(animationSpec = tween(180), targetOffsetY = { -it / 24 }))
                        "parallax-lite" -> (fadeIn(animationSpec = tween(290)) +
                            slideInHorizontally(animationSpec = tween(290), initialOffsetX = { it / 20 })) togetherWith
                            (fadeOut(animationSpec = tween(180)) +
                                slideOutHorizontally(animationSpec = tween(180), targetOffsetX = { -it / 25 }))
                        else -> fadeIn(animationSpec = tween(210)) togetherWith fadeOut(animationSpec = tween(160))
                    }
                },
                label = "rustlite-screen"
            ) { destination ->
                RouteContent(
                    destination = destination,
                    palette = palette,
                    themes = themes,
                    modules = modules,
                    selectedModule = selectedModule,
                    deviceProfile = deviceProfile,
                    memoryClass = memoryClass,
                    lowRam = lowRam,
                    reduceEffects = reduceEffects,
                    performance = performance,
                    reduceMotion = reduceMotion,
                    onOpenModule = {
                        selectedModuleId = it
                        route = AppRoute.Module
                    },
                    onSelectTheme = {
                        themeId = it
                        prefs.edit().putString("theme", it).apply()
                    },
                    launcherIconId = launcherIconId,
                    onSelectLauncherIcon = ::selectLauncherIcon,
                    onPerformance = {
                        performance = it
                        prefs.edit().putString("performance", it).apply()
                    },
                    onReduceMotion = {
                        reduceMotion = it
                        prefs.edit().putBoolean("reduce_motion", it).apply()
                    },
                    onAppearance = { route = AppRoute.Appearance },
                    onAbout = { route = AppRoute.About }
                )
            }
        } else {
            Box(Modifier.weight(1f)) {
                RouteContent(
                    destination = route,
                    palette = palette,
                    themes = themes,
                    modules = modules,
                    selectedModule = selectedModule,
                    deviceProfile = deviceProfile,
                    memoryClass = memoryClass,
                    lowRam = lowRam,
                    reduceEffects = reduceEffects,
                    performance = performance,
                    reduceMotion = reduceMotion,
                    onOpenModule = {
                        selectedModuleId = it
                        route = AppRoute.Module
                    },
                    onSelectTheme = {
                        themeId = it
                        prefs.edit().putString("theme", it).apply()
                    },
                    launcherIconId = launcherIconId,
                    onSelectLauncherIcon = ::selectLauncherIcon,
                    onPerformance = {
                        performance = it
                        prefs.edit().putString("performance", it).apply()
                    },
                    onReduceMotion = {
                        reduceMotion = it
                        prefs.edit().putBoolean("reduce_motion", it).apply()
                    },
                    onAppearance = { route = AppRoute.Appearance },
                    onAbout = { route = AppRoute.About }
                )
            }
        }

        if (route in listOf(AppRoute.Home, AppRoute.Apps, AppRoute.Settings)) {
            BottomNavigation(route, palette) { route = it }
        }
    }
    }
}

@Composable
private fun AppHeader(
    route: AppRoute,
    moduleName: String,
    palette: RustTheme,
    onBack: () -> Unit,
    onSettings: () -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(66.dp)
            .padding(horizontal = 20.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        if (route == AppRoute.Home) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Image(
                    painter = painterResource(R.drawable.rustlite_mark),
                    contentDescription = "RustLite",
                    modifier = Modifier.size(38.dp)
                )
                Column(Modifier.padding(start = 10.dp)) {
                    Text(
                        "RUSTLITE",
                        color = palette.text,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = 2.2.sp
                    )
                    Text(
                        "LIGHTER SOFTWARE. MORE ROOM.",
                        color = palette.muted,
                        fontSize = 8.sp,
                        letterSpacing = 1.sp
                    )
                }
            }
        } else {
            Row(verticalAlignment = Alignment.CenterVertically) {
                RoundIconButton("back", palette, onBack)
                Spacer(Modifier.width(12.dp))
                Column {
                    Text(
                        when (route) {
                            AppRoute.Apps -> "The collection"
                            AppRoute.Settings -> "Settings"
                            AppRoute.Appearance -> "Appearance"
                            AppRoute.About -> "About RustLite"
                            AppRoute.Module -> moduleName
                            else -> "RustLite"
                        },
                        color = palette.text,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.Bold
                    )
                    Text(
                        when (route) {
                            AppRoute.Apps -> "Six focused app concepts"
                            AppRoute.Settings -> "Make it work your way"
                            AppRoute.Appearance -> "Nine visual directions"
                            AppRoute.About -> "The project and its principles"
                            AppRoute.Module -> "MODULE OVERVIEW"
                            else -> ""
                        },
                        color = palette.muted,
                        fontSize = 10.sp,
                        letterSpacing = 0.6.sp
                    )
                }
            }
        }

        if (route == AppRoute.Home || route == AppRoute.Apps) {
            RoundIconButton("settings", palette, onSettings)
        }
    }
}

@Composable
private fun RouteContent(
    destination: AppRoute,
    palette: RustTheme,
    themes: List<ThemeInfo>,
    modules: List<AppModule>,
    selectedModule: AppModule,
    deviceProfile: String,
    memoryClass: Int,
    lowRam: Boolean,
    reduceEffects: Boolean,
    performance: String,
    reduceMotion: Boolean,
    onOpenModule: (String) -> Unit,
    onSelectTheme: (String) -> Unit,
    launcherIconId: String,
    onSelectLauncherIcon: (String) -> Unit,
    onPerformance: (String) -> Unit,
    onReduceMotion: (Boolean) -> Unit,
    onAppearance: () -> Unit,
    onAbout: () -> Unit
) {
    when (destination) {
        AppRoute.Home -> HomeScreen(
            palette, modules, deviceProfile, lowRam, reduceEffects,
            onOpenModule, onAppearance
        )
        AppRoute.Apps -> AppsScreen(palette, modules, reduceEffects, onOpenModule)
        AppRoute.Settings -> SettingsScreen(
            palette, deviceProfile, memoryClass, lowRam, reduceEffects, performance, reduceMotion,
            onAppearance, onPerformance, onReduceMotion, onAbout
        )
        AppRoute.Appearance -> AppearanceScreen(
            palette, themes, reduceEffects, onSelectTheme, launcherIconId, onSelectLauncherIcon
        )
        AppRoute.About -> AboutScreen(palette, deviceProfile, memoryClass)
        AppRoute.Module -> ModuleScreen(palette, selectedModule, reduceEffects)
    }
}

@Composable
private fun HomeScreen(
    palette: RustTheme,
    modules: List<AppModule>,
    deviceProfile: String,
    lowRam: Boolean,
    reduceEffects: Boolean,
    onOpenModule: (String) -> Unit,
    onAppearance: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(when (palette.layoutStyle) { "compact" -> 14.dp; "editorial" -> 22.dp; "depth" -> 20.dp; else -> 17.dp })
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Text(
                "A SMALLER SOFTWARE PHILOSOPHY",
                color = palette.accent,
                fontSize = 9.sp,
                letterSpacing = 1.8.sp,
                fontWeight = FontWeight.Bold
            )
            Text(
                "Keep the useful.\nLose the weight.",
                color = palette.text,
                fontSize = 29.sp,
                lineHeight = 33.sp,
                fontWeight = FontWeight.ExtraBold,
                fontFamily = if (palette.mode == "editorial") FontFamily.Serif else FontFamily.SansSerif
            )
            Text(
                "A suite of focused, offline-friendly Android apps designed to feel at home on old and new hardware.",
                color = palette.muted,
                fontSize = 12.sp,
                lineHeight = 18.sp
            )
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 18.dp) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(7.dp)) {
                    Text(
                        "RUST AT THE CORE",
                        color = palette.accent,
                        fontSize = 9.sp,
                        letterSpacing = 1.5.sp,
                        fontWeight = FontWeight.Bold
                    )
                    Text(
                        "Designed around the device, not the other way around.",
                        color = palette.text,
                        fontSize = 17.sp,
                        lineHeight = 22.sp,
                        fontWeight = FontWeight.Bold
                    )
                    Text(
                        deviceProfile,
                        color = palette.muted,
                        fontSize = 11.sp
                    )
                }
                Box(
                    Modifier
                        .size(64.dp)
                        .clip(RoundedCornerShape(20.dp))
                        .background(palette.accent.copy(alpha = 0.13f)),
                    contentAlignment = Alignment.Center
                ) {
                    Text("R", color = palette.accent, fontSize = 38.sp, fontWeight = FontWeight.Black)
                }
            }
        }

        SectionHeading("THE SUITE", "01 — 06", palette)
        ModuleGrid(modules, palette, reduceEffects, onOpenModule)

        PanelCard(
            palette,
            reduceEffects,
            Modifier.fillMaxWidth().clickable { onAppearance() },
            15.dp
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("MAKE IT YOURS", color = palette.text, fontWeight = FontWeight.Bold, fontSize = 14.sp)
                    Text("Explore nine appearance directions.", color = palette.muted, fontSize = 11.sp)
                }
                SwatchStrip(palette)
                Spacer(Modifier.width(8.dp))
                GlyphIcon("chevron", palette.accent, Modifier.size(17.dp), palette.iconStyle)
            }
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 15.dp) {
            Text("DEVICE-AWARE BY DESIGN", color = palette.text, fontWeight = FontWeight.Bold, fontSize = 12.sp)
            Spacer(Modifier.height(5.dp))
            Text(
                if (lowRam) "Low-memory profile active. Decorative effects are reduced to preserve responsiveness."
                else "Modern device profile active. The interface can use richer visual treatments while keeping content responsive.",
                color = palette.muted,
                fontSize = 11.sp,
                lineHeight = 16.sp
            )
        }

        Text(
            "RUSTLITE  ·  EARLY ACCESS FOUNDATION",
            color = palette.muted.copy(alpha = 0.65f),
            fontSize = 8.sp,
            letterSpacing = 1.2.sp,
            modifier = Modifier.fillMaxWidth(),
            textAlign = TextAlign.Center
        )
        Spacer(Modifier.height(8.dp))
    }
}

@Composable
private fun AppsScreen(
    palette: RustTheme,
    modules: List<AppModule>,
    reduceEffects: Boolean,
    onOpenModule: (String) -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)
    ) {
        Text(
            "One home for the everyday things. Each app will be built around its job, rather than sharing unnecessary features.",
            color = palette.muted,
            fontSize = 13.sp,
            lineHeight = 19.sp
        )
        ModuleGrid(modules, palette, reduceEffects, onOpenModule)
    }
}

@Composable
private fun ModuleGrid(
    modules: List<AppModule>,
    palette: RustTheme,
    reduceEffects: Boolean,
    onOpenModule: (String) -> Unit
) {
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val columns = if (maxWidth < 350.dp || palette.layoutStyle == "editorial") 1 else 2
        Column(verticalArrangement = Arrangement.spacedBy(when (palette.layoutStyle) { "compact" -> 8.dp; "depth" -> 14.dp; "editorial" -> 17.dp; else -> 11.dp })) {
            modules.chunked(columns).forEach { row ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(if (palette.layoutStyle == "compact") 8.dp else 11.dp)
                ) {
                    row.forEach { module ->
                        ModuleCard(
                            module = module,
                            palette = palette,
                            reduceEffects = reduceEffects,
                            modifier = if (columns == 1) Modifier.fillMaxWidth() else Modifier.weight(1f),
                            onClick = { onOpenModule(module.id) }
                        )
                    }
                    if (columns == 2 && row.size == 1) Spacer(Modifier.weight(1f))
                }
            }
        }
    }
}

@Composable
private fun ModuleCard(
    module: AppModule,
    palette: RustTheme,
    reduceEffects: Boolean,
    modifier: Modifier,
    onClick: () -> Unit
) {
    PanelCard(
        palette = palette,
        reduceEffects = reduceEffects,
        modifier = modifier
            .height(when (palette.layoutStyle) { "compact" -> 88.dp; "editorial" -> 116.dp; else -> 100.dp })
            .clickable(onClick = onClick)
            .semantics { contentDescription = "Open " + module.name; role = Role.Button },
        contentPadding = 13.dp
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier
                    .size(43.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(palette.accent.copy(alpha = if (palette.mode == "brutal") 0.16f else 0.13f)),
                contentAlignment = Alignment.Center
            ) {
                GlyphIcon(module.glyph, palette.accent, Modifier.size(23.dp), palette.iconStyle)
            }
            Column(
                modifier = Modifier
                    .weight(1f)
                    .padding(start = 11.dp),
                verticalArrangement = Arrangement.spacedBy(3.dp)
            ) {
                Text(module.name, color = palette.text, fontWeight = FontWeight.Bold, fontSize = 14.sp)
                Text(module.tagline, color = palette.muted, fontSize = 10.sp, lineHeight = 13.sp, maxLines = 2)
            }
            GlyphIcon("chevron", palette.muted, Modifier.size(16.dp), palette.iconStyle)
        }
    }
}

@Composable
private fun ModuleScreen(palette: RustTheme, module: AppModule, reduceEffects: Boolean) {
    val features = when (module.id) {
        "files" -> listOf("Local storage browsing", "Search, sorting and favourites", "Archive inspection and extraction", "Storage usage overview")
        "text" -> listOf("Plain-text editing", "Tabs, autosave and recovery", "Find and replace", "Markdown and CSV viewing")
        "fetch" -> listOf("Download queues", "Pause, resume and retry", "Scheduled downloads", "Browser share integration")
        "audio" -> listOf("Offline music library", "Playlists and queue", "Metadata and album art", "Lock-screen media controls")
        "reader" -> listOf("PDF and EPUB reading", "Bookmarks and page navigation", "Text search", "Reading appearance controls")
        else -> listOf("QR scanning and generation", "Unit conversion", "File checksums", "Text and image utilities")
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)
    ) {
        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 20.dp) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    Modifier
                        .size(60.dp)
                        .clip(RoundedCornerShape(18.dp))
                        .background(palette.accent.copy(alpha = 0.14f)),
                    contentAlignment = Alignment.Center
                ) {
                    GlyphIcon(module.glyph, palette.accent, Modifier.size(31.dp), palette.iconStyle)
                }
                Column(Modifier.padding(start = 14.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    Text(module.name.uppercase(), color = palette.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, letterSpacing = 0.5.sp)
                    Text(module.tagline, color = palette.accent, fontSize = 11.sp)
                }
            }
            Spacer(Modifier.height(14.dp))
            Text(module.description, color = palette.muted, fontSize = 13.sp, lineHeight = 19.sp)
        }

        SectionHeading("PLANNED CAPABILITIES", "ROADMAP", palette)
        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 16.dp) {
            features.forEachIndexed { index, feature ->
                Row(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        (index + 1).toString().padStart(2, '0'),
                        color = palette.accent,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold
                    )
                    Text(
                        feature,
                        color = palette.text,
                        fontSize = 12.sp,
                        modifier = Modifier.weight(1f).padding(start = 12.dp)
                    )
                    GlyphIcon("check", palette.accent.copy(alpha = 0.8f), Modifier.size(15.dp), palette.iconStyle)
                }
                if (index != features.lastIndex) {
                    Box(Modifier.fillMaxWidth().height(1.dp).background(palette.border.copy(alpha = 0.45f)))
                }
            }
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 16.dp) {
            Text("MODULE STATUS", color = palette.accent, fontSize = 9.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.3.sp)
            Spacer(Modifier.height(6.dp))
            Text("Concept and navigation preview", color = palette.text, fontWeight = FontWeight.Bold, fontSize = 14.sp)
            Spacer(Modifier.height(4.dp))
            Text(
                "This screen is intentionally honest about what exists today. The module's real functionality will be implemented as its own milestone.",
                color = palette.muted,
                fontSize = 11.sp,
                lineHeight = 16.sp
            )
        }
    }
}

@Composable
private fun SettingsScreen(
    palette: RustTheme,
    deviceProfile: String,
    memoryClass: Int,
    lowRam: Boolean,
    reduceEffects: Boolean,
    performance: String,
    reduceMotion: Boolean,
    onAppearance: () -> Unit,
    onPerformance: (String) -> Unit,
    onReduceMotion: (Boolean) -> Unit,
    onAbout: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(13.dp)
    ) {
        PanelCard(
            palette, reduceEffects,
            Modifier.fillMaxWidth().clickable { onAppearance() },
            16.dp
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                GlyphIcon("palette", palette.accent, Modifier.size(25.dp), palette.iconStyle)
                Column(Modifier.weight(1f).padding(start = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("Appearance", color = palette.text, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                    Text("Nine themes · current: " + palette.name, color = palette.muted, fontSize = 10.sp)
                }
                GlyphIcon("chevron", palette.muted, Modifier.size(17.dp), palette.iconStyle)
            }
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 16.dp) {
            Text("PERFORMANCE PROFILE", color = palette.text, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 0.8.sp)
            Spacer(Modifier.height(6.dp))
            Text(
                "Choose how much visual decoration the interface uses.",
                color = palette.muted,
                fontSize = 10.sp,
                lineHeight = 15.sp
            )
            Spacer(Modifier.height(13.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(7.dp)) {
                listOf("auto", "saver", "full").forEach { option ->
                    ChoiceChip(
                        label = when (option) { "auto" -> "Auto"; "saver" -> "Saver"; else -> "Full" },
                        selected = performance == option,
                        palette = palette,
                        modifier = Modifier.weight(1f),
                        onClick = { onPerformance(option) }
                    )
                }
            }
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 15.dp) {
            ToggleSetting(
                title = "Reduce motion",
                description = "Use simpler screen transitions.",
                checked = reduceMotion,
                palette = palette,
                onToggle = onReduceMotion
            )
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 16.dp) {
            Text("DEVICE PROFILE", color = palette.text, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 0.8.sp)
            Spacer(Modifier.height(7.dp))
            Text(deviceProfile, color = palette.accent, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.height(4.dp))
            Text(
                (if (lowRam) "Android has classified this device as low-RAM. " else "Standard memory profile. ") +
                    "App memory class: " + memoryClass + " MB.",
                color = palette.muted,
                fontSize = 10.sp,
                lineHeight = 15.sp
            )
        }

        PanelCard(
            palette, lowRam,
            Modifier.fillMaxWidth().clickable { onAbout() },
            15.dp
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("About RustLite", color = palette.text, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    Text("Version, engine status and project details.", color = palette.muted, fontSize = 10.sp)
                }
                GlyphIcon("chevron", palette.muted, Modifier.size(17.dp), palette.iconStyle)
            }
        }
    }
}

@Composable
private fun AppearanceScreen(
    palette: RustTheme,
    themes: List<ThemeInfo>,
    reduceEffects: Boolean,
    onSelectTheme: (String) -> Unit,
    launcherIconId: String,
    onSelectLauncherIcon: (String) -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        Text(
            "Pick a visual language. Your choice is saved on this device and can be changed at any time.",
            color = palette.muted,
            fontSize = 12.sp,
            lineHeight = 18.sp
        )
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            val columns = if (maxWidth < 350.dp) 1 else 2
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                themes.chunked(columns).forEach { row ->
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        row.forEach { theme ->
                            val swatch = RustBridge.theme(theme.id)
                            ThemeChoice(
                                theme = theme,
                                swatch = swatch,
                                selected = theme.id == palette.id,
                                reduceEffects = reduceEffects,
                                modifier = if (columns == 1) Modifier.fillMaxWidth() else Modifier.weight(1f),
                                onClick = { onSelectTheme(theme.id) }
                            )
                        }
                        if (columns == 2 && row.size == 1) Spacer(Modifier.weight(1f))
                    }
                }
            }
        }

        SectionHeading("LAUNCHER ICON", "9 DESIGNS", palette)
        Text(
            "Choose an icon independently from your interface theme. Android updates the home-screen launcher entry.",
            color = palette.muted,
            fontSize = 11.sp,
            lineHeight = 16.sp
        )
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            val columns = if (maxWidth < 350.dp) 2 else 3
            Column(verticalArrangement = Arrangement.spacedBy(9.dp)) {
                themes.chunked(columns).forEach { row ->
                    Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                        row.forEach { theme ->
                            val iconTheme = RustBridge.theme(theme.id)
                            LauncherIconChoice(
                                theme = theme,
                                palette = iconTheme,
                                selected = launcherIconId == theme.id,
                                reduceEffects = reduceEffects,
                                modifier = Modifier.weight(1f),
                                onClick = { onSelectLauncherIcon(theme.id) }
                            )
                        }
                        if (row.size < columns) repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                    }
                }
            }
        }

        PanelCard(palette, reduceEffects, Modifier.fillMaxWidth(), 14.dp) {
            Text("PERFORMANCE NOTE", color = palette.text, fontSize = 10.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(4.dp))
            Text(
                "Glass presets use lightweight translucent layers, not live backdrop blur. On low-memory devices, shadows and decorative effects are simplified automatically.",
                color = palette.muted,
                fontSize = 10.sp,
                lineHeight = 15.sp
            )
        }
    }
}

@Composable
private fun ThemeChoice(
    theme: ThemeInfo,
    swatch: RustTheme,
    selected: Boolean,
    reduceEffects: Boolean,
    modifier: Modifier,
    onClick: () -> Unit
) {
    PanelCard(
        swatch,
        reduceEffects,
        modifier.clickable(onClick = onClick)
            .semantics { contentDescription = theme.name; role = Role.Button },
        12.dp
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text(theme.name, color = swatch.text, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Text(theme.description, color = swatch.muted, fontSize = 9.sp, lineHeight = 12.sp, maxLines = 2)
            }
            if (selected) {
                GlyphIcon("check", swatch.accent, Modifier.size(18.dp), swatch.iconStyle)
            }
        }
        Spacer(Modifier.height(9.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            listOf(swatch.background, swatch.surface, swatch.raised, swatch.accent).forEach { color ->
                Box(
                    Modifier
                        .weight(1f)
                        .height(12.dp)
                        .clip(RoundedCornerShape(4.dp))
                        .background(color)
                )
            }
        }
        if (selected) {
            Spacer(Modifier.height(5.dp))
            Text("ACTIVE", color = swatch.accent, fontSize = 8.sp, letterSpacing = 1.3.sp, fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
private fun LauncherIconChoice(
    theme: ThemeInfo,
    palette: RustTheme,
    selected: Boolean,
    reduceEffects: Boolean,
    modifier: Modifier,
    onClick: () -> Unit
) {
    val iconShape = when (palette.mode) {
        "brutal" -> RoundedCornerShape(5.dp)
        "editorial" -> RoundedCornerShape(2.dp)
        "crystal" -> RoundedCornerShape(10.dp)
        "soft3d", "layered" -> RoundedCornerShape(17.dp)
        else -> RoundedCornerShape(13.dp)
    }
    PanelCard(
        palette,
        reduceEffects,
        modifier.clickable(onClick = onClick)
            .semantics { contentDescription = "Set launcher icon to " + theme.name; role = Role.Button },
        9.dp
    ) {
        Box(
            Modifier.fillMaxWidth(),
            contentAlignment = Alignment.Center
        ) {
            Box(
                Modifier
                    .size(43.dp)
                    .clip(iconShape)
                    .background(
                        Brush.linearGradient(
                            listOf(palette.accent, palette.raised, palette.background)
                        )
                    )
                    .border(
                        if (palette.mode == "brutal") 2.dp else 1.dp,
                        if (palette.mode == "brutal") palette.text else palette.border,
                        iconShape
                    ),
                contentAlignment = Alignment.Center
            ) {
                when (palette.iconStyle) {
                    "filled-grid" -> {
                        Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                            Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                Box(Modifier.size(8.dp).background(palette.text, RoundedCornerShape(2.dp)))
                                Box(Modifier.size(8.dp).background(palette.text.copy(alpha = 0.65f), RoundedCornerShape(2.dp)))
                            }
                            Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                Box(Modifier.size(8.dp).background(palette.text.copy(alpha = 0.65f), RoundedCornerShape(2.dp)))
                                Box(Modifier.size(8.dp).background(palette.text, RoundedCornerShape(2.dp)))
                            }
                        }
                    }
                    "precision-outline", "editorial-ink" ->
                        Text("R", color = palette.text, fontSize = 27.sp, fontWeight = FontWeight.Light, fontFamily = if (palette.iconStyle == "editorial-ink") FontFamily.Serif else FontFamily.SansSerif)
                    "bold-cutout" ->
                        Text("R", color = palette.text, fontSize = 27.sp, fontWeight = FontWeight.Black)
                    else ->
                        Text("R", color = palette.text, fontSize = 25.sp, fontWeight = FontWeight.ExtraBold)
                }
            }
        }
        Spacer(Modifier.height(6.dp))
        Text(
            theme.name,
            color = palette.text,
            fontSize = 9.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1
        )
        if (selected) {
            Text("ACTIVE", color = palette.accent, fontSize = 7.sp, fontWeight = FontWeight.Bold, letterSpacing = 0.8.sp)
        }
    }
}

@Composable
private fun AboutScreen(palette: RustTheme, deviceProfile: String, memoryClass: Int) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(13.dp)
    ) {
        PanelCard(palette, false, Modifier.fillMaxWidth(), 20.dp) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Image(painterResource(R.drawable.rustlite_mark), "RustLite mark", Modifier.size(52.dp))
                Column(Modifier.padding(start = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("RUSTLITE", color = palette.text, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold, letterSpacing = 1.5.sp)
                    Text("Version 0.2.0 · Development build", color = palette.muted, fontSize = 10.sp)
                }
            }
            Spacer(Modifier.height(15.dp))
            Text(
                "Modern software for every Android device. Remove waste, not features.",
                color = palette.text,
                fontSize = 15.sp,
                lineHeight = 21.sp,
                fontWeight = FontWeight.SemiBold
            )
        }

        PanelCard(palette, true, Modifier.fillMaxWidth(), 15.dp) {
            Text("ENGINE STATUS", color = palette.text, fontSize = 10.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp)
            Spacer(Modifier.height(6.dp))
            Text(RustBridge.status(), color = palette.accent, fontSize = 11.sp)
        }

        PanelCard(palette, true, Modifier.fillMaxWidth(), 15.dp) {
            Text("RUNTIME PROFILE", color = palette.text, fontSize = 10.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp)
            Spacer(Modifier.height(7.dp))
            InfoLine("Android API", android.os.Build.VERSION.SDK_INT.toString(), palette)
            InfoLine("Device memory class", memoryClass.toString() + " MB", palette)
            InfoLine("Device profile", deviceProfile, palette)
            InfoLine("Native ABIs", android.os.Build.SUPPORTED_ABIS.take(2).joinToString(), palette)
        }
    }
}

@Composable
private fun InfoLine(label: String, value: String, palette: RustTheme) {
    Row(
        Modifier.fillMaxWidth().padding(vertical = 5.dp),
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(label, color = palette.muted, fontSize = 10.sp)
        Text(value, color = palette.text, fontSize = 10.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.End)
    }
}

@Composable
private fun ToggleSetting(
    title: String,
    description: String,
    checked: Boolean,
    palette: RustTheme,
    onToggle: (Boolean) -> Unit
) {
    val knobOffset by animateDpAsState(
        targetValue = if (checked) 19.dp else 0.dp,
        animationSpec = tween(180),
        label = "toggle-position"
    )
    val trackColor by animateColorAsState(
        targetValue = if (checked) palette.accent else palette.raised,
        animationSpec = tween(180),
        label = "toggle-track"
    )
    Row(
        modifier = Modifier.fillMaxWidth().clickable { onToggle(!checked) }
            .semantics { contentDescription = title; role = Role.Button },
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(title, color = palette.text, fontSize = 13.sp, fontWeight = FontWeight.Bold)
            Text(description, color = palette.muted, fontSize = 10.sp)
        }
        Box(
            Modifier
                .size(46.dp, 27.dp)
                .clip(CircleShape)
                .background(trackColor)
                .border(1.dp, palette.border, CircleShape)
                .padding(horizontal = 3.dp),
            contentAlignment = Alignment.CenterStart
        ) {
            Box(
                Modifier
                    .size(20.dp)
                    .offset(x = knobOffset)
                    .clip(CircleShape)
                    .background(if (checked) palette.background else palette.muted)
            )
        }
    }
}

@Composable
private fun ChoiceChip(
    label: String,
    selected: Boolean,
    palette: RustTheme,
    modifier: Modifier,
    onClick: () -> Unit
) {
    Box(
        modifier = modifier
            .height(36.dp)
            .clip(RoundedCornerShape(11.dp))
            .background(if (selected) palette.accent else palette.raised)
            .border(1.dp, if (selected) palette.accent else palette.border, RoundedCornerShape(11.dp))
            .clickable(onClick = onClick)
            .semantics { contentDescription = label; role = Role.Button },
        contentAlignment = Alignment.Center
    ) {
        Text(
            label,
            color = if (selected) contrastText(palette) else palette.text,
            fontSize = 10.sp,
            fontWeight = FontWeight.Bold
        )
    }
}

@Composable
private fun BottomNavigation(
    route: AppRoute,
    palette: RustTheme,
    onNavigate: (AppRoute) -> Unit
) {
    val shape = when (palette.layoutStyle) {
        "grid" -> RoundedCornerShape(9.dp)
        "editorial" -> RoundedCornerShape(5.dp)
        "precise" -> RoundedCornerShape(15.dp)
        else -> CircleShape
    }
    val isEditorial = palette.layoutStyle == "editorial"
    val isBrutal = palette.layoutStyle == "grid"
    val navFill = when (palette.mode) {
        "bento" -> palette.surface
        "brutal" -> palette.raised
        "soft3d" -> palette.surface
        else -> palette.surface.copy(alpha = 0.96f)
    }
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(72.dp)
            .padding(horizontal = 18.dp, vertical = 7.dp),
        contentAlignment = Alignment.Center
    ) {
        Row(
            modifier = Modifier
                .width(258.dp)
                .height(54.dp)
                .shadow(if (palette.mode in listOf("soft3d", "layered", "frosted") ) 8.dp else 3.dp, shape)
                .clip(shape)
                .background(navFill)
                .border(
                    if (isBrutal) 2.dp else 1.dp,
                    if (isBrutal) palette.text else palette.border.copy(alpha = 0.9f),
                    shape
                )
                .padding(horizontal = 7.dp, vertical = 5.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            NavItem("home", "Home", route == AppRoute.Home, palette, Modifier.weight(1f), isEditorial) {
                onNavigate(AppRoute.Home)
            }
            NavItem("apps", "Apps", route == AppRoute.Apps, palette, Modifier.weight(1f), isEditorial) {
                onNavigate(AppRoute.Apps)
            }
            NavItem("settings", "Settings", route == AppRoute.Settings, palette, Modifier.weight(1f), isEditorial) {
                onNavigate(AppRoute.Settings)
            }
        }
    }
}

@Composable
private fun NavItem(
    icon: String,
    label: String,
    selected: Boolean,
    palette: RustTheme,
    modifier: Modifier,
    editorial: Boolean = false,
    onClick: () -> Unit
) {
    val indicatorColor by animateColorAsState(
        targetValue = if (selected) palette.accent.copy(alpha = if (editorial) 0.19f else 0.16f) else Color.Transparent,
        animationSpec = tween(180),
        label = "nav-indicator"
    )
    val iconSize by animateDpAsState(
        targetValue = if (selected) 19.dp else 16.dp,
        animationSpec = tween(180),
        label = "nav-icon-size"
    )
    val itemShape = when (palette.layoutStyle) {
        "grid" -> RoundedCornerShape(5.dp)
        "editorial" -> RoundedCornerShape(3.dp)
        else -> CircleShape
    }
    Column(
        modifier = modifier
            .clip(itemShape)
            .background(indicatorColor)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label; role = Role.Button }
            .padding(vertical = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        GlyphIcon(icon, if (selected) palette.accent else palette.muted, Modifier.size(iconSize), palette.iconStyle)
        Text(
            label,
            color = if (selected) palette.accent else palette.muted,
            fontSize = 8.sp,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium
        )
    }
}

@Composable
private fun RoundIconButton(
    icon: String,
    palette: RustTheme,
    onClick: () -> Unit
) {
    Box(
        Modifier
            .size(44.dp)
            .clip(CircleShape)
            .background(palette.surface)
            .border(1.dp, palette.border.copy(alpha = 0.75f), CircleShape)
            .clickable(onClick = onClick)
            .semantics { contentDescription = if (icon == "back") "Back" else "Settings"; role = Role.Button },
        contentAlignment = Alignment.Center
    ) {
        GlyphIcon(icon, palette.text, Modifier.size(19.dp), palette.iconStyle)
    }
}

@Composable
private fun SectionHeading(title: String, detail: String, palette: RustTheme) {
    Row(
        Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(title, color = palette.text, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.3.sp)
        Text(detail, color = palette.muted, fontSize = 8.sp, letterSpacing = 1.1.sp)
    }
}

@Composable
private fun SwatchStrip(palette: RustTheme) {
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        listOf(palette.accent, palette.raised, palette.muted).forEach {
            Box(Modifier.size(12.dp).clip(CircleShape).background(it))
        }
    }
}

@Composable
private fun PanelCard(
    palette: RustTheme,
    reduceEffects: Boolean,
    modifier: Modifier = Modifier,
    contentPadding: Dp = 14.dp,
    content: @Composable ColumnScope.() -> Unit
) {
    val style = palette.cardStyle
    val radius = when (style) {
        "frosted-panel" -> 25.dp
        "smoked-surface" -> 16.dp
        "aurora-gradient" -> 27.dp
        "crystal-surface" -> 12.dp
        "stacked-surface" -> 21.dp
        "bento-tile" -> 18.dp
        "hard-block" -> 4.dp
        "tactile-raised" -> 25.dp
        else -> 3.dp
    }
    val shape = RoundedCornerShape(radius)
    val elevation = if (reduceEffects) 0.dp else when (style) {
        "frosted-panel" -> 4.dp
        "smoked-surface" -> 5.dp
        "aurora-gradient" -> 9.dp
        "crystal-surface" -> 2.dp
        "stacked-surface" -> 3.dp
        "bento-tile" -> 1.dp
        "hard-block" -> 0.dp
        "tactile-raised" -> 9.dp
        else -> 0.dp
    }
    val fill = when (style) {
        "frosted-panel" -> Brush.verticalGradient(
            listOf(palette.surface.copy(alpha = 0.90f), palette.raised.copy(alpha = 0.82f))
        )
        "smoked-surface" -> Brush.verticalGradient(listOf(palette.surface, palette.background.copy(alpha = 0.97f)))
        "aurora-gradient" -> Brush.linearGradient(
            listOf(palette.surface, palette.raised.copy(alpha = 0.90f), palette.accent.copy(alpha = 0.12f))
        )
        "crystal-surface" -> Brush.verticalGradient(
            listOf(palette.raised.copy(alpha = 0.76f), palette.surface, palette.surface.copy(alpha = 0.94f))
        )
        "stacked-surface" -> Brush.linearGradient(listOf(palette.surface, palette.raised, palette.surface))
        "bento-tile" -> Brush.verticalGradient(listOf(palette.surface, palette.surface))
        "hard-block" -> Brush.verticalGradient(listOf(palette.surface, palette.surface))
        "tactile-raised" -> Brush.verticalGradient(listOf(palette.raised, palette.surface, palette.raised.copy(alpha = 0.74f)))
        else -> Brush.verticalGradient(listOf(palette.surface.copy(alpha = 0.40f), palette.background.copy(alpha = 0.20f)))
    }
    val borderWidth = when (style) {
        "hard-block" -> 2.dp
        "aurora-gradient", "crystal-surface" -> 1.5.dp
        "editorial-paper" -> 0.dp
        else -> 1.dp
    }
    val borderColor = when (style) {
        "hard-block" -> palette.text
        "aurora-gradient" -> palette.accent.copy(alpha = 0.70f)
        "crystal-surface" -> palette.text.copy(alpha = 0.28f)
        "editorial-paper" -> Color.Transparent
        else -> palette.border.copy(alpha = 0.85f)
    }

    Box(modifier = modifier) {
        if (style == "stacked-surface") {
            Box(
                Modifier
                    .matchParentSize()
                    .offset(x = 0.dp, y = 6.dp)
                    .clip(shape)
                    .background(palette.raised.copy(alpha = 0.92f))
            )
        }
        if (style == "hard-block") {
            Box(
                Modifier
                    .matchParentSize()
                    .offset(x = 4.dp, y = 4.dp)
                    .clip(shape)
                    .background(palette.text)
            )
        }
        Column(
            modifier = Modifier
                .shadow(elevation, shape, clip = false)
                .clip(shape)
                .background(fill, shape)
                .border(borderWidth, borderColor, shape)
                .padding(contentPadding),
            content = {
                if (style == "bento-tile") {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(3.dp)
                            .clip(CircleShape)
                            .background(palette.accent)
                    )
                    Spacer(Modifier.height(7.dp))
                }
                content()
                if (style == "editorial-paper") {
                    Spacer(Modifier.height(10.dp))
                    Box(Modifier.fillMaxWidth().height(1.dp).background(palette.border))
                }
            }
        )
    }
}

@Composable
private fun GlyphIcon(
    name: String,
    color: Color,
    modifier: Modifier = Modifier.size(22.dp),
    style: String = "rounded-outline"
) {
    Canvas(modifier = modifier) {
        val s = size.minDimension
        val stroke = s * when (style) {
            "monoline", "precision-outline", "editorial-ink" -> 0.055f
            "gradient-line" -> 0.075f
            "layered-solid" -> 0.105f
            "bold-cutout" -> 0.13f
            "soft-relief" -> 0.095f
            else -> 0.085f
        }
        if (style == "gradient-line") {
            drawCircle(color.copy(alpha = 0.12f), s * 0.48f, Offset(s * 0.5f, s * 0.5f))
        }
        if (style == "layered-solid") {
            drawCircle(color.copy(alpha = 0.10f), s * 0.46f, Offset(s * 0.5f, s * 0.5f))
        }
        fun point(x: Float, y: Float) = Offset(s * x, s * y)
        fun line(x1: Float, y1: Float, x2: Float, y2: Float) {
            drawLine(color, point(x1, y1), point(x2, y2), strokeWidth = stroke)
        }
        fun outlinedPath(points: List<Pair<Float, Float>>, close: Boolean = false) {
            val path = Path()
            points.forEachIndexed { index, p ->
                if (index == 0) path.moveTo(s * p.first, s * p.second)
                else path.lineTo(s * p.first, s * p.second)
            }
            if (close) path.close()
            drawPath(path, color, style = Stroke(width = stroke))
        }
        when (name) {
            "folder" -> {
                outlinedPath(listOf(0.12f to 0.35f, 0.44f to 0.35f, 0.55f to 0.48f, 0.88f to 0.48f, 0.88f to 0.82f, 0.12f to 0.82f), true)
                line(0.12f, 0.35f, 0.12f, 0.23f)
                line(0.12f, 0.23f, 0.42f, 0.23f)
                line(0.42f, 0.23f, 0.52f, 0.35f)
            }
            "text" -> {
                drawRoundRect(color, point(0.20f, 0.12f), androidx.compose.ui.geometry.Size(s * 0.60f, s * 0.76f), cornerRadius = androidx.compose.ui.geometry.CornerRadius(s * 0.07f), style = Stroke(stroke))
                line(0.34f, 0.37f, 0.66f, 0.37f)
                line(0.34f, 0.52f, 0.66f, 0.52f)
                line(0.34f, 0.67f, 0.58f, 0.67f)
            }
            "download" -> {
                line(0.50f, 0.12f, 0.50f, 0.64f)
                line(0.31f, 0.47f, 0.50f, 0.66f)
                line(0.69f, 0.47f, 0.50f, 0.66f)
                line(0.18f, 0.78f, 0.82f, 0.78f)
                line(0.18f, 0.78f, 0.18f, 0.67f)
                line(0.82f, 0.78f, 0.82f, 0.67f)
            }
            "audio" -> {
                val heights = listOf(0.28f, 0.48f, 0.72f, 0.42f, 0.63f, 0.34f)
                heights.forEachIndexed { index, h ->
                    val x = 0.18f + index * 0.13f
                    line(x, 0.5f - h / 2f, x, 0.5f + h / 2f)
                }
            }
            "book" -> {
                outlinedPath(listOf(0.12f to 0.20f, 0.43f to 0.20f, 0.50f to 0.27f, 0.50f to 0.84f, 0.43f to 0.77f, 0.12f to 0.77f), true)
                outlinedPath(listOf(0.88f to 0.20f, 0.57f to 0.20f, 0.50f to 0.27f, 0.50f to 0.84f, 0.57f to 0.77f, 0.88f to 0.77f), true)
                line(0.23f, 0.37f, 0.40f, 0.37f)
                line(0.60f, 0.37f, 0.77f, 0.37f)
            }
            "tools" -> {
                drawCircle(color, s * 0.22f, point(0.5f, 0.5f), style = Stroke(stroke))
                drawCircle(color, s * 0.055f, point(0.5f, 0.5f))
                for (i in 0 until 8) {
                    val angle = i * Math.PI / 4.0
                    val x1 = 0.5f + kotlin.math.cos(angle).toFloat() * 0.27f
                    val y1 = 0.5f + kotlin.math.sin(angle).toFloat() * 0.27f
                    val x2 = 0.5f + kotlin.math.cos(angle).toFloat() * 0.40f
                    val y2 = 0.5f + kotlin.math.sin(angle).toFloat() * 0.40f
                    line(x1, y1, x2, y2)
                }
            }
            "home" -> {
                outlinedPath(listOf(0.12f to 0.48f, 0.50f to 0.16f, 0.88f to 0.48f))
                outlinedPath(listOf(0.23f to 0.43f, 0.23f to 0.84f, 0.77f to 0.84f, 0.77f to 0.43f))
                line(0.44f, 0.84f, 0.44f, 0.59f)
                line(0.44f, 0.59f, 0.59f, 0.59f)
                line(0.59f, 0.59f, 0.59f, 0.84f)
            }
            "apps" -> {
                for (row in 0..1) for (col in 0..1) {
                    drawRoundRect(
                        color,
                        point(0.16f + col * 0.39f, 0.16f + row * 0.39f),
                        androidx.compose.ui.geometry.Size(s * 0.27f, s * 0.27f),
                        cornerRadius = androidx.compose.ui.geometry.CornerRadius(s * 0.06f),
                        style = Stroke(stroke)
                    )
                }
            }
            "settings" -> {
                drawCircle(color, s * 0.31f, point(0.5f, 0.5f), style = Stroke(stroke))
                drawCircle(color, s * 0.10f, point(0.5f, 0.5f), style = Stroke(stroke))
                for (i in 0 until 8) {
                    val angle = i * Math.PI / 4.0
                    line(
                        0.5f + kotlin.math.cos(angle).toFloat() * 0.36f,
                        0.5f + kotlin.math.sin(angle).toFloat() * 0.36f,
                        0.5f + kotlin.math.cos(angle).toFloat() * 0.46f,
                        0.5f + kotlin.math.sin(angle).toFloat() * 0.46f
                    )
                }
            }
            "palette" -> {
                drawCircle(color, s * 0.39f, point(0.5f, 0.5f), style = Stroke(stroke))
                drawCircle(color, s * 0.045f, point(0.34f, 0.38f))
                drawCircle(color, s * 0.045f, point(0.53f, 0.29f))
                drawCircle(color, s * 0.045f, point(0.68f, 0.46f))
                drawCircle(color, s * 0.045f, point(0.42f, 0.64f))
            }
            "back" -> {
                line(0.78f, 0.50f, 0.20f, 0.50f)
                line(0.20f, 0.50f, 0.44f, 0.25f)
                line(0.20f, 0.50f, 0.44f, 0.75f)
            }
            "chevron" -> {
                line(0.36f, 0.18f, 0.66f, 0.50f)
                line(0.66f, 0.50f, 0.36f, 0.82f)
            }
            "check" -> {
                line(0.18f, 0.52f, 0.42f, 0.74f)
                line(0.42f, 0.74f, 0.84f, 0.25f)
            }
        }
    }
}

@Composable
private fun contrastText(palette: RustTheme): Color =
    if (palette.mode in listOf("bento", "brutal", "soft3d", "editorial")) Color.White else palette.background


@Composable
private fun Text(
    text: String,
    modifier: Modifier = Modifier,
    color: Color,
    fontSize: TextUnit,
    fontWeight: FontWeight? = null,
    letterSpacing: TextUnit = TextUnit.Unspecified,
    lineHeight: TextUnit = TextUnit.Unspecified,
    fontFamily: FontFamily? = null,
    textAlign: TextAlign = TextAlign.Start,
    maxLines: Int = Int.MAX_VALUE
) {
    val scale = 0.94f
    val resolvedFont = fontFamily ?: when (LocalRustLiteFontStyle.current) {
        "editorial-serif" -> FontFamily.Serif
        "industrial-sans", "grotesk" -> FontFamily.SansSerif
        else -> FontFamily.SansSerif
    }
    BasicText(
        text = text,
        modifier = modifier,
        style = TextStyle(
            color = color,
            fontSize = if (fontSize != TextUnit.Unspecified) fontSize * scale else fontSize,
            fontWeight = fontWeight,
            letterSpacing = letterSpacing,
            lineHeight = if (lineHeight != TextUnit.Unspecified) lineHeight * 0.97f else lineHeight,
            fontFamily = resolvedFont,
            textAlign = textAlign
        ),
        maxLines = maxLines
    )
}
