// The Rust library's JNI calls (toys/terra-android/src/lib.rs), one for one: the same frame core the iPhone's C ABI
// stands on (toy-kit's frame.rs). Each takes the handle `start` gave; 0 is "not started".
package com.pbordjadze.terraincognita

import android.view.Surface

object TerraNative {
    init {
        System.loadLibrary("terra_android")
    }

    external fun start(surface: Surface, width: Int, height: Int, scale: Double, assets: String, store: String, log: String): Long
    external fun surface(h: Long, surface: Surface, width: Int, height: Int, scale: Double)
    external fun resize(h: Long, width: Int, height: Int, scale: Double)
    external fun frame(h: Long, t: Double)
    external fun pointer(h: Long, id: Long, phase: Int, x: Double, y: Double, t: Double)
    external fun motion(h: Long, x: Double, y: Double, z: Double, t: Double)
    external fun sense(h: Long, gx: Double, gy: Double, gz: Double, bx: Double, by: Double, bz: Double, heading: Double)
    external fun settings(h: Long, night: Boolean, reduceMotion: Boolean)
    external fun away(h: Long, away: Boolean)
    external fun chrome(h: Long): String?
    external fun events(h: Long): String?
    external fun send(h: Long, json: String)
    external fun openToy(h: Long, id: String): Boolean
    external fun snapshot(h: Long, size: IntArray): ByteArray?
    external fun free(h: Long)
}
