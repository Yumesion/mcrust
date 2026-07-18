use crate::block::BlockId;
use crate::chunk::Vertex;
use crate::net::RemotePlayer;
use crate::player::Player;
use crate::skin::{self, SkinManager};
use crate::world::{ChunkMesh, World};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::sync::Arc;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    sky_color: [f32; 4],
    light_params: [f32; 4], // x=daylight 0..1, y=ambient, z=w unused
}

const CHUNK_VERTEX_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<Vertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![
        0 => Float32x3, // position
        1 => Float32x3, // normal
        2 => Float32x2, // uv
        3 => Float32,   // ao
        4 => Float32,   // light
    ],
};

pub struct Renderer {
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    opaque_pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group_layout: wgpu::BindGroupLayout,
    block_bind_group: wgpu::BindGroup,
    skin_bind_group: wgpu::BindGroup,
    #[allow(dead_code)]
    block_atlas: wgpu::Texture,
    skin_texture: wgpu::Texture,
    skin_view: wgpu::TextureView,
    block_sampler: wgpu::Sampler,
    depth: wgpu::Texture,
    depth_view: wgpu::TextureView,
    crosshair_pipeline: wgpu::RenderPipeline,
    crosshair_vertex: wgpu::Buffer,
    crosshair_index: wgpu::Buffer,
    player_vertex: wgpu::Buffer,
    player_index: wgpu::Buffer,
    player_index_count: u32,
    player_ubos: Vec<wgpu::Buffer>,
    player_bind_groups: Vec<wgpu::BindGroup>,
    #[allow(dead_code)]
    mob_atlas: wgpu::Texture,
    #[allow(dead_code)]
    mob_view: wgpu::TextureView,
    mob_meshes: Vec<(wgpu::Buffer, wgpu::Buffer, u32)>,
    mob_ubos: Vec<wgpu::Buffer>,
    mob_instance_bgs: Vec<wgpu::BindGroup>,
    rain_vertex: wgpu::Buffer,
    rain_index: wgpu::Buffer,
    rain_capacity: u32,
    pub sky_color: [f32; 4],
    pub daylight: f32,
    pub ambient: f32,
    pub egui_renderer: egui_wgpu::Renderer,
    pub egui_state: egui_winit::State,
    pub egui_ctx: egui::Context,
}

