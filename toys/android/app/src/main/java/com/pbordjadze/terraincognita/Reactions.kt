// The reader's reaction to the open toy (toy-kit's chrome.rs `Reaction`; painting-company, Nov 30 2026: little
// reaction buttons in the app, the signal for deciding which toys stay): a tonal icon button beside the info
// button whose Material 3 menu offers "Love it" or "Meh", and apart from them "Feels laggy"; picking a chosen one
// again takes it back.
package com.pbordjadze.terraincognita

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.FavoriteBorder
import androidx.compose.material.icons.outlined.Face
import androidx.compose.material.icons.outlined.Warning
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp

@Composable
fun ReactionButton(r: Chrome.Reaction, view: TerraView) {
    var open by remember { mutableStateOf(false) }
    val haptics = LocalHapticFeedback.current
    fun pick(feel: String?, laggy: Boolean) {
        view.tell(Say.react(feel, laggy))
        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
        open = false
    }
    val state = listOfNotNull(
        when (r.feel) { "love" -> "Loved"; "meh" -> "Meh"; else -> null },
        if (r.laggy) "Laggy" else null,
    ).joinToString(", ")
    Box(Modifier.padding(vertical = 12.dp)) {
        FilledTonalIconButton(
            onClick = { open = true },
            colors = glass(),
            modifier = Modifier.semantics { if (state.isNotEmpty()) stateDescription = state },
        ) {
            val icon = when {
                r.feel == "love" -> Icons.Filled.Favorite
                r.feel == "meh" -> Icons.Outlined.Face
                r.laggy -> Icons.Outlined.Warning
                else -> Icons.Filled.FavoriteBorder
            }
            Icon(icon, contentDescription = "Your reaction")
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            @Composable
            fun item(label: String, on: Boolean, lead: androidx.compose.ui.graphics.vector.ImageVector, act: () -> Unit) =
                DropdownMenuItem(
                    text = { Text(label) },
                    onClick = act,
                    leadingIcon = { Icon(lead, contentDescription = null) },
                    trailingIcon = { if (on) Icon(Icons.Filled.Check, contentDescription = "Chosen") },
                )
            item("Love it", r.feel == "love", Icons.Filled.FavoriteBorder) { pick(if (r.feel == "love") null else "love", r.laggy) }
            item("Meh", r.feel == "meh", Icons.Outlined.Face) { pick(if (r.feel == "meh") null else "meh", r.laggy) }
            HorizontalDivider()
            item("Feels laggy", r.laggy, Icons.Outlined.Warning) { pick(r.feel, !r.laggy) }
        }
    }
}
