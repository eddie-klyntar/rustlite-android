package dev.rustlite.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val Ink = Color(0xFF0B0A12)
private val Panel = Color(0xFF191624)
private val PanelRaised = Color(0xFF211D30)
private val Violet = Color(0xFFB477FF)
private val Muted = Color(0xFFAAA4B9)
private val White = Color(0xFFF7F3FF)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.statusBarColor = android.graphics.Color.rgb(11, 10, 18)
        window.navigationBarColor = android.graphics.Color.rgb(11, 10, 18)

        setContent {
            MaterialTheme(
                colorScheme = darkColorScheme(
                    background = Ink,
                    surface = Panel,
                    primary = Violet,
                    onBackground = White,
                    onSurface = White
                )
            ) {
                RustLiteHome()
            }
        }
    }
}

private data class AppModule(
    val symbol: String,
    val name: String,
    val detail: String,
    val accent: Color
)

@Composable
private fun RustLiteHome() {
    val rustStatus = remember { RustBridge.greeting() }
    val modules = listOf(
        AppModule("▣", "Files", "Storage, archives and folders", Color(0xFFFFC36B)),
        AppModule("▤", "Text", "Notes and document editing", Color(0xFF9EBAFF)),
        AppModule("↓", "Fetch", "Downloads and queues", Color(0xFFB88AFF)),
        AppModule("♫", "Audio", "Your offline music library", Color(0xFFFF83B4)),
        AppModule("◫", "Reader", "PDFs, ebooks and documents", Color(0xFFFFA77E)),
        AppModule("⌘", "Tools", "Useful everyday utilities", Color(0xFF81D8C7))
    )

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = Ink
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 22.dp, vertical = 18.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(
                                Brush.linearGradient(
                                    listOf(Color(0xFF9D4DFF), Color(0xFF5831A0))
                                )
                            ),
                        contentAlignment = Alignment.Center
                    ) {
                        Text("R", color = White, fontSize = 25.sp, fontWeight = FontWeight.Black)
                    }
                    Column(modifier = Modifier.padding(start = 11.dp)) {
                        Text("RustLite", color = White, fontSize = 23.sp, fontWeight = FontWeight.Bold)
                        Text("MAKE ROOM FOR MORE.", color = Muted, fontSize = 9.sp, letterSpacing = 1.3.sp)
                    }
                }
                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(PanelRaised)
                        .padding(horizontal = 13.dp, vertical = 9.dp)
                ) {
                    Text("v0.1.0", color = Violet, fontSize = 11.sp, fontWeight = FontWeight.SemiBold)
                }
            }

            Spacer(Modifier.height(30.dp))

            Text("A lighter way to do more.", color = White, fontSize = 29.sp, fontWeight = FontWeight.Bold, lineHeight = 34.sp)
            Spacer(Modifier.height(8.dp))
            Text(
                "Modern everyday apps, thoughtfully designed for every Android device.",
                color = Muted,
                fontSize = 14.sp,
                lineHeight = 21.sp
            )

            Spacer(Modifier.height(22.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(20.dp))
                    .background(
                        Brush.linearGradient(
                            listOf(Color(0xFF38215B), Color(0xFF211A35), Color(0xFF171422))
                        )
                    )
                    .padding(17.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("BUILT FOR THE LONG RUN", color = Color(0xFFD9B9FF), fontSize = 10.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp)
                    Spacer(Modifier.height(7.dp))
                    Text("Less overhead.\nMore possibility.", color = White, fontSize = 20.sp, fontWeight = FontWeight.Bold, lineHeight = 25.sp)
                    Spacer(Modifier.height(7.dp))
                    Text("Offline-first · Efficient · Modular", color = Color(0xFFC5B8D9), fontSize = 11.sp)
                }
                Box(
                    modifier = Modifier
                        .size(66.dp)
                        .clip(CircleShape)
                        .background(Color(0x33201135)),
                    contentAlignment = Alignment.Center
                ) {
                    Text("⚡", fontSize = 33.sp)
                }
            }

            Spacer(Modifier.height(27.dp))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text("Your apps", color = White, fontSize = 19.sp, fontWeight = FontWeight.Bold)
                Text("THE RUSTLITE SUITE", color = Muted, fontSize = 9.sp, letterSpacing = 1.sp)
            }
            Spacer(Modifier.height(13.dp))

            modules.chunked(2).forEach { pair ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    pair.forEach { module ->
                        ModuleCard(module, Modifier.weight(1f))
                    }
                    if (pair.size == 1) Spacer(Modifier.weight(1f))
                }
                Spacer(Modifier.height(12.dp))
            }

            Spacer(Modifier.height(12.dp))
            Text("PROJECT PRINCIPLES", color = Muted, fontSize = 10.sp, letterSpacing = 1.3.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(12.dp))

            PrincipleRow("01", "Remove waste, not features", "Keep the useful things. Lose the unnecessary weight.")
            PrincipleRow("02", "Respect older hardware", "Performance is a design requirement, not an afterthought.")
            PrincipleRow("03", "Choose the right technology", "Rust, Kotlin and the best framework for each job.")

            Spacer(Modifier.height(18.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(Panel)
                    .padding(13.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(
                    modifier = Modifier
                        .size(8.dp)
                        .clip(CircleShape)
                        .background(if (rustStatus.contains("online", true)) Color(0xFF62D69B) else Color(0xFFFFC36B))
                )
                Column(modifier = Modifier.padding(start = 10.dp)) {
                    Text("RUST ENGINE", color = White, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    Text(rustStatus, color = Muted, fontSize = 10.sp)
                }
            }

            Spacer(Modifier.height(22.dp))
            Text(
                "RUSTLITE  ·  EARLY ACCESS FOUNDATION",
                modifier = Modifier.fillMaxWidth(),
                color = Color(0xFF716B80),
                fontSize = 9.sp,
                letterSpacing = 1.sp
            )
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun ModuleCard(module: AppModule, modifier: Modifier = Modifier) {
    Card(
        modifier = modifier
            .height(126.dp)
            .clickable { },
        shape = RoundedCornerShape(19.dp),
        colors = CardDefaults.cardColors(containerColor = Panel)
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(14.dp),
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            Box(
                modifier = Modifier
                    .size(37.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(module.accent.copy(alpha = 0.14f)),
                contentAlignment = Alignment.Center
            ) {
                Text(module.symbol, color = module.accent, fontSize = 21.sp, fontWeight = FontWeight.Bold)
            }
            Column {
                Text(module.name, color = White, fontSize = 15.sp, fontWeight = FontWeight.Bold)
                Spacer(Modifier.height(3.dp))
                Text(module.detail, color = Muted, fontSize = 10.sp, lineHeight = 13.sp)
            }
        }
    }
}

@Composable
private fun PrincipleRow(number: String, title: String, description: String) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.Top
    ) {
        Text(number, color = Violet, fontSize = 11.sp, fontWeight = FontWeight.Bold)
        Column(modifier = Modifier.padding(start = 13.dp)) {
            Text(title, color = White, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.height(3.dp))
            Text(description, color = Muted, fontSize = 11.sp, lineHeight = 16.sp)
        }
    }
}

private object RustBridge {
    private val loaded: Boolean = try {
        System.loadLibrary("rustlite_core")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    }

    fun greeting(): String =
        if (loaded) nativeGreeting() else "Rust library not loaded — check the native build step"

    private external fun nativeGreeting(): String
}
