use ash::vk;

/// Serialize NGX evaluations and make earlier writes available to the next call.
/// A global dependency also covers NGX's internal resources, which our image
/// tracker cannot enumerate. Image layout transitions remain the caller's job.
pub fn before_ngx(dev: &ash::Device, cb: vk::CommandBuffer) {
    let barrier = vk::MemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE);
    unsafe {
        dev.cmd_pipeline_barrier2(
            cb,
            &vk::DependencyInfo::default().memory_barriers(std::slice::from_ref(&barrier)),
        );
    }
}

pub fn default_subresource_range() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: vk::REMAINING_MIP_LEVELS,
        base_array_layer: 0,
        layer_count: vk::REMAINING_ARRAY_LAYERS,
    }
}

pub fn clear_color_image(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    color: [f32; 4],
) {
    let clear = vk::ClearColorValue { float32: color };
    unsafe {
        dev.cmd_clear_color_image(
            cb,
            image,
            vk::ImageLayout::GENERAL,
            &clear,
            std::slice::from_ref(&default_subresource_range()),
        );
    }
}

pub fn copy_buffer_to_image(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    buffer: vk::Buffer,
    image: vk::Image,
    width: u32,
    height: u32,
) {
    copy_buffer_to_image_with_offset(dev, cb, buffer, image, [0, 0], [width, height]);
}

pub fn copy_buffer_to_image_with_offset(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    buffer: vk::Buffer,
    image: vk::Image,
    image_offset: [i32; 2],
    image_extent: [u32; 2],
) {
    let region = vk::BufferImageCopy::default()
        .buffer_offset(0)
        .buffer_row_length(0)
        .buffer_image_height(0)
        .image_subresource(
            vk::ImageSubresourceLayers::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .mip_level(0)
                .base_array_layer(0)
                .layer_count(1),
        )
        .image_offset(vk::Offset3D {
            x: image_offset[0],
            y: image_offset[1],
            z: 0,
        })
        .image_extent(vk::Extent3D {
            width: image_extent[0],
            height: image_extent[1],
            depth: 1,
        });
    unsafe {
        dev.cmd_copy_buffer_to_image(
            cb,
            buffer,
            image,
            vk::ImageLayout::GENERAL,
            std::slice::from_ref(&region),
        );
    }
}

pub fn copy_image_to_buffer(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    buffer: vk::Buffer,
    width: u32,
    height: u32,
) {
    let region = vk::BufferImageCopy::default()
        .buffer_offset(0)
        .buffer_row_length(0)
        .buffer_image_height(0)
        .image_subresource(
            vk::ImageSubresourceLayers::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .mip_level(0)
                .base_array_layer(0)
                .layer_count(1),
        )
        .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
        .image_extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        });
    unsafe {
        dev.cmd_copy_image_to_buffer(
            cb,
            image,
            vk::ImageLayout::GENERAL,
            buffer,
            std::slice::from_ref(&region),
        );
    }
}
