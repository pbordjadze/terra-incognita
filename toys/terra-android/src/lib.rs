//! Terra on Android: the iPhone's library (`toys/terra`) on the one frame core (toy-kit's frame.rs), behind JNI
//! calls for the Kotlin frame (`toys/android`, `TerraNative.kt`), as `ios_shell!` is behind the iPhone's C ABI.
//! The surface is an Android `Surface` (Vulkan, or OpenGL ES where a phone's Vulkan refuses); the sound an
//! AAudio stream whose callback asks the library for samples; the senses and the chrome come and go through the
//! same calls as on every platform. Each call takes the handle `start` gave (a pointer, as a Java long).
#![cfg(target_os = "android")]

use jni::objects::{JClass, JIntArray, JObject, JString};
use jni::sys::{jboolean, jbyteArray, jdouble, jint, jlong, jstring};
use jni::JNIEnv;
use ndk::audio::{
    AudioCallbackResult, AudioDirection, AudioFormat, AudioPerformanceMode, AudioStream,
    AudioStreamBuilder,
};
use ndk::native_window::NativeWindow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use terra::Terra;
use toy_kit::{DirAssets, Frame, Host};
use wgpu::rwh;

/// Terra, its window (kept alive while the surface made from it lives), its sound and where its state is kept.
pub struct Android {
    frame: Frame<Terra>,
    window: NativeWindow,
    audio: Option<AudioStream>,
    /// Set by the stream's error callback (headphones unplugged, a Bluetooth device gone, a USB device: the
    /// stream is dead); the next frame, off the audio thread as AAudio asks, opens a new one.
    lost: Arc<AtomicBool>,
    /// The app is away (`away`): no stream is opened until it comes back.
    away: bool,
    store: std::path::PathBuf,
}

impl Android {
    /// A new stream in place of the dead one (dropping the old one closes it), or of none: `why` the log's.
    fn reopen_sound(&mut self, why: &str) {
        self.audio = None;
        self.lost.store(false, Ordering::Relaxed);
        self.audio = sound(&self.frame, &self.lost);
        toy_kit::log(&if self.audio.is_some() {
            format!("sound: {why}, started again")
        } else {
            format!("sound: {why}, and no new stream opened")
        });
    }
}

extern "C" {
    fn __android_log_write(
        prio: i32,
        tag: *const std::ffi::c_char,
        text: *const std::ffi::c_char,
    ) -> i32;
}

/// The log's lines in logcat too (tag "terra"), where `adb logcat` and Android Studio show them.
fn logcat(line: &str) {
    if let Ok(t) = std::ffi::CString::new(line.replace('\0', " ")) {
        // (4: ANDROID_LOG_INFO)
        unsafe { __android_log_write(4, c"terra".as_ptr(), t.as_ptr()) };
    }
}

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

fn jtext(env: &mut JNIEnv, s: Option<&str>) -> jstring {
    match s.and_then(|s| env.new_string(s).ok()) {
        Some(j) => j.into_raw(),
        None => std::ptr::null_mut(),
    }
}

/// A surface on `window` from `instance`.
fn surface(instance: &wgpu::Instance, window: &NativeWindow) -> Option<wgpu::Surface<'static>> {
    let handle = rwh::AndroidNdkWindowHandle::new(window.ptr().cast());
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(rwh::RawDisplayHandle::Android(
            rwh::AndroidDisplayHandle::new(),
        )),
        raw_window_handle: rwh::RawWindowHandle::AndroidNdk(handle),
    };
    match unsafe { instance.create_surface_unsafe(target) } {
        Ok(s) => Some(s),
        Err(e) => {
            toy_kit::log(&format!("no surface: {e}"));
            None
        }
    }
}

/// The sound: an AAudio stream, stereo floats at the device's rate, its callback asking the library (silence
/// for a silent toy). None where the device gives no stream. A dead stream raises `lost`.
fn sound(frame: &Frame<Terra>, lost: &Arc<AtomicBool>) -> Option<AudioStream> {
    let lost = lost.clone();
    let synth = frame.synth();
    let stream = AudioStreamBuilder::new()
        .ok()?
        .direction(AudioDirection::Output)
        .format(AudioFormat::PCM_Float)
        .channel_count(2)
        .performance_mode(AudioPerformanceMode::LowLatency)
        .data_callback(Box::new(move |s: &AudioStream, data, frames| {
            let rate = s.sample_rate() as f64;
            let out =
                unsafe { std::slice::from_raw_parts_mut(data as *mut f32, frames as usize * 2) };
            Host::<Terra>::audio(synth.as_ref(), out, 2, rate);
            AudioCallbackResult::Continue
        }))
        .error_callback(Box::new(move |_: &AudioStream, e| {
            // (never closed or reopened here: AAudio asks for another thread)
            if e == ndk::audio::AudioError::Disconnected || e == ndk::audio::AudioError::Timeout {
                lost.store(true, Ordering::Relaxed);
            }
        }))
        .open_stream()
        .map_err(|e| toy_kit::log(&format!("no sound: {e}")))
        .ok()?;
    stream.request_start().ok()?;
    Some(stream)
}

