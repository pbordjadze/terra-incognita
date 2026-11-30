// The toy's sheet in Material 3 (toy-kit's chrome.rs `Sheet`): the rules page (its name and place, the lines, the
// note, each rule as a list item with its switch, the style's credit, "Show me" and "Where this comes from") or the
// origins page in its place, with a back arrow. Every change is the kit's: the sheet says what the reader did
// (`tell`) and shows what the chrome says next.
package com.pbordjadze.terraincognita

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

@Composable
fun SheetContent(s: Chrome.Sheet, about: Chrome.About?, view: TerraView) {
    val origins = s.page == "origins"
    val context = LocalContext.current
    // fitted to its words, up to a little over half the screen; past that it scrolls, the toy still live above
    val most = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(max = most)
            .windowInsetsPadding(WindowInsets.navigationBars),
    ) {
        Row(Modifier.fillMaxWidth().padding(start = 8.dp, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            if (origins) {
                IconButton(onClick = { view.tell(Say.RULES) }) {
                    Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back to the rules")
                }
            } else {
                Spacer(Modifier.width(16.dp))
            }
            Column(Modifier.weight(1f)) {
                Text(
                    if (origins) "Where this comes from" else about?.name ?: "",
                    style = MaterialTheme.typography.titleLarge,
                )
                if (!origins && !about?.place.isNullOrEmpty()) {
                    Text(about.place, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            if (!origins) {
                IconButton(onClick = { Share.share(context, view, about) }) {
                    Icon(Icons.Filled.Share, contentDescription = "Share")
                }
            }
            IconButton(onClick = { view.tell(Say.CLOSE) }) {
                Icon(Icons.Filled.Close, contentDescription = "Close")
            }
        }
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Column(Modifier.padding(horizontal = 24.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                for (line in s.lines) Text(line, style = MaterialTheme.typography.bodyLarge)
                if (s.note.isNotEmpty()) {
                    Text(s.note, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            if (s.switches.isNotEmpty()) {
                Column {
                    for ((i, sw) in s.switches.withIndex()) Rule(sw, i, view)
                }
            }
            if (s.style != null || s.demo || s.origins) {
                Column(Modifier.padding(horizontal = 24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    s.style?.let {
                        Text(it.credit, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (s.demo || s.origins) Buttons(s, view)
                }
            }
        }
    }
}

/** A rule as a list item: its words, its switch, the whole row a target. */
@Composable
private fun Rule(sw: Chrome.Switch, i: Int, view: TerraView) {
    ListItem(
        headlineContent = { Text(sw.label) },
        trailingContent = { Switch(checked = sw.on, onCheckedChange = null) },
        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        modifier = Modifier
            .padding(horizontal = 8.dp)
            .toggleable(value = sw.on, role = Role.Switch) { view.tell(Say.switch(i, it)) },
    )
}

@Composable
private fun Buttons(s: Chrome.Sheet, view: TerraView) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (s.demo) {
            FilledTonalButton(onClick = { view.tell(Say.demo()) }, contentPadding = ButtonDefaults.ButtonWithIconContentPadding) {
                Icon(Icons.Filled.PlayArrow, contentDescription = null, Modifier.size(ButtonDefaults.IconSize))
                Spacer(Modifier.size(ButtonDefaults.IconSpacing))
                Text("Show me")
            }
        }
        if (s.origins) {
            TextButton(onClick = { view.tell(Say.ORIGINS) }) {
                Text("Where this comes from")
                Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null, Modifier.size(ButtonDefaults.IconSize))
            }
        }
    }
}
