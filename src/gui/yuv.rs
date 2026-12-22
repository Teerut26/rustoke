//! Video frames on the GPU: uploads the decoder's YUV planes and converts them
//! to RGB in a shader, so no CPU time is spent on pixels.

use eframe::egui::TextureId;
use eframe::egui_wgpu::RenderState;
use eframe::wgpu;

use crate::video::YuvFrame;

/// egui expects user textures in this format, holding gamma-encoded colours.
const PICTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct YuvPicture {
    state: RenderState,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    target: Option<Target>,
}

/// Textures for one frame size.
struct Target {
    size: [usize; 2],
    planes: [wgpu::Texture; 3],
    bind_group: wgpu::BindGroup,
    picture: wgpu::TextureView,
    id: TextureId,
}

impl YuvPicture {
    pub fn new(state: RenderState) -> Self {
        let device = &state.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("yuv.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rustoke_yuv"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(PICTURE_FORMAT.into())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rustoke_yuv"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            state,
            pipeline,
            sampler,
            target: None,
        }
    }

    /// Show `frame` in the picture and return the texture to paint.
    pub fn upload(&mut self, frame: &YuvFrame) -> TextureId {
        if self.target.as_ref().is_none_or(|t| t.size != frame.size) {
            self.release();
            self.target = Some(self.create_target(frame.size));
        }
        let target = self.target.as_ref().expect("target was just created");
        for (texture, (data, [width, height])) in target.planes.iter().zip(frame.planes()) {
            self.state.queue.write_texture(
                texture.as_image_copy(),
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width as u32),
                    rows_per_image: Some(height as u32),
                },
                texture.size(),
            );
        }
        let mut encoder = self
            .state
            .device
            .create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rustoke_yuv"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.picture,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &target.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.state.queue.submit([encoder.finish()]);
        target.id
    }

    fn create_target(&self, size: [usize; 2]) -> Target {
        let device = &self.state.device;
        let texture = |[width, height]: [usize; 2], format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("rustoke_video"),
                size: wgpu::Extent3d {
                    width: width as u32,
                    height: height as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };
        let planes = YuvFrame::plane_sizes(size).map(|size| {
            texture(
                size,
                wgpu::TextureFormat::R8Unorm,
                wgpu::TextureUsages::COPY_DST,
            )
        });
        let views = planes
            .each_ref()
            .map(|p| p.create_view(&Default::default()));
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let picture = texture(size, PICTURE_FORMAT, usage).create_view(&Default::default());
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rustoke_yuv"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                entry(0, wgpu::BindingResource::TextureView(&views[0])),
                entry(1, wgpu::BindingResource::TextureView(&views[1])),
                entry(2, wgpu::BindingResource::TextureView(&views[2])),
                entry(3, wgpu::BindingResource::Sampler(&self.sampler)),
            ],
        });
        let id = self.state.renderer.write().register_native_texture(
            device,
            &picture,
            wgpu::FilterMode::Linear,
        );
        Target {
            size,
            planes,
            bind_group,
            picture,
            id,
        }
    }

    fn release(&mut self) {
        if let Some(target) = self.target.take() {
            self.state.renderer.write().free_texture(&target.id);
        }
    }
}

impl Drop for YuvPicture {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui_wgpu::{Renderer, RendererOptions};
    use std::sync::Arc;

    /// None on machines without a graphics card.
    async fn render_state() -> Option<RenderState> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance.request_adapter(&Default::default()).await.ok()?;
        let (device, queue) = adapter.request_device(&Default::default()).await.ok()?;
        let renderer = Renderer::new(&device, PICTURE_FORMAT, RendererOptions::default());
        Some(RenderState {
            available_adapters: vec![adapter.clone()],
            adapter,
            instance,
            device,
            queue,
            target_format: PICTURE_FORMAT,
            renderer: Arc::new(eframe::egui::mutex::RwLock::new(renderer)),
        })
    }

    fn first_pixel(picture: &YuvPicture) -> [u8; 3] {
        let RenderState { device, queue, .. } = &picture.state;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            picture
                .target
                .as_ref()
                .unwrap()
                .picture
                .texture()
                .as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        [data[0], data[1], data[2]]
    }

    #[tokio::test]
    async fn converts_bt709_colours() {
        let Some(state) = render_state().await else {
            eprintln!("no graphics card: skipped");
            return;
        };
        let mut picture = YuvPicture::new(state);
        // BT.709 limited-range codes of pure colours.
        for (yuv, rgb) in [
            ([16, 128, 128], [0, 0, 0]),
            ([235, 128, 128], [255, 255, 255]),
            ([63, 102, 240], [255, 0, 0]),
            ([173, 42, 26], [0, 255, 0]),
            ([32, 240, 118], [0, 0, 255]),
        ] {
            picture.upload(&YuvFrame::solid([64, 36], yuv));
            let shown = first_pixel(&picture);
            let close = shown.iter().zip(rgb).all(|(a, b)| a.abs_diff(b) <= 3);
            assert!(close, "{yuv:?} became {shown:?}, expected {rgb:?}");
        }
    }
}