/// Starts Terra on `surface` (`width` x `height` pixels at `scale` pixels a point), its data in the
/// directory `assets`, its state kept at `store`, its log at `log`. 0 if it could not start (the log says why).
#[no_mangle]
#[allow(clippy::too_many_arguments)] // (each is one of the iPhone's toy_new's, plus where things are kept)
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_start<'a>(
    mut env: JNIEnv<'a>,
    _: JClass<'a>,
    surface_obj: JObject<'a>,
    width: jint,
    height: jint,
    scale: jdouble,
    assets: JString<'a>,
    store: JString<'a>,
    log: JString<'a>,
) -> jlong {
    let (assets, store, log) = (
        text(&mut env, &assets),
        text(&mut env, &store),
        text(&mut env, &log),
    );
    toy_kit::set_log(log.into());
    toy_kit::set_log_sink(logcat);
    let (w, h) = (width.max(1) as u32, height.max(1) as u32);
    toy_kit::log(&format!(
        "launch: {} {w}x{h} px at {scale}x",
        env!("CARGO_PKG_VERSION")
    ));
    let Some(window) = (unsafe { NativeWindow::from_surface(env.get_raw(), surface_obj.as_raw()) })
    else {
        toy_kit::log("no window from the surface");
        return 0;
    };
    // Vulkan first; where this phone's Vulkan has no device for Terra (an old or broken driver), OpenGL ES
    // on a new instance and surface: a toy that needs more than GL gives is refused when it opens, out loud
    let mut frame = None;
    for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let Some(s) = surface(&instance, &window) else {
            continue;
        };
        let started = toy_kit::block_on(Frame::<Terra>::start(
            instance,
            s,
            w,
            h,
            scale,
            Box::new(DirAssets(assets.clone().into())),
        ));
        match started {
            Ok(f) => {
                frame = Some(f);
                break;
            }
            Err(e) => toy_kit::log(&format!("the toy did not start on {backends:?}: {e:#}")),
        }
    }
    let Some(mut frame) = frame else {
        return 0;
    };
    let store = std::path::PathBuf::from(store);
    if let Ok(s) = std::fs::read_to_string(&store) {
        frame.restore(&s);
    }
    let a = frame.host.ctx.gpu.adapter_info.clone();
    toy_kit::log(&format!(
        "launch: the toy started on {} ({:?})",
        a.name, a.backend
    ));
    let lost = Arc::new(AtomicBool::new(false));
    let audio = sound(&frame, &lost);
    Box::into_raw(Box::new(Android {
        frame,
        window,
        audio,
        lost,
        away: false,
        store,
    })) as jlong
}

/// The handle as Terra, if it is one.
fn the<'a>(h: jlong) -> Option<&'a mut Android> {
    unsafe { (h as *mut Android).as_mut() }
}

/// The app's window was remade (it went away and came back): Terra draws on the new one.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_surface<'a>(
    env: JNIEnv<'a>,
    _: JClass<'a>,
    h: jlong,
    surface_obj: JObject<'a>,
    width: jint,
    height: jint,
    scale: jdouble,
) {
    let Some(a) = the(h) else { return };
    let Some(window) = (unsafe { NativeWindow::from_surface(env.get_raw(), surface_obj.as_raw()) })
    else {
        return;
    };
    if let Some(s) = surface(a.frame.instance(), &window) {
        a.frame
            .set_surface(s, width.max(1) as u32, height.max(1) as u32, scale);
        a.window = window;
    }
}

#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_resize(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    width: jint,
    height: jint,
    scale: jdouble,
) {
    if let Some(a) = the(h) {
        a.frame
            .resize(width.max(1) as u32, height.max(1) as u32, scale);
    }
}

/// A frame at `t` (the frame's seconds: Choreographer's vsync time).
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_frame(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    t: jdouble,
) {
    if let Some(a) = the(h) {
        a.frame.frame(t);
        if !a.away && a.lost.load(Ordering::Relaxed) {
            a.reopen_sound("the output changed");
        }
    }
}

/// A finger: `phase` 0 down, 1 moved, 2 up, 3 cancelled; points (dp) from the top left.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_pointer(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    id: jlong,
    phase: jint,
    x: jdouble,
    y: jdouble,
    t: jdouble,
) {
    if let Some(a) = the(h) {
        a.frame.pointer(id as u64, phase as u32, x, y, t);
    }
}

