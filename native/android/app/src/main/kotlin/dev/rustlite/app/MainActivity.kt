package dev.rustlite.app

import android.app.Application
import android.content.ComponentName
import android.content.pm.PackageManager
import android.os.Bundle
import android.os.FileObserver
import android.os.Handler
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import dev.realnative.nm.storage.AndroidAppPaths
import dev.realnative.nm.storage.KeystoreSecureStorage
import dev.rustlite.app.ui.Platform
import dev.rustlite.app.ui.RealNative
import dev.rustlite.app.ui.RealNativeRoot
import java.io.File

class App : Application() {
    private val launcherAliases = listOf(
        "IconClassicFrost", "IconSmokedGlass", "IconAuroraGlass",
        "IconCrystalGlass", "IconLayeredLiquid", "IconBentoMinimal",
        "IconNeoBrutalist", "IconTactileSoft3D", "IconEditorialMinimal",
    )
    private val mainHandler = Handler(Looper.getMainLooper())
    private var iconSelectionObserver: FileObserver? = null

    override fun onCreate() {
        super.onCreate()
        RealNative.install(Platform(appPaths = AndroidAppPaths(this), secureStorage = KeystoreSecureStorage(this)))
        applyLauncherIcon()
        iconSelectionObserver = object : FileObserver(filesDir.absolutePath, FileObserver.CLOSE_WRITE) {
            override fun onEvent(event: Int, path: String?) {
                if (path == "icon-selection" && event and FileObserver.CLOSE_WRITE != 0) {
                    mainHandler.post { applyLauncherIcon() }
                }
            }
        }.apply { startWatching() }
    }

    private fun applyLauncherIcon() {
        val selected = runCatching { File(filesDir, "icon-selection").readText().trim().toInt() }.getOrDefault(5).coerceIn(0, 8)
        launcherAliases.forEachIndexed { index, alias ->
            val state = if (index == selected) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED
            packageManager.setComponentEnabledSetting(ComponentName(packageName, "$packageName.$alias"), state, PackageManager.DONT_KILL_APP)
        }
    }
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val screen = if (BuildConfig.DEBUG) intent.getStringExtra("rn-screen") else null
        setContent { RealNativeRoot(screen) }
    }
}
