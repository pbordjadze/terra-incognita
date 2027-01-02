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
    /** Whether the way back is a button too (else the system's back gesture alone). */
    val backShown: Boolean,
    val music: Boolean,
    val senses: Senses,
    /** Nothing on screen moves fast (the bare Earth left alone): at most 60 frames a second, for the battery. */
    val calm: Boolean,
    /** The reader's reaction to the open toy, while it takes one. */
    val reaction: Reaction?,
    /** Friends can play the open toy together, each on their own phone (Together.kt). */
    val together: Together?,
    /** The museum's wings as Earths of their own (Halls.kt), while the switch between them shows. */
    val halls: Halls?,
) {
    /** `state`: "alone", "opening", "open", "lost" or "full"; `here`: how many are in the room, you too. Played round
     *  one big screen (`screen`; together_screen.rs): `role` "alone", "screen" or "pad", and while this is the
     *  screen, `join`: what it shows so a phone can join. */
    data class Together(
        val game: String,
        val most: Int,
        val state: String,
        val code: String?,
        val here: Int,
        val screen: Boolean,
        val role: String,
        val join: Join?,
    )

    /** The link a phone opens, its code, and the link as a QR code: a row a string, `1` dark, without its quiet zone. */
    data class Join(val url: String, val code: String, val qr: List<String>)

    /** `shown`: the wing whose Earth shows ("look", "sound", "real" or "place"); `wings`: every one, in order. */
    data class Halls(val shown: String, val wings: List<Wing>)

    /** `feel`: "love", "meh" or null; `laggy` apart from it. */
    data class Reaction(val feel: String?, val laggy: Boolean)

    data class About(val name: String, val place: String, val line: String)

    /** `what`: "none", "demo" or "sheet"; `off`: a rule is switched off (the amber dot); `glint`: a ring breathes
     *  out of the button, once, as a toy's first demo ends. */
    data class Mark(val what: String, val off: Boolean, val glint: Boolean)

    /** A museum label (toy-kit info.rs `Exhibit`): `kind` "look", "sound" or "real"; the work, who/where/when,
     *  how it was made, and where to see the original (the browser, outside the app). */
    data class Exhibit(val kind: String, val title: String, val by: String, val how: String, val see: Link?)

    data class Link(val label: String, val url: String)

    data class Wing(val kind: String, val name: String)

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
        /** The museum's wings this toy has labels in: the rules page's doors, the origins page's tabs. */
        val wings: List<Wing>,
        /** The wing the origins page shows; its labels are `exhibits`. */
        val wing: String?,
        val exhibits: List<Exhibit>,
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
                mark = Mark(m.getString("what"), m.getBoolean("off"), m.getBoolean("glint")),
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
                backShown = o.getBoolean("back_shown"),
                music = o.getBoolean("music"),
                senses = Senses(s.getBoolean("shake"), s.getBoolean("gravity"), s.getBoolean("field"), s.getBoolean("heading")),
                calm = o.getBoolean("calm"),
                reaction = o.obj("reaction")?.let { Reaction(it.text("feel"), it.getBoolean("laggy")) },
                together = o.obj("together")?.let {
                    Together(
                        it.getString("game"), it.getInt("most"), it.getString("state"), it.text("code"), it.getInt("here"),
                        it.getBoolean("screen"), it.getString("role"),
                        it.obj("join")?.let { j -> Join(j.getString("url"), j.getString("code"), j.getJSONArray("qr").strings()) },
                    )
                },
                halls = if (!o.has("halls")) null else o.obj("halls")?.let {
                    Halls(it.getString("shown"), it.getJSONArray("wings").objects().map { w -> Wing(w.getString("kind"), w.getString("name")) })
                },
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
            wings = o.getJSONArray("wings").objects().map { Wing(it.getString("kind"), it.getString("name")) },
            wing = o.text("wing"),
            exhibits = o.getJSONArray("exhibits").objects().map {
                Exhibit(
                    it.getString("kind"), it.getString("title"), it.getString("by"), it.getString("how"),
                    it.obj("see")?.let { l -> Link(l.getString("label"), l.getString("url")) },
                )
            },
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
    fun wing(kind: String) = """{"wing":{"kind":"$kind"}}"""
    fun hall(kind: String) = """{"hall":{"kind":"$kind"}}"""
    fun reader(on: Boolean) = """{"reader":{"on":$on}}"""
    fun react(feel: String?, laggy: Boolean) = """{"react":{"feel":${feel?.let { "\"$it\"" } ?: "null"},"laggy":$laggy}}"""
    fun heat(level: Int) = """{"heat":{"level":$level}}"""
    fun text(scale: Float) = """{"text":{"scale":$scale}}"""
    fun join(code: String) = """{"together":{"join":${JSONObject.quote(code)}}}"""
    fun got(text: String) = """{"together":{"got":${JSONObject.quote(text)}}}"""
    const val START = """{"together":"start"}"""
    const val LEAVE = """{"together":"leave"}"""
    const val OPENED = """{"together":"opened"}"""
    const val CLOSED = """{"together":"closed"}"""
    const val RULES = "\"rules\""
    const val ORIGINS = "\"origins\""
    const val CLOSE = "\"close\""
}
