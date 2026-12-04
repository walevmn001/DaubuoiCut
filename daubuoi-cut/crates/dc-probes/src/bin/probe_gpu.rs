//! Probe GPU Rendering (T919): khởi tạo wgpu, liệt kê adapter, tạo device,
//! render một frame (clear màu) ra texture rồi đọc lại pixel để kiểm chứng.
//!
//! Sandbox CI **không có GPU / driver hiển thị**. Khi không tìm thấy adapter,
//! probe báo cáo trung thực `NO_ADAPTER` (exit code 3) thay vì giả lập kết quả.

#[cfg(feature = "gpu")]
fn main() {
    use wgpu::util::DeviceExt;

    println!("== Probe GPU (wgpu) ==");
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    let adapters = instance.enumerate_adapters(wgpu::Backends::all());
    println!("adapter count: {}", adapters.len());
    for (i, a) in adapters.iter().enumerate() {
        let info = a.get_info();
        println!(
            "  #{i}: {:?} '{}' driver='{}' backend={:?} device_type={:?}",
            info.backend, info.name, info.driver, info.backend, info.device_type
        );
    }

    let adapter = match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    })) {
        Some(a) => a,
        None => {
            println!("RESULT: NO_ADAPTER — sandbox không có GPU/driver (monitorless headless).");
            println!("  → Việc render thật cần chạy trên máy tham chiếu Windows có GPU (xem báo cáo).");
            std::process::exit(3);
        }
    };

    let (device, queue) = match pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("probe-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
            memory_hints: wgpu::MemoryHints::default(),
        },
        None,
    )) {
        Ok(dq) => dq,
        Err(e) => {
            println!("RESULT: DEVICE_ERROR — {e}");
            std::process::exit(3);
        }
    };

    // Tạo texture 4x4 và clear thành xanh lá.
    let size = 4u32;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("probe-target"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("probe-encoder"),
    });
    {
        let _rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 1.0,
                        b: 0.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
    }

    // Readback: copy texture → buffer (căn hàng 256 byte).
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let unpadded = size * 4;
    let padded = unpadded.div_ceil(align) * align;
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("readback"),
        contents: &vec![0u8; (padded * size) as usize],
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(size),
            },
        },
        wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));

    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::Maintain::Wait);
    let data = slice.get_mapped_range();
    let px = [data[0], data[1], data[2], data[3]];
    println!("pixel(0,0) = {:?} (kỳ vọng [0,255,0,255])", px);
    let ok = px == [0, 255, 0, 255];
    println!("RESULT: {}", if ok { "PASS" } else { "FAIL" });
    if !ok {
        std::process::exit(1);
    }
}

#[cfg(not(feature = "gpu"))]
fn main() {
    println!("probe_gpu yêu cầu feature `gpu`: cargo run -p dc-probes --features gpu --bin probe_gpu");
    std::process::exit(2);
}
