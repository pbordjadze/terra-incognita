// Playing together (toy-kit's together.rs; Dec 28 2026): a toy friends can play at once, each on their own phone or in
// a browser. A tonal icon button beside the reaction opens a Material 3 menu: "Start a game" (a new room, its code
// made by the kit) or "Join with a code" (a dialog with a field); in a room, its code, "Send the link" (the web's
// address with the code, which a friend without the app opens in a browser), "Copy the code" and "Leave". The one
// socket to the relay (tools/together/) is `Socket`'s: it passes what it hears to the kit as it is, on the main
// thread. The relay keeps nothing and nothing names anyone. A toy played round one big screen offers "Show it on this
// screen"; while this is the screen, its menu shows the QR code to join (and `JoinCorner` keeps it in a corner while it
// plays), and a pad's menu says to watch the screen.
package com.pbordjadze.terraincognita

import android.content.ClipData
import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.em
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.outlined.Person
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.ui.unit.dp
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject
import java.util.concurrent.TimeUnit

const val RELAY = "wss://terra-together.paul-bordjadze.workers.dev"
const val WEB_LINK = "https://paulbordjadze.com/terraforma/"

/** The one socket to the relay, as the kit asks (`together` events): open a path, send a text, close. */
class Socket(private val view: TerraView) {
    companion object {
        /** One client for every view (its threads and pool are shared, never one per view). */
        private val client: OkHttpClient by lazy { OkHttpClient.Builder().pingInterval(20, TimeUnit.SECONDS).build() }
    }
    private val main = Handler(Looper.getMainLooper())
    private var ws: WebSocket? = null

    fun op(o: JSONObject) {
        when (o.optString("op")) {
            "open" -> open(o.optString("path"))
            "send" -> ws?.send(o.optString("text"))
            else -> close()
        }
    }

    fun close() {
        ws?.close(1000, null)
        ws = null
    }

    private fun open(path: String) {
        close()
        val request = runCatching { Request.Builder().url(RELAY + path).header("User-Agent", "Terra").build() }.getOrNull()
        if (request == null) { view.tell(Say.CLOSED); return }
        lateinit var mine: WebSocket
        // (each word on the main thread, and only while this socket is the one open)
        fun later(act: () -> Unit) {
            main.post { if (ws === mine) act() }
        }
        mine = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) { later { view.tell(Say.OPENED) } }
            override fun onMessage(webSocket: WebSocket, text: String) { later { view.tell(Say.got(text)) } }
            override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
                // (the relay closed it: answer, so OkHttp finishes the close, and tell the kit now)
                webSocket.close(1000, null)
                later { ws = null; view.tell(Say.CLOSED) }
            }
            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) { later { ws = null; view.tell(Say.CLOSED) } }
            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) { later { ws = null; view.tell(Say.CLOSED) } }
        })
        ws = mine
    }
}

/** The button's state for TalkBack, in a room: its code, and who is here. */
private fun described(t: Chrome.Together, friends: Int): String {
    val spelled = (t.code ?: "").toList().joinToString(" ")
    return when {
        t.screen && t.role == "screen" -> "On the big screen, code $spelled, $friends ${if (friends == 1) "phone" else "phones"} joined"
        t.screen && t.role == "pad" -> "This phone plays the big screen's game, code $spelled"
        else -> "Code ${t.code ?: ""}, ${t.here} here"
    }
}

