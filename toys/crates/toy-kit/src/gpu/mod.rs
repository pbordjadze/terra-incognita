//! The GPU (copied from adrift-core/src/gpu, Nov 2, 2026; the toys' own from here): the device, the `View` uniform every drawing shader takes first, textures from
//! the data, and an offscreen target for the checks. (Engineering.)

pub mod textures;
pub mod timer;
pub mod view;
pub(crate) mod watch;

use std::sync::Arc;

#[cfg(feature = "globe")]
pub use textures::Textures;
pub use textures::{Loading, Texture};
pub use view::{View, ViewUniform, VIEW_WGSL};
pub use watch::Late;

/// The device and its queue, shared by every pass.
#[derive(Clone)]
pub struct Gpu {
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    /// The colour format drawn to (the surface's, or the offscreen target's).
    pub format: wgpu::TextureFormat,
    /// How the surface's alpha composites: opaque where the surface offers it, else its first mode (an
    /// Android surface often offers only `Inherit`).
    pub alpha_mode: wgpu::CompositeAlphaMode,
    pub adapter_info: wgpu::AdapterInfo,
    /// Offscreen (the headless check): a validation error is fatal, even one [`Gpu::checked`] catches.
    pub strict: bool,
}

/// A toy's own word that this GPU can't make it (a limit it needs that the device lacks, found before the
/// work that would fail is left to a `Later`): Terra refuses the toy out loud for it, as for a validation
/// error raised while the toy is made (`Gpu::checked`), instead of opening it black.
#[derive(Debug)]
pub struct CantMake(pub String);

impl std::fmt::Display for CantMake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CantMake {}

impl Gpu {
    /// Ok if one uniform binding may hold `bytes` here; else a [`CantMake`] (WebGL2 and OpenGL ES allow
    /// 16 KB, where Metal, Vulkan and WebGPU allow 64).
    pub fn holds_uniform(&self, bytes: u64, what: &str) -> anyhow::Result<()> {
        let most = self.device.limits().max_uniform_buffer_binding_size;
        if bytes > most {
            return Err(CantMake(format!(
                "this GPU can't make it: {what} needs a {bytes}-byte uniform, and it binds {most}"
            ))
            .into());
        }
        Ok(())
    }

