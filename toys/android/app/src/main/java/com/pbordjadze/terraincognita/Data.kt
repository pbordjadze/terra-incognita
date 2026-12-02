// Terra's data (toys/terra/manifest.json, assembled by tools/toys/assets.py into the APK's assets/data): copied out
// to the app's own files once a version, where the library reads it as a directory, as on the iPhone.
package com.pbordjadze.terraincognita

import android.content.Context
import java.io.File

object Data {
    private fun dir(context: Context): File {
        val version = context.packageManager.getPackageInfo(context.packageName, 0).let {
            if (android.os.Build.VERSION.SDK_INT >= 28) it.longVersionCode else @Suppress("DEPRECATION") it.versionCode.toLong()
        }
        return File(context.filesDir, "data-$version")
    }

    /** The data's directory if this version's is already unpacked. */
    fun ready(context: Context): File? = dir(context).takeIf { File(it, ".done").exists() }

    /** Unpacks this version's data (slow the first time: off the main thread); one at a time, since a second
     * view unpacking at once would delete the first's half-copied directory. */
    @Synchronized
    fun unpack(context: Context): File {
        val dir = dir(context)
        if (File(dir, ".done").exists()) return dir
        context.filesDir.listFiles { f -> f.name.startsWith("data-") }?.forEach { it.deleteRecursively() }
        copy(context, "data", dir)
        File(dir, ".done").writeText("")
        return dir
    }

    private fun copy(context: Context, path: String, to: File) {
        val names = context.assets.list(path).orEmpty()
        if (names.isEmpty()) {
            to.parentFile?.mkdirs()
            context.assets.open(path).use { input -> to.outputStream().use { input.copyTo(it) } }
            return
        }
        to.mkdirs()
        for (n in names) copy(context, "$path/$n", File(to, n))
    }
}
