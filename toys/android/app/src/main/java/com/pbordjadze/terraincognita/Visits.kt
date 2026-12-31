// Each time in a toy that ends (toy-kit's chrome.rs `Visit`; painting-company, Nov 30 2026: the signal for deciding
// which toys stay), and what Terra notes besides (a card raised, a time in front, a toy that couldn't open:
// toy-kit's play.rs), sent to Terra's visits endpoint (tools/visits/worker.js) as the kit wrote it, with the
// platform, the build and the system's API level. No id of anyone or of the device.
package com.pbordjadze.terraincognita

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

    /** One frame's visits and notes, as the kit wrote them, in one send. */
    fun send(context: Context, rows: List<JSONObject>) {
        val build = runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrNull() ?: ""
        val vs = rows.map {
            JSONObject(it.toString())
                .put("platform", "android")
                .put("build", build)
                .put("os", Build.VERSION.SDK_INT.toString())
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
