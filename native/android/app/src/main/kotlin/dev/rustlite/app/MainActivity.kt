package dev.rustlite.app

import android.app.Application
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import dev.realnative.nm.storage.AndroidAppPaths
import dev.realnative.nm.storage.KeystoreSecureStorage
import dev.rustlite.app.ui.Platform
import dev.rustlite.app.ui.RealNative
import dev.rustlite.app.ui.RealNativeRoot

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        RealNative.install(
            Platform(
                appPaths = AndroidAppPaths(this),
                secureStorage = KeystoreSecureStorage(this),
            )
        )
    }
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val screen = if (BuildConfig.DEBUG) intent.getStringExtra("rn-screen") else null
        setContent { RealNativeRoot(screen) }
    }
}
