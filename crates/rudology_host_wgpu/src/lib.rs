use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use rudology_render::{QuadInstance, SceneSnapshot};
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

const SHADER: &str = include_str!("quad.wgsl");

pub trait HostedApp {
    fn title(&self) -> String;
    fn on_frame(&mut self, frame_delta_seconds: f32);
    fn snapshot(&mut self) -> SceneSnapshot;
}

pub fn run_native(app: impl HostedApp + 'static) -> Result<()> {
    let event_loop = EventLoop::new()?;
    let mut runner = HostRunner::new(app);
    event_loop.run_app(&mut runner)?;
    Ok(())
}

struct HostRunner<T: HostedApp> {
    app: T,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    last_frame_instant: Instant,
}

impl<T: HostedApp> HostRunner<T> {
    fn new(app: T) -> Self {
        Self {
            app,
            window: None,
            renderer: None,
            last_frame_instant: Instant::now(),
        }
    }

    fn render(&mut self, _event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let now = Instant::now();
        let frame_delta_seconds = (now - self.last_frame_instant).as_secs_f32().min(0.1);
        self.last_frame_instant = now;

        self.app.on_frame(frame_delta_seconds);
        window.set_title(&self.app.title());

        let snapshot = self.app.snapshot();
        if let Err(error) = renderer.render(&snapshot) {
            match error {
                SurfaceAcquireError::Lost | SurfaceAcquireError::Outdated => {
                    renderer.resize(renderer.surface_size);
                }
                SurfaceAcquireError::Timeout
                | SurfaceAcquireError::Occluded
                | SurfaceAcquireError::Validation => {}
            }
        }
    }
}

impl<T: HostedApp> ApplicationHandler for HostRunner<T> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(
                    WindowAttributes::default()
                        .with_title("Rudology")
                        .with_inner_size(PhysicalSize::new(1440, 900)),
                )
                .expect("failed to create window"),
        );

        let renderer =
            pollster::block_on(Renderer::new(window.clone())).expect("failed to create renderer");

        self.last_frame_instant = Instant::now();
        self.renderer = Some(renderer);
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.render(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    surface_size: PhysicalSize<u32>,
    pipeline: wgpu::RenderPipeline,
    quad_vertex_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
}

enum SurfaceAcquireError {
    Timeout,
    Occluded,
    Outdated,
    Lost,
    Validation,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct QuadVertex {
    local_position: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct QuadInstanceRaw {
    position: [f32; 2],
    size: [f32; 2],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GlobalsRaw {
    world_size: [f32; 2],
    _padding: [f32; 2],
}

impl Renderer {
    async fn new(window: Arc<Window>) -> Result<Self> {
        let surface_size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window)
            .context("failed to create surface")?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .context("failed to request adapter")?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .context("failed to request device")?;

        let mut config = surface
            .get_default_config(
                &adapter,
                surface_size.width.max(1),
                surface_size.height.max(1),
            )
            .context("surface is not supported by the selected adapter")?;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rudology-quad-shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let globals = GlobalsRaw {
            world_size: [2400.0, 1400.0],
            _padding: [0.0, 0.0],
        };
        let globals_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rudology-globals-buffer"),
            contents: bytemuck::bytes_of(&globals),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let globals_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("rudology-globals-layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rudology-globals-bind-group"),
            layout: &globals_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rudology-pipeline-layout"),
            bind_group_layouts: &[Some(&globals_bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rudology-quad-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<QuadVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                        }],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<QuadInstanceRaw>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 1,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            wgpu::VertexAttribute {
                                offset: 8,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            wgpu::VertexAttribute {
                                offset: 16,
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                        ],
                    },
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let quad_vertices = [
            QuadVertex {
                local_position: [-0.5, -0.5],
            },
            QuadVertex {
                local_position: [0.5, -0.5],
            },
            QuadVertex {
                local_position: [0.5, 0.5],
            },
            QuadVertex {
                local_position: [-0.5, -0.5],
            },
            QuadVertex {
                local_position: [0.5, 0.5],
            },
            QuadVertex {
                local_position: [-0.5, 0.5],
            },
        ];
        let quad_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rudology-quad-vertex-buffer"),
            contents: bytemuck::cast_slice(&quad_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let instance_capacity = 16_384usize;
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rudology-instance-buffer"),
            size: (instance_capacity * std::mem::size_of::<QuadInstanceRaw>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            surface_size,
            pipeline,
            quad_vertex_buffer,
            instance_buffer,
            instance_capacity,
            globals_buffer,
            globals_bind_group,
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.surface_size = size;
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
    }

    fn render(&mut self, snapshot: &SceneSnapshot) -> Result<(), SurfaceAcquireError> {
        if self.surface_size.width == 0 || self.surface_size.height == 0 {
            return Ok(());
        }

        if snapshot.quads.len() > self.instance_capacity {
            self.instance_capacity = snapshot.quads.len().next_power_of_two();
            self.instance_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("rudology-instance-buffer"),
                size: (self.instance_capacity * std::mem::size_of::<QuadInstanceRaw>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        let instances: Vec<QuadInstanceRaw> = snapshot.quads.iter().map(map_instance).collect();
        let globals = GlobalsRaw {
            world_size: snapshot.world_size,
            _padding: [0.0, 0.0],
        };

        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
        self.queue
            .write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout => return Err(SurfaceAcquireError::Timeout),
            wgpu::CurrentSurfaceTexture::Occluded => return Err(SurfaceAcquireError::Occluded),
            wgpu::CurrentSurfaceTexture::Outdated => return Err(SurfaceAcquireError::Outdated),
            wgpu::CurrentSurfaceTexture::Lost => return Err(SurfaceAcquireError::Lost),
            wgpu::CurrentSurfaceTexture::Validation => return Err(SurfaceAcquireError::Validation),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("rudology-render-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rudology-render-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: snapshot.clear_color[0] as f64,
                            g: snapshot.clear_color[1] as f64,
                            b: snapshot.clear_color[2] as f64,
                            a: snapshot.clear_color[3] as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.globals_bind_group, &[]);
            pass.set_vertex_buffer(0, self.quad_vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            pass.draw(0..6, 0..instances.len() as u32);
        }

        self.queue.submit(Some(encoder.finish()));
        frame.present();
        Ok(())
    }
}

fn map_instance(instance: &QuadInstance) -> QuadInstanceRaw {
    QuadInstanceRaw {
        position: instance.position,
        size: instance.size,
        color: instance.color,
    }
}
