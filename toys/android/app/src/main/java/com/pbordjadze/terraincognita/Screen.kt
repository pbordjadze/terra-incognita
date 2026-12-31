// The chrome around the toy in Material 3 (toy-kit's chrome.rs says what; this says how on Android): a tonal back
// button and the system's back for the way back, a tonal info button for the mark with an amber badge while a rule
// is off, the demo's line on a small translucent surface, the toy's own words where it places them, its quiet title
// line, TalkBack's buttons over the toy's lights, and the sheet as a standard bottom sheet (Sheet.kt) that leaves
// the toy live above it.
package com.pbordjadze.terraincognita

import android.provider.Settings
import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.BottomSheetScaffold
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetScaffoldState
import androidx.compose.material3.rememberStandardBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView

/** The largest font scale the toy's own words take: the kit gives them room up to this (toy-kit's `chrome::In::Text`). */
const val LARGEST_WORDS = 1.7f

/** The mark's amber, the same as the iPhone's dot: a rule is switched off. */
val Amber = Color(0xFFFFB833)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Screen(view: TerraView, chrome: Chrome?, reader: Boolean) {
    val sheetState = rememberStandardBottomSheetState(initialValue = SheetValue.Hidden, skipHiddenState = false)
    val scaffold = rememberBottomSheetScaffoldState(bottomSheetState = sheetState)
    val now by rememberUpdatedState(chrome)
    val open = chrome?.sheet != null

    // the sheet as the chrome says: up when it opens, put away when the kit closes it
    LaunchedEffect(open) { if (open) sheetState.expand() else if (sheetState.currentValue != SheetValue.Hidden) sheetState.hide() }
    // swiped down by the reader (to hidden, or to the peek, which at 0 dp is as hidden): the kit closes its sheet
    LaunchedEffect(sheetState) {
        var was = sheetState.currentValue
        snapshotFlow { sheetState.currentValue }.collect { v ->
            if (was == SheetValue.Expanded && v != SheetValue.Expanded && now?.sheet != null) view.tell(Say.CLOSE)
            was = v
        }
    }
    // the system's back: the origins back to the rules, else the kit's way back (which closes the sheet or the
    // demo first)
    BackHandler(enabled = chrome?.back != null || open || chrome?.caption != null) {
        if (now?.sheet?.page == "origins") view.tell(Say.RULES) else view.tell(Say.back())
    }

    BottomSheetScaffold(
        scaffoldState = scaffold,
        sheetPeekHeight = 0.dp,
        sheetContent = {
            val s = chrome?.sheet
            if (s != null) SheetContent(s, chrome.about, view) else Spacer(Modifier.height(1.dp))
        },
        sheetSwipeEnabled = true,
        // translucent, as the iPhone's glass sheet is: the toy dimly behind it
        sheetContainerColor = MaterialTheme.colorScheme.surfaceContainerLow.copy(alpha = 0.9f),
        containerColor = Color.Black,
    ) {
        Box(Modifier.fillMaxSize()) {
            AndroidView(factory = { view }, modifier = Modifier.fillMaxSize())
            if (chrome != null) Around(chrome, view, reader)
        }
    }
}

