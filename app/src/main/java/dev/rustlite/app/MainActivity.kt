package dev.rustlite.app

import android.os.Build
import android.os.Bundle
import android.content.ComponentName
import android.content.pm.PackageManager
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge

class MainActivity : ComponentActivity() {
    private val launcherAliases = mapOf(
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

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        restoreLauncherIcon()
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
        )
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }
        setContent {
            RustLiteApp(activity = this)
        }
    }

    private fun restoreLauncherIcon() {
        val preferences = getSharedPreferences("rustlite-preferences", MODE_PRIVATE)
        val selected = preferences.getString("launcher_icon", "smoked-dark") ?: "smoked-dark"
        val active = if (selected in launcherAliases) selected else "smoked-dark"
        launcherAliases.forEach { (themeId, aliasName) ->
            runCatching {
                packageManager.setComponentEnabledSetting(
                    ComponentName(this, "${packageName}.$aliasName"),
                    if (themeId == active) PackageManager.COMPONENT_ENABLED_STATE_ENABLED
                    else PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    PackageManager.DONT_KILL_APP
                )
            }
        }
    }
}
