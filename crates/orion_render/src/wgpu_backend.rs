use crate::{Color, RendererStats};
use orion_platform::PlatformWindow;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WgpuRendererError {
    #[error("failed to create GPU surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("failed to request GPU adapter: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),
    #[error("failed to request GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("surface does not expose a default configuration for {width}x{height}")]
    MissingSurfaceConfig { width: u32, height: u32 },
    #[error("surface validation failed")]
    SurfaceValidation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderFrameOutcome {
    Presented,
    Skipped,
    Reconfigured,
}

pub struct WgpuRenderer {
    window: PlatformWindow,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    clear_color: Color,
    stats: RendererStats,
}

impl WgpuRenderer {
    pub fn new(window: PlatformWindow, clear_color: Color) -> Result<Self, WgpuRendererError> {
        pollster::block_on(Self::new_async(window, clear_color))
    }

    pub async fn new_async(
        window: PlatformWindow,
        clear_color: Color,
    ) -> Result<Self, WgpuRendererError> {
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.winit_window())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("orion_render_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                trace: wgpu::Trace::Off,
            })
            .await?;

        let (width, height) = window.inner_size();
        let config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or(WgpuRendererError::MissingSurfaceConfig { width, height })?;
        surface.configure(&device, &config);

        Ok(Self {
            window,
            instance,
            surface,
            device,
            queue,
            config,
            clear_color,
            stats: RendererStats::default(),
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self) -> Result<RenderFrameOutcome, WgpuRendererError> {
        self.stats = RendererStats::default();

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(RenderFrameOutcome::Skipped);
            }
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                drop(texture);
                self.reconfigure();
                return Ok(RenderFrameOutcome::Reconfigured);
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.reconfigure();
                return Ok(RenderFrameOutcome::Reconfigured);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self.instance.create_surface(self.window.winit_window())?;
                self.reconfigure();
                return Ok(RenderFrameOutcome::Reconfigured);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(WgpuRendererError::SurfaceValidation);
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("orion_clear_encoder"),
            });

        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("orion_clear_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color.into()),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        self.queue.submit(Some(encoder.finish()));
        self.window.pre_present_notify();
        frame.present();
        self.stats.draw_calls = 1;

        Ok(RenderFrameOutcome::Presented)
    }

    pub fn stats(&self) -> RendererStats {
        self.stats
    }

    fn reconfigure(&mut self) {
        self.surface.configure(&self.device, &self.config);
    }
}
