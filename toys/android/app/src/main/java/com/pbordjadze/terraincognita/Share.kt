// The toy as it looks now, drawn again offscreen by the kit (TerraNative.snapshot: the sheet over it is not in the
// picture), handed to Android's share sheet with its name and place in words.
package com.pbordjadze.terraincognita

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import androidx.core.content.FileProvider
import java.io.File
import java.nio.ByteBuffer

object Share {
    fun share(context: Context, view: TerraView, about: Chrome.About?) {
        val size = IntArray(2)
        val pixels = if (view.handle != 0L) TerraNative.snapshot(view.handle, size) else null
        val words = about?.let { if (it.place.isEmpty()) it.name else "${it.name}, ${it.place}" }
        val send = Intent(Intent.ACTION_SEND)
        // (no picture, 0 x 0, when the device couldn't read it back: then only the words, if any)
        val picture = pixels != null && size[0] > 0 && size[1] > 0
        if (picture) {
            val bitmap = Bitmap.createBitmap(size[0], size[1], Bitmap.Config.ARGB_8888)
            bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(pixels))
            val dir = File(context.cacheDir, "share").apply { mkdirs() }
            val file = File(dir, "terra.png")
            file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
            val uri = FileProvider.getUriForFile(context, "${context.packageName}.share", file)
            send.type = "image/png"
            send.putExtra(Intent.EXTRA_STREAM, uri)
            send.clipData = ClipData.newRawUri(words ?: "", uri)
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } else {
            send.type = "text/plain"
        }
        words?.let { send.putExtra(Intent.EXTRA_TEXT, it) }
        if (!picture && words == null) return
        context.startActivity(Intent.createChooser(send, null))
    }
}