impl Renderer {
    pub async fn new(
        window: Arc<winit::window::Window>,
        skin: &SkinManager,
        atlas: &crate::textures::TextureAtlas,
    ) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Pas de GPU compatible wgpu");

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("MC-Rust Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .expect("Impossible de créer le device wgpu");

        let device = Arc::new(device);
        let queue = Arc::new(queue);

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let sky_color = [0.53, 0.81, 0.98, 1.0];
        let daylight = 1.0;
        let ambient = 0.25;

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniforms"),
            contents: bytemuck::bytes_of(&Uniforms {
                view_proj: Mat4::IDENTITY.to_cols_array_2d(),
                model: Mat4::IDENTITY.to_cols_array_2d(),
                sky_color,
                light_params: [daylight, ambient, 0.0, 0.0],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let block_atlas = create_block_atlas(&device, &queue, atlas);
        let block_view = block_atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let (skin_texture, skin_view) = create_skin_texture(&device, &queue, skin);
        let block_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let block_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Block Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&block_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&block_sampler),
                },
            ],
        });

        let skin_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Skin Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&skin_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&block_sampler),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Voxel Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/voxel.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let opaque_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Opaque Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[CHUNK_VERTEX_LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let transparent_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Transparent Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[CHUNK_VERTEX_LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let (depth, depth_view) = create_depth(&device, config.width, config.height);

        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("UI Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui.wgsl").into()),
        });

        let ui_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let crosshair_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Crosshair Pipeline"),
            layout: Some(&ui_layout),
            vertex: wgpu::VertexState {
                module: &ui_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: 24, // pos vec2 (8) + color vec4 (16)
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            // Must match the transparent pass (Depth32Float) even if we don't write depth
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let crosshair_verts: [[f32; 6]; 8] = [
            [-0.01, -0.002, 1.0, 1.0, 1.0, 0.9],
            [0.01, -0.002, 1.0, 1.0, 1.0, 0.9],
            [0.01, 0.002, 1.0, 1.0, 1.0, 0.9],
            [-0.01, 0.002, 1.0, 1.0, 1.0, 0.9],
            [-0.002, -0.01, 1.0, 1.0, 1.0, 0.9],
            [0.002, -0.01, 1.0, 1.0, 1.0, 0.9],
            [0.002, 0.01, 1.0, 1.0, 1.0, 0.9],
            [-0.002, 0.01, 1.0, 1.0, 1.0, 0.9],
        ];

        let crosshair_vertex = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Crosshair V"),
            contents: bytemuck::cast_slice(&crosshair_verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let crosshair_index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Crosshair I"),
            contents: bytemuck::cast_slice(&[0u16, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]),
            usage: wgpu::BufferUsages::INDEX,
        });

        let (pverts, pinds) = skin::build_steve_mesh();
        let player_index_count = pinds.len() as u32;
        let player_vertex = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Player V"),
            contents: bytemuck::cast_slice(&pverts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let player_index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Player I"),
            contents: bytemuck::cast_slice(&pinds),
            usage: wgpu::BufferUsages::INDEX,
        });

        // Separate uniform buffers so several players can draw in one submit
        let mut player_ubos = Vec::new();
        let mut player_bind_groups = Vec::new();
        for i in 0..8 {
            let ubo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("Player UBO {i}")),
                contents: bytemuck::bytes_of(&Uniforms {
                    view_proj: Mat4::IDENTITY.to_cols_array_2d(),
                    model: Mat4::IDENTITY.to_cols_array_2d(),
                    sky_color,
                    light_params: [daylight, ambient, 0.0, 0.0],
                }),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("Player BG {i}")),
                layout: &bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: ubo.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&skin_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&block_sampler),
                    },
                ],
            });
            player_ubos.push(ubo);
            player_bind_groups.push(bg);
        }

        // Mob atlas + meshes (cow, pig, sheep, zombie)
        let (mob_w, mob_h, mob_pixels) = crate::mobs::mob_atlas_rgba();
        let mob_atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Mob Atlas"),
            size: wgpu::Extent3d {
                width: mob_w,
                height: mob_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &mob_atlas,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &mob_pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * mob_w),
                rows_per_image: Some(mob_h),
            },
            wgpu::Extent3d {
                width: mob_w,
                height: mob_h,
                depth_or_array_layers: 1,
            },
        );
        let mob_view = mob_atlas.create_view(&wgpu::TextureViewDescriptor::default());

        let upload_mob_mesh =
            |label: &str, verts: &[Vertex], inds: &[u32]| -> (wgpu::Buffer, wgpu::Buffer, u32) {
                let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{label} V")),
                    contents: bytemuck::cast_slice(verts),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{label} I")),
                    contents: bytemuck::cast_slice(inds),
                    usage: wgpu::BufferUsages::INDEX,
                });
                (vb, ib, inds.len() as u32)
            };
        let mob_meshes: Vec<_> = crate::mobs::build_all_mob_meshes()
            .into_iter()
            .enumerate()
            .map(|(i, (v, idx))| upload_mob_mesh(&format!("Mob {i}"), &v, &idx))
            .collect();

        let mut mob_ubos = Vec::new();
        let mut mob_instance_bgs = Vec::new();
        for i in 0..32 {
            let ubo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("Mob UBO {i}")),
                contents: bytemuck::bytes_of(&Uniforms {
                    view_proj: Mat4::IDENTITY.to_cols_array_2d(),
                    model: Mat4::IDENTITY.to_cols_array_2d(),
                    sky_color,
                    light_params: [daylight, ambient, 0.0, 0.0],
                }),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("Mob BG {i}")),
                layout: &bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: ubo.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&mob_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&block_sampler),
                    },
                ],
            });
            mob_ubos.push(ubo);
            mob_instance_bgs.push(bg);
        }

        let rain_capacity = 2000u32;
        let rain_index_capacity = 3000u32;
        let rain_vertex = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Rain V"),
            size: (rain_capacity as u64) * std::mem::size_of::<Vertex>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let rain_index = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Rain I"),
            size: (rain_index_capacity as u64) * std::mem::size_of::<u32>() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, config.format, None, 1, false);

        Self {
            device,
            queue,
            surface,
            config,
            opaque_pipeline,
            transparent_pipeline,
            uniform_buffer,
            bind_group_layout,
            block_bind_group,
            skin_bind_group,
            block_atlas,
            skin_texture,
            skin_view,
            block_sampler,
            depth,
            depth_view,
            crosshair_pipeline,
            crosshair_vertex,
            crosshair_index,
            player_vertex,
            player_index,
            player_index_count,
            player_ubos,
            player_bind_groups,
            mob_atlas,
            mob_view,
            mob_meshes,
            mob_ubos,
            mob_instance_bgs,
            rain_vertex,
            rain_index,
            rain_capacity,
            sky_color,
            daylight,
            ambient,
            egui_renderer,
            egui_state,
            egui_ctx,
        }
    }

    /// `t` in `[0,1)` where 0=dawn, 0.25=noon, 0.5=dusk, 0.75=midnight.
    pub fn set_time_of_day(&mut self, t: f32) {
        let t = t.rem_euclid(1.0);
        // Sun height: 1 at noon, 0 at dawn/dusk, -1 at midnight
        let sun = (t * std::f32::consts::TAU).sin();
        self.daylight = sun.max(0.0);
        self.ambient = 0.02 + 0.22 * self.daylight;

        let day = [0.53, 0.81, 0.98, 1.0];
        let sunset = [0.98, 0.55, 0.30, 1.0];
        let night = [0.01, 0.015, 0.05, 1.0];

        self.sky_color = if sun > 0.2 {
            let f = ((sun - 0.2) / 0.8).clamp(0.0, 1.0);
            lerp_rgba(sunset, day, f)
        } else if sun > -0.15 {
            let f = ((sun + 0.15) / 0.35).clamp(0.0, 1.0);
            lerp_rgba(night, sunset, f)
        } else {
            night
        };
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            let (depth, depth_view) = create_depth(&self.device, width, height);
            self.depth = depth;
            self.depth_view = depth_view;
        }
    }

    pub fn update_skin_texture(&mut self, skin: &SkinManager) {
        let (w, h) = skin.texture_size();
        // Recreate if size changed
        let size = self.skin_texture.size();
        if size.width != w || size.height != h {
            let (tex, view) = create_skin_texture(&self.device, &self.queue, skin);
            self.skin_texture = tex;
            self.skin_view = view;
            self.skin_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Skin Bind Group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&self.skin_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.block_sampler),
                    },
                ],
            });
            return;
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.skin_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            skin.texture_bytes(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * w),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }

    fn write_uniforms(&self, view_proj: Mat4, model: Mat4) {
        let uniforms = Uniforms {
            view_proj: view_proj.to_cols_array_2d(),
            model: model.to_cols_array_2d(),
            sky_color: self.sky_color,
            light_params: [self.daylight, self.ambient, 0.0, 0.0],
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    pub fn render(
        &mut self,
        window: &winit::window::Window,
        view_proj: Mat4,
        world: &World,
        player: &Player,
        remotes: &[RemotePlayer],
        mobs: &[crate::mobs::Mob],
        rain: Option<&(Vec<crate::chunk::Vertex>, Vec<u32>)>,
        show_crosshair: bool,
        full_output: egui::FullOutput,
    ) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // Pass 1: opaque chunks
        self.write_uniforms(view_proj, Mat4::IDENTITY);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Opaque Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.sky_color[0] as f64,
                            g: self.sky_color[1] as f64,
                            b: self.sky_color[2] as f64,
                            a: self.sky_color[3] as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.opaque_pipeline);
            pass.set_bind_group(0, &self.block_bind_group, &[]);
            for mesh in world.meshes.values() {
                if let Some(opaque) = &mesh.opaque {
                    pass.set_vertex_buffer(0, opaque.vertex_buffer.slice(..));
                    pass.set_index_buffer(opaque.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..opaque.index_count, 0, 0..1);
                }
            }
        }

        // Pass 2: player models (same encoder, separate UBOs — no mid-frame submit)
        let mut models = Vec::new();
        if player.third_person {
            models.push(skin::player_model_matrix(
                player.body_position(),
                player.camera.yaw,
            ));
        }
        for remote in remotes {
            models.push(skin::player_model_matrix(
                remote.position - Vec3::Y * 1.7,
                remote.yaw,
            ));
        }
        for (i, model) in models.iter().enumerate().take(self.player_ubos.len()) {
            let uniforms = Uniforms {
                view_proj: view_proj.to_cols_array_2d(),
                model: model.to_cols_array_2d(),
                sky_color: self.sky_color,
                light_params: [self.daylight, self.ambient, 0.0, 0.0],
            };
            self.queue
                .write_buffer(&self.player_ubos[i], 0, bytemuck::bytes_of(&uniforms));
        }
        if !models.is_empty() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Player Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.opaque_pipeline);
            for i in 0..models.len().min(self.player_ubos.len()) {
                pass.set_bind_group(0, &self.player_bind_groups[i], &[]);
                pass.set_vertex_buffer(0, self.player_vertex.slice(..));
                pass.set_index_buffer(self.player_index.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.player_index_count, 0, 0..1);
            }
        }

        // Pass 2b: mobs (opaque, own atlas)
        let mob_count = mobs.len().min(self.mob_ubos.len());
        for (i, mob) in mobs.iter().enumerate().take(mob_count) {
            let model = crate::mobs::mob_model_matrix(mob.position, mob.yaw, mob.scale());
            let uniforms = Uniforms {
                view_proj: view_proj.to_cols_array_2d(),
                model: model.to_cols_array_2d(),
                sky_color: self.sky_color,
                light_params: [self.daylight, self.ambient, 0.0, 0.0],
            };
            self.queue
                .write_buffer(&self.mob_ubos[i], 0, bytemuck::bytes_of(&uniforms));
        }
        if mob_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mob Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.opaque_pipeline);
            for (i, mob) in mobs.iter().enumerate().take(mob_count) {
                let mesh_idx = mob.kind.mesh_index().min(self.mob_meshes.len().saturating_sub(1));
                let (vb, ib, count) = &self.mob_meshes[mesh_idx];
                pass.set_bind_group(0, &self.mob_instance_bgs[i], &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*count, 0, 0..1);
            }
        }

        // Pass 3: transparent + rain + crosshair
        self.write_uniforms(view_proj, Mat4::IDENTITY);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Transparent Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.transparent_pipeline);
            pass.set_bind_group(0, &self.block_bind_group, &[]);
            for mesh in world.meshes.values() {
                if let Some(tr) = &mesh.transparent {
                    pass.set_vertex_buffer(0, tr.vertex_buffer.slice(..));
                    pass.set_index_buffer(tr.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..tr.index_count, 0, 0..1);
                }
            }
            if let Some((rain_verts, rain_inds)) = rain {
                if !rain_verts.is_empty() && !rain_inds.is_empty() {
                    let vcount = rain_verts.len().min(self.rain_capacity as usize);
                    let icount = rain_inds.len().min(3000);
                    self.queue.write_buffer(
                        &self.rain_vertex,
                        0,
                        bytemuck::cast_slice(&rain_verts[..vcount]),
                    );
                    self.queue.write_buffer(
                        &self.rain_index,
                        0,
                        bytemuck::cast_slice(&rain_inds[..icount]),
                    );
                    pass.set_pipeline(&self.transparent_pipeline);
                    pass.set_bind_group(0, &self.block_bind_group, &[]);
                    pass.set_vertex_buffer(0, self.rain_vertex.slice(..));
                    pass.set_index_buffer(self.rain_index.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..icount as u32, 0, 0..1);
                }
            }
            if show_crosshair {
                pass.set_pipeline(&self.crosshair_pipeline);
                pass.set_vertex_buffer(0, self.crosshair_vertex.slice(..));
                pass.set_index_buffer(self.crosshair_index.slice(..), wgpu::IndexFormat::Uint16);
                pass.draw_indexed(0..12, 0, 0..1);
            }
        }

        // egui: update textures BEFORE any submit that uses them
        self.egui_state
            .handle_platform_output(window, full_output.platform_output);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: full_output.pixels_per_point,
        };
        let tris = self
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }

        self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &tris,
            &screen,
        );

        {
            let ui_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("UI Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            let mut ui_pass = ui_pass.forget_lifetime();
            self.egui_renderer.render(&mut ui_pass, &tris, &screen);
        }

        // ONE submit for the whole frame, then free egui textures
        self.queue.submit(std::iter::once(encoder.finish()));
        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        output.present();
        Ok(())
    }
}

fn lerp_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

fn create_depth(device: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Depth"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    (depth, view)
}

fn create_block_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    atlas: &crate::textures::TextureAtlas,
) -> wgpu::Texture {
    let atlas_size = atlas.size;
    let pixels = &atlas.pixels;

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Block Atlas"),
        size: wgpu::Extent3d {
            width: atlas_size,
            height: atlas_size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * atlas_size),
            rows_per_image: Some(atlas_size),
        },
        wgpu::Extent3d {
            width: atlas_size,
            height: atlas_size,
            depth_or_array_layers: 1,
        },
    );

    texture
}

fn create_skin_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    skin: &SkinManager,
) -> (wgpu::Texture, wgpu::TextureView) {
    let (w, h) = skin.texture_size();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Skin"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        skin.texture_bytes(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * w),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );

    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

#[allow(dead_code)]
fn _block_id_hint(_: BlockId) {}

#[allow(dead_code)]
fn _chunk_mesh_hint(_: &ChunkMesh) {}
