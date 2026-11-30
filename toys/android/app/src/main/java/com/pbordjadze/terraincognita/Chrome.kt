// The chrome as data (toy-kit's chrome.rs): what surrounds the toy, read once a frame when it changed. The kit says
// what; Screen.kt and Sheet.kt decide how it looks on Android, in Material 3's own controls.
package com.pbordjadze.terraincognita

import org.json.JSONArray
import org.json.JSONObject

data class Chrome(
    val about: About?,
    val mark: Mark,
    val sheet: Sheet?,
    val caption: String?,
    val label: Label?,
    val title: String?,
    val buttons: List<Button>,
    val back: String?,
    val music: Boolean,
    val senses: Senses,
    /** The reader's reaction to the open toy, while it takes one. */
    val reaction: Reaction?,
) {
    /** `feel`: "love", "meh" or null; `laggy` apart from it. */
    data class Reaction(val feel: String?, val laggy: Boolean)

    data class About(val name: String, val place: String, val line: String)

    /** `what`: "none", "demo" or "sheet"; `off`: a rule is switched off (the amber dot). */
    data class Mark(val what: String, val off: Boolean)

    data class Switch(val label: String, val on: Boolean)

    data class Credit(val name: String, val maker: String, val place: String, val year: Int, val credit: String)

    /** `page`: "rules" or "origins". */
    data class Sheet(
        val page: String,
        val lines: List<String>,
        val note: String,
        val switches: List<Switch>,
        val style: Credit?,
        val demo: Boolean,
        val origins: Boolean,
        val top: Boolean,
    )

    /** The toy's own words in its box (points: left, top, width, height). */
    data class Label(val at: List<Double>, val alpha: Double, val dark: Boolean, val lines: List<String>)

    data class Button(val label: String, val x: Double, val y: Double)

    data class Senses(val shake: Boolean, val gravity: Boolean, val field: Boolean, val heading: Boolean) {
        val any get() = shake || gravity || field || heading
        val compass get() = field || heading
    }

    companion object {
        fun parse(json: String): Chrome {
            val o = JSONObject(json)
            val m = o.getJSONObject("mark")
            val s = o.getJSONObject("senses")
            return Chrome(
                about = o.obj("about")?.let { About(it.getString("name"), it.getString("place"), it.getString("line")) },
                mark = Mark(m.getString("what"), m.getBoolean("off")),
                sheet = o.obj("sheet")?.let(::sheet),
                caption = o.text("caption"),
                label = o.obj("label")?.let {
                    Label(it.getJSONArray("at").doubles(), it.getDouble("alpha"), it.getBoolean("dark"), it.getJSONArray("lines").strings())
                },
                title = o.text("title"),
                buttons = o.getJSONArray("buttons").objects().map {
                    val at = it.getJSONArray("at")
                    Button(it.getString("label"), at.getDouble(0), at.getDouble(1))
                },
                back = o.text("back"),
                music = o.getBoolean("music"),
                senses = Senses(s.getBoolean("shake"), s.getBoolean("gravity"), s.getBoolean("field"), s.getBoolean("heading")),
                reaction = o.obj("reaction")?.let { Reaction(it.text("feel"), it.getBoolean("laggy")) },
            )
        }

        private fun sheet(o: JSONObject) = Sheet(
            page = o.getString("page"),
            lines = o.getJSONArray("lines").strings(),
            note = o.getString("note"),
            switches = o.getJSONArray("switches").objects().map { Switch(it.getString("label"), it.getBoolean("on")) },
            style = o.obj("style")?.let {
                Credit(it.getString("name"), it.getString("maker"), it.getString("place"), it.getInt("year"), it.getString("credit"))
            },
            demo = o.getBoolean("demo"),
            origins = o.getBoolean("origins"),
            top = o.getBoolean("top"),
        )

        private fun JSONObject.obj(k: String) = if (isNull(k)) null else getJSONObject(k)
        private fun JSONObject.text(k: String) = if (isNull(k)) null else getString(k)
        private fun JSONArray.strings() = List(length()) { getString(it) }
        private fun JSONArray.doubles() = List(length()) { getDouble(it) }
        private fun JSONArray.objects() = List(length()) { getJSONObject(it) }
    }
}

/** What the reader did in the frame's own controls (toy-kit's `chrome::In`), as the JSON the kit reads. */
object Say {
    private fun now() = System.nanoTime() / 1e9
    fun frame() = """{"frame":{"native_chrome":true}}"""
    fun mark() = """{"mark":{"t":${now()}}}"""
    fun demo() = """{"demo":{"t":${now()}}}"""
    fun back() = """{"back":{"t":${now()}}}"""
    fun press(i: Int) = """{"press":{"i":$i,"t":${now()}}}"""
    fun switch(i: Int, on: Boolean) = """{"switch":{"i":$i,"on":$on}}"""
    fun reader(on: Boolean) = """{"reader":{"on":$on}}"""
    fun react(feel: String?, laggy: Boolean) = """{"react":{"feel":${feel?.let { "\"$it\"" } ?: "null"},"laggy":$laggy}}"""
    const val RULES = "\"rules\""
    const val ORIGINS = "\"origins\""
    const val CLOSE = "\"close\""
}
