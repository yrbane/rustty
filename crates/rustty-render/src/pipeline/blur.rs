//! Flou du fond derrière une modale. La scène est rendue dans une texture
//! à la taille de la fenêtre, réduite au quart (chaque pixel compte),
//! floutée en deux passes (horizontale puis verticale), puis agrandie sur
//! la cible avec un voile sombre. Les textures ne sont recréées qu'au
//! changement de taille : en régime établi, composer une image ne crée
//! aucun objet GPU ; `release` les rend quand la modale se ferme.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt as _;

use super::common::{sampler, shader, texture_layout};
use crate::gpu::GpuContext;

/// Part de noir mélangée au fond flouté sous la modale.
pub const VEIL: f32 = 0.45;

/// Facteur de réduction des textures intermédiaires.
const DOWNSCALE: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Params {
    texel: [f32; 2],
    direction: [f32; 2],
    veil: f32,
    _pad: [f32; 3],
}

/// Une texture et sa vue, liée au layout de lecture du shader.
struct Target {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

struct Textures {
    size: (u32, u32),
    scene: Target,
    half_a: Target,
    half_b: Target,
}

pub struct Blur {
    downsample_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    downsample: wgpu::Buffer,
    horizontal: wgpu::Buffer,
    vertical: wgpu::Buffer,
    composite: wgpu::Buffer,
    params_binds: [wgpu::BindGroup; 4],
    textures: Option<Textures>,
}

impl Blur {
    pub fn new(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let device = &ctx.device;
        let module = shader(device, "rustty-blur", include_str!("../shaders/blur.wgsl"));
        let texture_layout = texture_layout(device, "rustty-blur-texture");
        let params_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rustty-blur-params"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rustty-blur"),
            bind_group_layouts: &[Some(&texture_layout), Some(&params_layout)],
            ..Default::default()
        });
        let pipeline = |label: &str, entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let buffer = |label: &str| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::bytes_of(&Params::zeroed()),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        let (downsample, horizontal, vertical, composite) = (
            buffer("rustty-blur-downsample"),
            buffer("rustty-blur-horizontal"),
            buffer("rustty-blur-vertical"),
            buffer("rustty-blur-composite"),
        );
        let bind = |buffer: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("rustty-blur-params"),
                layout: &params_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            })
        };
        let params_binds = [
            bind(&downsample),
            bind(&horizontal),
            bind(&vertical),
            bind(&composite),
        ];
        Self {
            downsample_pipeline: pipeline("rustty-blur-downsample", "fs_downsample"),
            blur_pipeline: pipeline("rustty-blur-pass", "fs_blur"),
            composite_pipeline: pipeline("rustty-blur-composite", "fs_composite"),
            texture_layout,
            sampler: sampler(device, "rustty-blur", wgpu::FilterMode::Linear),
            format,
            downsample,
            horizontal,
            vertical,
            composite,
            params_binds,
            textures: None,
        }
    }

    /// (Re)crée les textures pour une fenêtre de `width × height` ; rend
    /// vrai si elles ont changé, faux si la taille est déjà la bonne.
    pub fn ensure_size(&mut self, ctx: &GpuContext, width: u32, height: u32) -> bool {
        let size = (width.max(1), height.max(1));
        if self.textures.as_ref().is_some_and(|t| t.size == size) {
            return false;
        }
        let reduced = (
            size.0.div_ceil(DOWNSCALE).max(1),
            size.1.div_ceil(DOWNSCALE).max(1),
        );
        let texel = [1.0 / reduced.0 as f32, 1.0 / reduced.1 as f32];
        let write = |buffer: &wgpu::Buffer, texel: [f32; 2], direction: [f32; 2]| {
            let params = Params {
                texel,
                direction,
                veil: 0.0,
                _pad: [0.0; 3],
            };
            ctx.queue
                .write_buffer(buffer, 0, bytemuck::bytes_of(&params));
        };
        // La réduction lit la scène : son pas est un pixel de scène.
        write(
            &self.downsample,
            [1.0 / size.0 as f32, 1.0 / size.1 as f32],
            [0.0, 0.0],
        );
        write(&self.horizontal, texel, [1.0, 0.0]);
        write(&self.vertical, texel, [0.0, 1.0]);
        self.textures = Some(Textures {
            size,
            scene: self.target(ctx, "rustty-blur-scene", size),
            half_a: self.target(ctx, "rustty-blur-a", reduced),
            half_b: self.target(ctx, "rustty-blur-b", reduced),
        });
        true
    }

    fn target(&self, ctx: &GpuContext, label: &str, (width, height): (u32, u32)) -> Target {
        let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Target { view, bind }
    }

    /// Rend les textures ; le prochain `ensure_size` les recrée.
    pub fn release(&mut self) {
        self.textures = None;
    }

    /// La cible où dessiner la scène à flouter. Appeler `ensure_size` avant.
    pub fn scene_view(&self) -> &wgpu::TextureView {
        &self
            .textures
            .as_ref()
            .expect("ensure_size d'abord")
            .scene
            .view
    }

    /// Floute la scène et la pose sur `target`, assombrie de `veil`.
    pub fn composite(&self, ctx: &GpuContext, target: &wgpu::TextureView, veil: f32) {
        let textures = self.textures.as_ref().expect("ensure_size d'abord");
        let params = Params {
            texel: [0.0; 2],
            direction: [0.0; 2],
            veil,
            _pad: [0.0; 3],
        };
        ctx.queue
            .write_buffer(&self.composite, 0, bytemuck::bytes_of(&params));
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("rustty-blur"),
            });
        let passes = [
            (
                &self.downsample_pipeline,
                &textures.scene,
                &textures.half_a.view,
                0,
            ),
            (
                &self.blur_pipeline,
                &textures.half_a,
                &textures.half_b.view,
                1,
            ),
            (
                &self.blur_pipeline,
                &textures.half_b,
                &textures.half_a.view,
                2,
            ),
            (&self.composite_pipeline, &textures.half_a, target, 3),
        ];
        for (pipeline, source, dest, params) in passes {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rustty-blur"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: dest,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &source.bind, &[]);
            pass.set_bind_group(1, &self.params_binds[params], &[]);
            pass.draw(0..3, 0..1);
        }
        ctx.queue.submit(Some(encoder.finish()));
    }
}