    /// A device for a surface (or none: offscreen). Prefers the platform's own backend.
    pub async fn new(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> anyhow::Result<Gpu> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| anyhow::anyhow!("no adapter: {e}"))?;
        let adapter_info = adapter.get_info();
        log::info!("adapter: {adapter_info:?}");
        let required_features = features(&adapter);
        let required_limits = required_limits(&adapter, &adapter_info, required_features)?;
        let (device, queue) = device(
            &adapter,
            required_limits,
            required_features,
            surface.is_some(),
        )
        .await?;
        if surface.is_some() {
            // the device: wgpu's default answer to an error it cannot return is a panic, which on the
            // phone is a crash; a toy is better drawn wrong than gone, so the error is logged instead
            // (the log says what to fix: toy-kit `log`), after what the device offers
            let l = adapter.limits();
            crate::log(&format!(
                "gpu: {} ({:?}); max buffer {} MB, storage binding {} MB, texture {}",
                adapter_info.name,
                adapter_info.backend,
                l.max_buffer_size >> 20,
                l.max_storage_buffer_binding_size >> 20,
                l.max_texture_dimension_2d
            ));
            device.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| {
                crate::log(&format!("gpu: {e}"))
            }));
            device.set_device_lost_callback(|reason, msg| {
                crate::log(&format!("gpu: the device was lost ({reason:?}): {msg}"))
            });
        } else {
            // the headless check: an error the device would only log is fatal here, so the check fails
            device.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| {
                crate::log(&format!("gpu: {e}"));
                panic!(
                    "a GPU validation error (logged, not fatal, on the device; fatal in the check)"
                )
            }));
        }
        // on the web the device (and with WebGL the queue) is neither Send nor Sync: one Arc type for every target
        #[allow(clippy::arc_with_non_send_sync)] // (the same Arc on every target)
        let (device, queue) = (Arc::new(device), Arc::new(queue));
        crate::budget::start_report(device.clone());
        let caps = surface.map(|s| s.get_capabilities(&adapter));
        let alpha_mode = match &caps {
            Some(c) if !c.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) => c
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto),
            _ => wgpu::CompositeAlphaMode::Opaque,
        };
        let format = match caps {
            Some(caps) => caps
                .formats
                .iter()
                .copied()
                .find(|f| {
                    matches!(
                        f,
                        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
                    )
                })
                .unwrap_or(caps.formats[0]),
            None => wgpu::TextureFormat::Rgba8Unorm,
        };
        Ok(Gpu {
            device,
            queue,
            format,
            alpha_mode,
            adapter_info,
            strict: surface.is_none(),
        })
    }

    /// Runs `f` (a toy being made), and gives back what it made with the first validation error it raised
    /// on the device, if any: a pipeline or binding this GPU can't make (compute or storage on OpenGL ES),
    /// so the caller can refuse the toy instead of showing it black. In the headless check such an error
    /// stays fatal. On WebGPU the error can't be waited for, so none is reported there (WebGL2's is).
    ///
    /// Work `f` leaves to a [`Later`](crate::later::Later) (a pipeline compiled on a thread of its own, or at
    /// a browser's first poll) is watched the same way after `f` returns: its first error goes to the
    /// [`Late`] given back, for the caller to read as the toy warms (Terra reads it until the toy's `warm`
    /// says ready: a `Later` a toy polls only after that, in `update` or `draw`, is still only logged).
    pub fn checked<R>(&self, f: impl FnOnce() -> R) -> (R, Option<String>, Late) {
        let late = Late::default();
        let watch = Some(watch::Watch {
            gpu: self.clone(),
            late: late.clone(),
        });
        let (made, error) = watch::within(&watch, || self.scoped(f));
        (made, error, late)
    }

    /// `f` inside an error scope of this thread's: what it made, and the first validation error it raised.
    fn scoped<R>(&self, f: impl FnOnce() -> R) -> (R, Option<String>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let made = f();
            let error = crate::block_on(scope.pop()).map(|e| e.to_string());
            if let (true, Some(e)) = (self.strict, &error) {
                crate::log(&format!("gpu: {e}"));
                panic!(
                    "a GPU validation error (logged, not fatal, on the device; fatal in the check)"
                );
            }
            (made, error)
        }
        #[cfg(target_arch = "wasm32")]
        {
            // WebGL2 runs wgpu's own core in the page, so its scope's answer is there at once: a toy needing
            // what WebGL2 lacks (compute, storage, a large uniform) is refused there as on OpenGL ES. WebGPU
            // answers only between frames: no scope there, so its errors still reach the log.
            if self.adapter_info.backend != wgpu::Backend::Gl {
                return (f(), None);
            }
            let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let made = f();
            let mut pop = std::pin::pin!(scope.pop());
            let waker = std::task::Waker::noop();
            let error = match std::future::Future::poll(
                pop.as_mut(),
                &mut std::task::Context::from_waker(waker),
            ) {
                std::task::Poll::Ready(e) => e.map(|e| e.to_string()),
                std::task::Poll::Pending => None,
            };
            (made, error)
        }
    }

    /// A texture, its bytes counted toward the toy's budget (`budget`).
    pub fn texture(&self, desc: &wgpu::TextureDescriptor) -> wgpu::Texture {
        crate::budget::count(crate::budget::texture_bytes(desc));
        self.device.create_texture(desc)
    }

    /// A buffer, its bytes counted toward the toy's budget (`budget`).
    pub fn buffer(&self, desc: &wgpu::BufferDescriptor) -> wgpu::Buffer {
        crate::budget::count(desc.size);
        self.device.create_buffer(desc)
    }

    pub fn shader(&self, label: &str, wgsl: &str) -> wgpu::ShaderModule {
        // TOY_DUMP_SHADERS=<dir>: every shader as the device will get it, for tools/toys/launch_check.sh
        // to translate to Metal (MSL) as the iPhone does
        if let Ok(dir) = std::env::var("TOY_DUMP_SHADERS") {
            let _ = std::fs::create_dir_all(&dir);
            let name: String = label
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            let _ = std::fs::write(
                std::path::Path::new(&dir).join(format!("{name}.wgsl")),
                wgsl,
            );
        }
        self.device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            })
    }

    /// The usual blend: the pass's colour over what is there (premultiplied).
    pub fn over() -> wgpu::BlendState {
        wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        }
    }

    /// A full-screen pipeline: three vertices, the fragment does everything (the shader's `vs_main`
    /// and `fs_main`).
    pub fn fullscreen_pipeline(
        &self,
        label: &str,
        shader: &wgpu::ShaderModule,
        layouts: &[&wgpu::BindGroupLayout],
        blend: Option<wgpu::BlendState>,
    ) -> wgpu::RenderPipeline {
        let layouts: Vec<Option<&wgpu::BindGroupLayout>> =
            layouts.iter().copied().map(Some).collect();
        let layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &layouts,
                immediate_size: 0,
            });
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
    }
}

/// An offscreen colour target the checks draw to and read back.
pub struct Offscreen {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

impl Offscreen {
    pub fn new(gpu: &Gpu, width: u32, height: u32) -> Offscreen {
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Offscreen {
            texture,
            view,
            width,
            height,
        }
    }

    /// The pixels, RGBA8, rows top down (the checks': a device lost there is a failed check).
    pub fn read(&self, gpu: &Gpu) -> Vec<u8> {
        self.try_read(gpu).expect("readback")
    }

