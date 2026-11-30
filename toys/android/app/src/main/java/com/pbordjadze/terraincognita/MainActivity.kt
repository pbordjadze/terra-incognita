// Terra on Android (toys/android/README.md): one activity, edge to edge, the toy's surface under Material 3's own
// controls, coloured from the phone's wallpaper where it gives colours (Android 12 on: Pixels' and Samsung's
// Material You), and the system's back (predictive, with its preview) as the chrome's way back.
package com.pbordjadze.terraincognita

import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.accessibility.AccessibilityManager
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext

class MainActivity : ComponentActivity() {
    private var chrome by mutableStateOf<Chrome?>(null)
    private var reader by mutableStateOf(false)
    private var failed by mutableStateOf(false)
    private lateinit var view: TerraView
    private val readerListener = AccessibilityManager.TouchExplorationStateChangeListener { readerChanged() }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // the toy is dark under the bars more often than not: light icons on it
        enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
        view = TerraView(this) { chrome = it }
        view.openAtStart = intent?.getStringExtra("toy")
        view.onStarted = { started -> failed = !started }
        getSystemService(AccessibilityManager::class.java)?.addTouchExplorationStateChangeListener(readerListener)
        setContent {
            TerraTheme {
                Screen(view, chrome, reader)
                if (failed) StartFailed()
            }
        }
    }

    /** TalkBack on or off: only while it runs does the chrome carry the toy's buttons. */
    private fun readerChanged() {
        reader = getSystemService(AccessibilityManager::class.java)?.isTouchExplorationEnabled == true
        view.reader = reader
    }

    override fun onResume() {
        super.onResume()
        view.away(false)
        readerChanged()
    }

    override fun onPause() {
        view.away(true)
        super.onPause()
    }

    override fun onDestroy() {
        getSystemService(AccessibilityManager::class.java)?.removeTouchExplorationStateChangeListener(readerListener)
        view.release()
        super.onDestroy()
    }
}

/** Material 3, in the wallpaper's colours where the phone has them, light or dark as the system is. */
@Composable
fun TerraTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val context = LocalContext.current
    val scheme = when {
        Build.VERSION.SDK_INT >= 31 -> if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        dark -> darkColorScheme()
        else -> lightColorScheme()
    }
    MaterialTheme(colorScheme = scheme, content = content)
}

/** Over the surface when Terra could not start on this phone's graphics: words, not a black screen. */
@Composable
fun StartFailed() {
    Box(Modifier.fillMaxSize().padding(32.dp), contentAlignment = Alignment.Center) {
        Text(
            "Terra couldn't start on this phone's graphics.",
            color = androidx.compose.ui.graphics.Color.White,
            style = MaterialTheme.typography.titleMedium,
            textAlign = TextAlign.Center,
        )
    }
}
