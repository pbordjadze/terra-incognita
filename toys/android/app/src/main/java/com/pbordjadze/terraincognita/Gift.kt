// A gift the toy made for a friend (toy-kit's gift.rs): the whole gift rides in a link to Terra on the web, which
// every phone and computer can open, handed to the system's share sheet. Nothing is sent anywhere by the app.
package com.pbordjadze.terraincognita

import android.content.Context
import android.content.Intent

object Gift {
    /** The share sheet with the gift's link after the toy's few words. */
    fun share(context: Context, url: String, words: String) {
        if (!url.startsWith("https://")) return
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, if (words.isEmpty()) url else "$words $url")
        }
        context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }
}
