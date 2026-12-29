// Each time in a toy that ends (toy-kit's chrome.rs `Visit`; painting-company, Nov 30 2026: the signal for deciding
// which toys stay), and what Terra notes besides (a card raised, a time in front, a toy that couldn't open:
// toy-kit's play.rs), sent to Terra's visits endpoint (tools/visits/worker.js) as the kit wrote it, with the
// platform, the build, the system's API level and the memory's group (`tier`). No id of anyone or of the device.
package com.pbordjadze.terraincognita

import android.app.ActivityManager
import android.content.Context
import android.os.Build
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

object Visits {
    private const val ENDPOINT = "https://terra-visits.paul-bordjadze.workers.dev/v1/visit"
    private val one = Executors.newSingleThreadExecutor()
    /** Sends that failed, kept (in memory, at most 16) and tried with the next; touched only on [one]. */
    private val waiting = ArrayList<JSONObject>()

    /** The phone's memory in three groups (under 4 GB, 4 to 8, 8 and more), or "low" where the system calls it a
     * low-memory phone: what sorts Android's phones by speed without the model (Dec 29 2026). The web's Chrome
     * reports the same groups (toys/terra-web/index.html). */
    private var tierNow: String? = null
    private fun tier(context: Context): String = tierNow ?: run {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val gb = ActivityManager.MemoryInfo().also { am.getMemoryInfo(it) }.totalMem / 1e9
        // (what a phone reports is its memory less the system's share: an 8 GB phone says about 7.5)
        val t = if (am.isLowRamDevice) "low" else if (gb < 3.5) "mem-lt4" else if (gb < 7.0) "mem-4-8" else "mem-8+"
        t.also { tierNow = it }
    }

    /** One frame's visits and notes, as the kit wrote them, in one send. */
    fun send(context: Context, rows: List<JSONObject>) {
        val build = runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrNull() ?: ""
        val vs = rows.map {
            JSONObject(it.toString())
                .put("platform", "android")
                .put("build", build)
                .put("os", Build.VERSION.SDK_INT.toString())
                .put("tier", tier(context))
        }
        one.execute {
            waiting.addAll(vs)
            while (waiting.size > 16) waiting.removeAt(0)
            val batch = waiting.toList()
            val code = runCatching {
                val c = URL(ENDPOINT).openConnection() as HttpURLConnection
                c.requestMethod = "POST"
                c.connectTimeout = 15_000
                c.readTimeout = 15_000
                c.doOutput = true
                c.useCaches = false
                c.setRequestProperty("Content-Type", "application/json")
                // (not the default, which names the phone's model)
                c.setRequestProperty("User-Agent", "Terra")
                c.outputStream.use { it.write(JSONArray(batch).toString().toByteArray()) }
                c.responseCode.also { c.disconnect() }
            }.getOrDefault(0)
            // sent, or refused as it is (a 4xx: sending it again won't help)
            if (code in 200..499 && code != 429) waiting.removeAll(batch.toSet())
        }
    }
}
