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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.view.WindowCompat

class MainActivity : ComponentActivity() {
    private var chrome by mutableStateOf<Chrome?>(null)
    private var reader by mutableStateOf(false)
    private lateinit var view: TerraView
    private val readerListener = AccessibilityManager.TouchExplorationStateChangeListener { readerChanged() }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // the toy is dark under the bars more often than not: light icons on it
        enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
        view = TerraView(this) { chrome = it }
        view.openAtStart = intent?.getStringExtra("toy")
        getSystemService(AccessibilityManager::class.java)?.addTouchExplorationStateChangeListener(readerListener)
        setContent {
            TerraTheme {
                // the bars' icons as dark as the picture under them is light (the Earth's paper), else light
                val lightTop = chrome?.lightTop == true
                LaunchedEffect(lightTop) {
                    WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = lightTop
                }
                Screen(view, chrome, reader)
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