    /// The pixels, RGBA8, rows top down, or why not: a device lost (the app in the background, a driver
    /// reset) can't map its buffer, and an app's share must not end the app.
    pub fn try_read(&self, gpu: &Gpu) -> anyhow::Result<Vec<u8>> {
        let bpr = (self.width * 4).div_ceil(256) * 256;
        // (the check's alone, and let go at once: not counted)
        let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (bpr * self.height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| anyhow::anyhow!("poll: {e}"))?;
        let data = slice
            .get_mapped_range()
            .map_err(|e| anyhow::anyhow!("mapped: {e:?}"))?;
        let mut out = Vec::with_capacity((self.width * self.height * 4) as usize);
        for y in 0..self.height {
            let row = &data[(y * bpr) as usize..(y * bpr + self.width * 4) as usize];
            out.extend_from_slice(row);
        }
        if gpu.format == wgpu::TextureFormat::Bgra8Unorm {
            for px in out.as_chunks_mut::<4>().0 {
                px.swap(0, 2);
            }
        }
        Ok(out)
    }
}

/// The device, with the limits the kit asks for (`required_limits`); on screen, where the GPU is below them
/// somewhere (an older phone's Vulkan driver), the device it does offer rather than none. The Earth asks
/// little; a toy that needs more than this GPU has is refused when it opens (Gpu::checked), not the app.
async fn device(
    adapter: &wgpu::Adapter,
    required_limits: wgpu::Limits,
    required_features: wgpu::Features,
    on_screen: bool,
) -> anyhow::Result<(wgpu::Device, wgpu::Queue)> {
    let descriptor = |required_limits| wgpu::DeviceDescriptor {
        label: Some("toy"),
        required_features,
        required_limits,
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
    };
    match adapter
        .request_device(&descriptor(required_limits.clone()))
        .await
    {
        Ok(d) => Ok(d),
        Err(e) if on_screen && !crate::budget::iphone() => {
            let mut short = Vec::new();
            required_limits.check_limits_with_fail_fn(
                &adapter.limits(),
                false,
                |name, want, have| short.push(format!("{name} {want} > {have}")),
            );
            crate::log(&format!(
                "gpu: the device refused WebGPU's defaults ({e}; {}), so the GPU's own limits",
                short.join(", ")
            ));
            Ok(adapter
                .request_device(&descriptor(adapter.limits()))
                .await?)
        }
        Err(e) => Err(e.into()),
    }
}

/// The one feature the kit asks for, where the GPU has it: timestamps, for the frame's GPU time
/// (`timer.rs`); never needed (a device without them draws the same). Under KIT_IPHONE_LIMITS only what an
/// iPhone grants.
fn features(adapter: &wgpu::Adapter) -> wgpu::Features {
    let mut f = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
    if crate::budget::iphone() {
        f &= crate::budget::iphone_features();
    }
    f
}

/// What the kit asks of the device: WebGPU's default limits, the adapter's texture sizes (at least
/// 4096), and only the optional timestamps (`features`). Under KIT_IPHONE_LIMITS=1 (the launch check) the same request is made with an
/// iPhone's limits in place of this adapter's, and it must fit what an iPhone grants, so a buffer,
/// binding or pipeline the phone's device would refuse fails here too. On WebGL2 (the web's fallback)
/// WebGL2's own limits instead: no compute or storage there.
fn required_limits(
    adapter: &wgpu::Adapter,
    adapter_info: &wgpu::AdapterInfo,
    required_features: wgpu::Features,
) -> anyhow::Result<wgpu::Limits> {
    let base = if adapter_info.backend == wgpu::Backend::Gl {
        wgpu::Limits::downlevel_webgl2_defaults()
    } else {
        wgpu::Limits::default()
    };
    let request = |granted: &wgpu::Limits| {
        let mut l = base.clone().using_resolution(granted.clone());
        l.max_texture_dimension_2d = l.max_texture_dimension_2d.max(4096);
        // the iOS Simulator grants 15 inter-stage variables where wgpu's default asks 16, so asking the
        // default refused the device and nothing started; ask no more than is granted (a phone grants 31)
        l.max_inter_stage_shader_variables = l
            .max_inter_stage_shader_variables
            .min(granted.max_inter_stage_shader_variables);
        l
    };
    Ok(if crate::budget::iphone() {
        let phone = crate::budget::iphone_limits();
        let l = request(&phone);
        let mut over = Vec::new();
        l.check_limits_with_fail_fn(&phone, false, |name, want, have| {
            over.push(format!("{name} {want} > {have}"))
        });
        anyhow::ensure!(
            over.is_empty(),
            "an iPhone would refuse the device: {}",
            over.join(", ")
        );
        let lacking = required_features - crate::budget::iphone_features();
        anyhow::ensure!(
            lacking.is_empty(),
            "an iPhone lacks the features {lacking:?}"
        );
        log::info!("the iPhone's limits (KIT_IPHONE_LIMITS)");
        l
    } else {
        request(&adapter.limits())
    })
}

/// One device for a test binary's GPU tests, made once and shared: tests run in parallel, and each making its
/// own Vulkan instance and device at once is a likely cause of the SIGSEGV CI's lavapipe gave mid-run in
/// `toy-kit without the globe` (walkthrough 3, Dec 2026); a device is slow to make, too.
#[cfg(test)]
pub(crate) fn shared() -> Option<Gpu> {
    static GPU: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    GPU.get_or_init(|| crate::check::gpu().ok()).clone()
}
