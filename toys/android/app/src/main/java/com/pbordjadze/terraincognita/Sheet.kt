// The toy's sheet in Material 3 (toy-kit's chrome.rs `Sheet`): the rules page (its name and place, each rule as a
// list item with its switch, "Show me" and "Where this comes from", then the lines, the note and the style's credit)
// or the origins page in its place (the museum card's labels), with a back arrow. Every change is the kit's: the sheet says what the reader did
// (`tell`) and shows what the chrome says next.
package com.pbordjadze.terraincognita

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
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
            // what a finger can do first (the switches, "Show me"), then the words, then the credit
            if (s.switches.isNotEmpty()) {
                Column {
                    for ((i, sw) in s.switches.withIndex()) Rule(sw, i, view)
                }
            }
            if (s.demo || s.origins) {
                Column(Modifier.padding(horizontal = 24.dp)) { Buttons(s, view) }
            }
            Column(Modifier.padding(horizontal = 24.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                for (line in s.lines) Text(line, style = MaterialTheme.typography.bodyLarge)
                if (s.note.isNotEmpty()) {
                    Text(s.note, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                s.style?.let {
                    Text(it.credit, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            for (e in s.exhibits) Exhibit(e, context)
        }
    }
}

/** A museum label: what it credits, the work in italic serif, who/where/when, how it was made, and a link out to the
 *  original (the browser, outside the app). */
@Composable
private fun Exhibit(e: Chrome.Exhibit, context: android.content.Context) {
    val dim = MaterialTheme.colorScheme.onSurfaceVariant
    Column(Modifier.padding(start = 24.dp, end = 24.dp, top = 14.dp)) {
        Text(
            when (e.kind) { "look" -> "THE LOOK"; "sound" -> "THE SOUND"; else -> "THE REAL THING" },
            style = MaterialTheme.typography.labelSmall, color = dim,
        )
        Spacer(Modifier.size(4.dp))
        Text(e.title, style = MaterialTheme.typography.titleLarge.copy(fontFamily = FontFamily.Serif, fontStyle = FontStyle.Italic))
        Text(e.by, style = MaterialTheme.typography.bodyMedium, color = dim)
        Spacer(Modifier.size(2.dp))
        Text(e.how, style = MaterialTheme.typography.bodyLarge)
        e.see?.let { see ->
            TextButton(
                onClick = { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(see.url))) },
                contentPadding = PaddingValues(0.dp),
            ) {
                Text(see.label)
                Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null, Modifier.padding(start = 4.dp).size(16.dp))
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