/// The device's own acceleration (g, gravity out: Android's linear acceleration over 9.81) at `t`.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_motion(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    x: jdouble,
    y: jdouble,
    z: jdouble,
    t: jdouble,
) {
    if let Some(a) = the(h) {
        a.frame.motion([x, y, z], t);
    }
}

/// What the phone feels, in the device's frame held upright (toy-kit's `Sensors`; Android's sensor axes are
/// the same as Core Motion's): gravity in g, the calibrated field in µT, the heading in degrees; NaN for none.
#[no_mangle]
#[allow(clippy::too_many_arguments)] // (the iPhone's toy_sense, one for one)
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_sense(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    gx: jdouble,
    gy: jdouble,
    gz: jdouble,
    bx: jdouble,
    by: jdouble,
    bz: jdouble,
    heading: jdouble,
) {
    if let Some(a) = the(h) {
        a.frame.sense([gx, gy, gz], [bx, by, bz], heading);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_settings(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    night: jboolean,
    reduce_motion: jboolean,
) {
    if let Some(a) = the(h) {
        a.frame.host.set_night(night != 0);
        a.frame.host.set_reduce_motion(reduce_motion != 0);
    }
}

/// The app went away (`away`: its state kept, the sound paused) or came back.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_away(
    _: JNIEnv,
    _: JClass,
    h: jlong,
    away: jboolean,
) {
    let Some(a) = the(h) else { return };
    a.away = away != 0;
    if away != 0 {
        a.frame.pause();
        if let Some(s) = a.frame.save() {
            if let Err(e) = toy_kit::frame::write_whole(&a.store, &s) {
                toy_kit::log(&format!("save: {e}"));
            }
        }
        if let Some(s) = &a.audio {
            let _ = s.request_pause();
        }
    } else if a.lost.load(Ordering::Relaxed) {
        a.reopen_sound("the output changed");
    } else if a.audio.is_none() {
        // (no stream opened at launch, or the last try failed: another try each time the app comes back,
        // as after a disconnect, or Terra stayed silent until it was killed)
        a.reopen_sound("no sound before");
    } else if let Some(s) = &a.audio {
        let _ = s.request_start();
    }
}

/// The chrome as JSON (toy-kit's chrome.rs) when it changed since the last call; null while the same.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_chrome(
    mut env: JNIEnv,
    _: JClass,
    h: jlong,
) -> jstring {
    let Some(a) = the(h) else {
        return std::ptr::null_mut();
    };
    let j = a.frame.chrome_json().map(str::to_string);
    jtext(&mut env, j.as_deref())
}

/// What Terra asks of the frame (a JSON list of chrome.rs's `Out`), null when nothing.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_events(
    mut env: JNIEnv,
    _: JClass,
    h: jlong,
) -> jstring {
    let Some(a) = the(h) else {
        return std::ptr::null_mut();
    };
    let j = a.frame.events_json();
    jtext(&mut env, j.as_deref())
}

/// What the reader did in the frame's controls (JSON: chrome.rs's `In`).
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_send<'a>(
    mut env: JNIEnv<'a>,
    _: JClass<'a>,
    h: jlong,
    json: JString<'a>,
) {
    let json = text(&mut env, &json);
    if let Some(a) = the(h) {
        a.frame.send_json(&json);
    }
}

/// Opens the toy `id` a second in (an intent's or a link's), as a touch on its light would.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_openToy<'a>(
    mut env: JNIEnv<'a>,
    _: JClass<'a>,
    h: jlong,
    id: JString<'a>,
) -> jboolean {
    let id = text(&mut env, &id);
    the(h).is_some_and(|a| a.frame.host.toy.open_toy(&id)) as jboolean
}

/// The toy as it looks now, drawn again offscreen (for a share): RGBA8 rows top down, its width and height in
/// `size`; null with no handle.
#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_snapshot<'a>(
    env: JNIEnv<'a>,
    _: JClass<'a>,
    h: jlong,
    size: JIntArray<'a>,
) -> jbyteArray {
    let Some(a) = the(h) else {
        return std::ptr::null_mut();
    };
    let (w, ht, px) = a.frame.snapshot();
    if env
        .set_int_array_region(&size, 0, &[w as i32, ht as i32])
        .is_err()
    {
        return std::ptr::null_mut();
    }
    env.byte_array_from_slice(&px)
        .map_or(std::ptr::null_mut(), |a| a.into_raw())
}

#[no_mangle]
pub extern "system" fn Java_com_pbordjadze_terraincognita_TerraNative_free(
    _: JNIEnv,
    _: JClass,
    h: jlong,
) {
    if h != 0 {
        drop(unsafe { Box::from_raw(h as *mut Android) });
    }
}