@Composable
private fun Around(c: Chrome, view: TerraView, reader: Boolean) {
    c.label?.let {
        // (capped as the kit was told, so the words fit the room it gave them)
        val d = LocalDensity.current
        CompositionLocalProvider(LocalDensity provides Density(d.density, d.fontScale.coerceAtMost(LARGEST_WORDS))) { Words(it) }
    }
    // (keyed by label, so a light keeps its node, and TalkBack its focus, as the Earth turns the order)
    if (reader) for ((i, b) in c.buttons.withIndex()) key(b.label) {
        Box(
            Modifier
                .offset((b.x - 24).dp, (b.y - 24).dp)
                .size(48.dp)
                .semantics {
                    contentDescription = b.label
                    role = Role.Button
                    onClick { view.tell(Say.press(i)); true }
                }
                .clickable { view.tell(Say.press(i)) },
        )
    }
    Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)) {
        AnimatedVisibility(c.back != null && c.backShown, Modifier.align(Alignment.TopStart).padding(12.dp), enter = fadeIn(), exit = fadeOut()) {
            FilledTonalIconButton(onClick = { view.tell(Say.back()) }, colors = glass()) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = c.back ?: "Back")
            }
        }
        // the quiet title (a toy's, or a tagline on the Earth) as a centre-aligned top app bar's: centred, as far from
        // each side as the wider side's buttons reach and 8 dp more (back or info 60 dp in, the reaction 120), at most
        // 260 dp; a line too long wraps to a second, never cut short before it
        c.title?.let {
            val left = if (c.back != null && c.backShown) 60 else 0
            val right = if (c.together != null) 180 else if (c.reaction != null) 120 else if (c.mark.what != "none") 60 else 0
            val side = (maxOf(left, right) + 8).dp
            Text(
                it,
                Modifier.align(Alignment.TopCenter).padding(start = side, top = 22.dp, end = side).widthIn(max = 260.dp),
                color = Color.White.copy(alpha = 0.55f),
                style = MaterialTheme.typography.labelMedium,
                textAlign = TextAlign.Center,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
        }
        // the reaction (Reactions.kt) beside the info button, the pair as a top app bar's actions
        Row(Modifier.align(Alignment.TopEnd), verticalAlignment = Alignment.CenterVertically) {
            AnimatedVisibility(c.together != null, enter = fadeIn(), exit = fadeOut()) {
                c.together?.let { TogetherButton(it, view) }
            }
            AnimatedVisibility(c.reaction != null, enter = fadeIn(), exit = fadeOut()) {
                c.reaction?.let { ReactionButton(it, view) }
            }
            AnimatedVisibility(c.mark.what != "none", Modifier.padding(12.dp), enter = fadeIn(), exit = fadeOut()) {
                BadgedBox(badge = { if (c.mark.off) Badge(containerColor = Amber) }) {
                    FilledTonalIconButton(
                        onClick = { view.tell(Say.mark()) },
                        colors = glass(),
                        modifier = Modifier
                            .glint(c.mark.glint)
                            .semantics { if (c.mark.off) stateDescription = "A rule is off" },
                    ) {
                        if (c.mark.what == "demo") Icon(Icons.Filled.PlayArrow, contentDescription = "Show me")
                        else Icon(Icons.Outlined.Info, contentDescription = "About this toy")
                    }
                }
            }
        }
        // round a big screen, while this is the screen: the code to join, in a corner while it plays (Together.kt)
        c.together?.takeIf { it.screen && it.role == "screen" && it.state == "open" }?.join?.let {
            JoinCorner(it, Modifier.align(Alignment.BottomStart).padding(16.dp))
        }
        // the museum's wings' Earths (Halls.kt), at the foot of the bare Earth
        AnimatedVisibility(
            c.halls != null,
            Modifier.align(Alignment.BottomCenter).padding(bottom = 20.dp, start = 16.dp, end = 16.dp),
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            c.halls?.let { HallsSwitch(it, view) }
        }
        AnimatedVisibility(
            c.caption != null,
            Modifier.align(Alignment.BottomCenter).padding(bottom = 28.dp, start = 24.dp, end = 24.dp),
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            Surface(
                shape = RoundedCornerShape(20.dp),
                color = MaterialTheme.colorScheme.surfaceContainerHigh.copy(alpha = 0.85f),
            ) {
                Text(
                    c.caption ?: "",
                    // (TalkBack reads the demo's line as it comes, as VoiceOver announces it)
                    Modifier
                        .padding(horizontal = 16.dp, vertical = 10.dp)
                        .semantics { liveRegion = LiveRegionMode.Polite },
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}

/** Tonal, but translucent over the toy. */
@Composable
internal fun glass() = IconButtonDefaults.filledTonalIconButtonColors(
    containerColor = MaterialTheme.colorScheme.surfaceContainerHigh.copy(alpha = 0.82f),
)

/** The toy's own words in its box: a heading, a quieter line, plain lines (Terra's postcard). */
@Composable
private fun Words(l: Chrome.Label) {
    if (l.at.size != 4) return
    val ink = if (l.dark) Color(0xFF1C1C1E) else Color.White
    Column(
        Modifier
            .offset(l.at[0].dp, l.at[1].dp)
            .width(l.at[2].dp)
            .alpha(l.alpha.toFloat())
            .semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
    ) {
        for ((i, line) in l.lines.withIndex()) {
            when (i) {
                0 -> Text(line, color = ink, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                1 -> Text(line, Modifier.padding(top = 2.dp), color = ink.copy(alpha = 0.6f), style = MaterialTheme.typography.bodyMedium)
                else -> Text(line, color = ink.copy(alpha = 0.85f), style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

/** A ring breathing out of the button, once, as `on` turns true (a toy's first demo ending; none when animations
 *  are off, as Remove animations sets them). */
@Composable
private fun Modifier.glint(on: Boolean): Modifier {
    val context = LocalContext.current
    val u = remember { Animatable(1f) }
    LaunchedEffect(on) {
        val still = Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        if (on && !still) {
            u.snapTo(0f)
            u.animateTo(1f, tween(1600, easing = LinearOutSlowInEasing))
        }
    }
    return drawBehind {
        val k = u.value
        if (k < 1f) {
            drawCircle(
                Color.White.copy(alpha = (1f - k) * (1f - k) * 0.9f),
                radius = size.minDimension / 2f * (1f + 0.9f * k),
                style = Stroke(1.5.dp.toPx()),
            )
        }
    }
}
