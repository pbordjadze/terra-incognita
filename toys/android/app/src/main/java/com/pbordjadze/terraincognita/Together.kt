// Playing together (toy-kit's together.rs; Dec 28 2026): a toy friends can play at once, each on their own phone or in
// a browser. A tonal icon button beside the reaction opens a Material 3 menu: "Start a game" (a new room, its code
// made by the kit) or "Join with a code" (a dialog with a field); in a room, its code, "Send the link" (the web's
// address with the code, which a friend without the app opens in a browser), "Copy the code" and "Leave". The one
// socket to the relay (tools/together/) is `Socket`'s: it passes what it hears to the kit as it is, on the main
// thread. The relay keeps nothing and nothing names anyone.
//
// A world toy (toy-kit's world mode) has no menu: the kit opens and closes the same socket by itself, and the frame
// shows only its quiet count of the others there (`WorldCount`, "3 others here"), nothing while no one is.
package com.pbordjadze.terraincognita

import android.content.ClipData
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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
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
            modifier = Modifier.semantics { if (inRoom) stateDescription = "Code ${t.code ?: ""}, ${t.here} here" },
        ) {
            Icon(if (inRoom) Icons.Filled.Person else Icons.Outlined.Person, contentDescription = "Play together")
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            @Composable
            fun item(label: String, lead: androidx.compose.ui.graphics.vector.ImageVector, act: () -> Unit) =
                DropdownMenuItem(text = { Text(label) }, onClick = { open = false; act() }, leadingIcon = { Icon(lead, contentDescription = null) })
            if (inRoom && t.code != null) {
                val says = when {
                    t.state != "open" -> "Finding the room…"
                    friends == 0 -> "Waiting for a friend"
                    friends == 1 -> "Playing with a friend"
                    else -> "Playing with $friends friends"
                }
                DropdownMenuItem(text = { Text("Code ${t.code}. $says.") }, onClick = {}, enabled = false)
                item("Send the link", Icons.Filled.Share) { sendLink(context, t.game, t.code) }
                item("Copy the code", Icons.Filled.Edit) {
                    (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("code", t.code))
                }
                HorizontalDivider()
                item("Leave", Icons.Filled.Close) { view.tell(Say.LEAVE) }
            } else {
                val title = if (t.state == "full") "That game is full, or its code is wrong." else "Play with friends, each on their own phone."
                DropdownMenuItem(text = { Text(title) }, onClick = {}, enabled = false)
                item("Start a game", Icons.Filled.Add) { view.tell(Say.START) }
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
private fun sendLink(context: Context, game: String, code: String) {
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, "$WEB_LINK#$game/$code")
    context.startActivity(Intent.createChooser(send, null))
}

/** A world's quiet count of the others there, where the together button would be: plain text, no control. */
@Composable
fun WorldCount(words: String) {
    Text(
        words,
        Modifier.padding(horizontal = 8.dp, vertical = 12.dp),
        color = Color.White.copy(alpha = 0.62f),
        style = MaterialTheme.typography.labelMedium,
        maxLines = 1,
    )
}
