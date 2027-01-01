//! How near the Earth opens, for the screen it opens on.

/// The opening's zoom: on a tall phone the Earth a little wider than the screen, so its lights are large
/// (1.4, its height well inside); on a squarer screen (the iPad) the Earth just the screen's width, so no
/// light opens cut by the frame or hidden past it (painting-company row 246: at 1.4 the 13-inch iPad's
/// Earth ran off all four sides). The kit's disc radius is (short side / 2 - 14) x zoom.
pub fn opening_zoom(points: [f64; 2]) -> f64 {
    let (w, h) = (points[0].min(points[1]), points[0].max(points[1]));
    if points[0] > points[1] && w > 600.0 {
        // on its side (a laptop's browser, however wide; a landscape iPad): the whole Earth inside the
        // height, lights and all (a phone on its side keeps the phone's)
        return (w * 0.45) / (w / 2.0 - 14.0);
    }
    if h / w > 1.8 {
        return 1.4;
    }
    // (never under 1: a frame's first layout can be 0 by 0, and a zoom of 0 became the Earth's home)
    ((w * 0.53) / (w / 2.0 - 14.0).max(40.0)).clamp(1.0, 1.4)
}
