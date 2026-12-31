// The switch between the museum's wings as Earths of their own (toy-kit's chrome.rs `Halls`; Terra's halls.rs):
// Place, Animation, Sound, Science, as Material 3's single-choice segmented buttons, at the foot of the bare
// Earth. A pick tells the kit (`In::Hall`), which dissolves the Earth into that wing's and moves every light to
// where its film, its instrument or its study came from.
package com.pbordjadze.terraincognita

import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HallsSwitch(h: Chrome.Halls, view: TerraView, modifier: Modifier = Modifier) {
    val haptics = LocalHapticFeedback.current
    SingleChoiceSegmentedButtonRow(modifier.semantics { contentDescription = "Museum" }) {
        h.wings.forEachIndexed { i, w ->
            SegmentedButton(
                selected = w.kind == h.shown,
                onClick = {
                    if (w.kind != h.shown) {
                        view.tell(Say.hall(w.kind))
                        haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    }
                },
                shape = SegmentedButtonDefaults.itemShape(index = i, count = h.wings.size),
                colors = SegmentedButtonDefaults.colors(
                    activeContainerColor = Color.White.copy(alpha = 0.22f),
                    activeContentColor = Color.White,
                    inactiveContainerColor = Color.Black.copy(alpha = 0.35f),
                    inactiveContentColor = Color.White.copy(alpha = 0.85f),
                    activeBorderColor = Color.White.copy(alpha = 0.35f),
                    inactiveBorderColor = Color.White.copy(alpha = 0.35f),
                ),
                icon = {},
            ) { Text(w.name, maxLines = 1) }
        }
    }
}