@Composable
fun TogetherButton(t: Chrome.Together, view: TerraView) {
    var open by remember { mutableStateOf(false) }
    var asking by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val inRoom = t.state in setOf("open", "opening", "lost")
    val friends = maxOf(0, t.here - 1)
    Box(Modifier.padding(vertical = 12.dp)) {
        FilledTonalIconButton(
            onClick = { open = true },
            colors = glass(),
            modifier = Modifier.semantics { if (inRoom) stateDescription = described(t, friends) },
        ) {
            Icon(if (inRoom) Icons.Filled.Person else Icons.Outlined.Person, contentDescription = "Play together")
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            @Composable
            fun item(label: String, lead: androidx.compose.ui.graphics.vector.ImageVector, act: () -> Unit) =
                DropdownMenuItem(text = { Text(label) }, onClick = { open = false; act() }, leadingIcon = { Icon(lead, contentDescription = null) })
            val bigScreen = inRoom && t.code != null && t.screen && t.role == "screen"
            val pad = inRoom && t.code != null && t.screen && t.role == "pad"
            if (bigScreen) {
                // (the code to join, large, in the menu itself, as the web's panel shows it)
                Column(
                    Modifier.padding(horizontal = 16.dp, vertical = 8.dp).widthIn(max = 280.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    t.join?.let { QrCode(it.qr, 240.dp) }
                    Text(t.code ?: "", color = Gold, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.SemiBold, letterSpacing = 0.3.em)
                    Text(screenSays(t), style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center)
                    t.join?.let { Text(it.url.removePrefix("https://"), style = MaterialTheme.typography.bodySmall, textAlign = TextAlign.Center) }
                }
                t.join?.let { j -> item("Send the link", Icons.Filled.Share) { share(context, j.url) } }
                HorizontalDivider()
                item("Leave", Icons.Filled.Close) { view.tell(Say.LEAVE) }
            } else if (pad) {
                val says = if (t.state == "open") "This phone plays the big screen's game. Keep your eyes on the screen." else "Finding the room…"
                DropdownMenuItem(text = { Text("Code ${t.code}. $says") }, onClick = {}, enabled = false)
                HorizontalDivider()
                item("Leave", Icons.Filled.Close) { view.tell(Say.LEAVE) }
            } else if (inRoom && t.code != null) {
                val says = when {
                    t.state != "open" -> "Finding the room…"
                    friends == 0 -> "Waiting for a friend"
                    friends == 1 -> "Playing with a friend"
                    else -> "Playing with $friends friends"
                }
                DropdownMenuItem(text = { Text("Code ${t.code}. $says.") }, onClick = {}, enabled = false)
                item("Send the link", Icons.Filled.Share) { share(context, "$WEB_LINK#${t.game}/${t.code}") }
                item("Copy the code", Icons.Filled.Edit) {
                    (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("code", t.code))
                }
                HorizontalDivider()
                item("Leave", Icons.Filled.Close) { view.tell(Say.LEAVE) }
            } else {
                val title = when {
                    t.state == "full" -> "That game is full, or its code is wrong."
                    t.screen -> "Put this on a TV or a tablet. Everyone plays from their own phone."
                    else -> "Play with friends, each on their own phone."
                }
                DropdownMenuItem(text = { Text(title) }, onClick = {}, enabled = false)
                if (t.screen) item("Show it on this screen", Icons.Filled.PlayArrow) { view.tell(Say.START) }
                else item("Start a game", Icons.Filled.Add) { view.tell(Say.START) }
                item("Join with a code", Icons.Filled.Edit) { asking = true }
            }
        }
    }
    if (asking) {
        var code by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { asking = false },
            title = { Text("Join a game") },
            text = {
                OutlinedTextField(
                    code,
                    { code = it.take(4).uppercase() },
                    label = { Text("Your friend's code") },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters, autoCorrectEnabled = false),
                )
            },
            confirmButton = { TextButton(onClick = { asking = false; if (code.isNotBlank()) view.tell(Say.join(code)) }) { Text("Join") } },
            dismissButton = { TextButton(onClick = { asking = false }) { Text("Cancel") } },
        )
    }
}

/** The system's share sheet with the game's link: a friend opens it in a browser, or types its code. */
private fun share(context: Context, url: String) {
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, url)
    context.startActivity(Intent.createChooser(send, null))
}

private val Gold = Color(0xFFCEA458)
private const val QR_LIGHT = 0xFFF4EFE4.toInt()
private const val QR_DARK = 0xFF16120C.toInt()

/** What the big screen says of its room: who has joined, or how to. */
private fun screenSays(t: Chrome.Together): String {
    val phones = maxOf(0, t.here - 1)
    return when {
        t.state != "open" -> "Finding the room…"
        phones == 0 -> "Point a phone's camera at the code to join. Nothing to install."
        phones == 1 -> "1 phone has joined. Up to ${t.most - 1} can."
        else -> "$phones phones have joined. Up to ${t.most - 1} can."
    }
}

/** A QR code's modules (rows of '1' and '0') a pixel each with four light modules all round, drawn unfiltered at a
 *  whole number of device pixels a module, about `size` wide: crisp at any size. */
@Composable
fun QrCode(qr: List<String>, size: Dp) {
    val side = qr.size + 8
    val bitmap = remember(qr) {
        val b = Bitmap.createBitmap(side, side, Bitmap.Config.ARGB_8888)
        b.eraseColor(QR_LIGHT)
        for ((y, row) in qr.withIndex()) for ((x, m) in row.withIndex()) if (m == '1') b.setPixel(x + 4, y + 4, QR_DARK)
        b.asImageBitmap()
    }
    val d = LocalDensity.current
    val px = maxOf(1, (with(d) { size.toPx() } / side).toInt())
    Image(
        bitmap,
        contentDescription = null,
        Modifier.size(with(d) { (px * side).toDp() }).clip(RoundedCornerShape(8.dp)),
        filterQuality = FilterQuality.None,
    )
}

/** While this is the big screen, its code to join stays in the bottom-left corner, so whoever walks in can join
 *  mid-game. It takes no touches (no Surface, nothing clickable), and TalkBack hears the code from the button. */
@Composable
fun JoinCorner(join: Chrome.Join, modifier: Modifier) {
    val conf = LocalConfiguration.current
    val side = (minOf(conf.screenWidthDp, conf.screenHeightDp) * 0.14f).coerceIn(96f, 180f).dp
    Column(
        modifier
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceContainerHigh.copy(alpha = 0.82f))
            .padding(10.dp)
            .clearAndSetSemantics {},
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        QrCode(join.qr, side)
        Text(join.code, color = Gold, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, letterSpacing = 0.3.em)
        Text("Point a phone here", color = Color.White.copy(alpha = 0.75f), style = MaterialTheme.typography.labelMedium)
    }
}
