//! Construct and read resource unions without a GPU; run under Miri to check
//! every access stays inside the union's bytes.
use super::*;
use ash::vk::{Buffer, Format, Handle, Image, ImageSubresourceRange, ImageView};

fn image_view_info() -> NVSDK_NGX_ImageViewInfo_VK {
    NVSDK_NGX_ImageViewInfo_VK {
        ImageView: ImageView::from_raw(21),
        Image: Image::from_raw(22),
        SubresourceRange: ImageSubresourceRange::default()
            .base_mip_level(1)
            .level_count(2)
            .base_array_layer(3)
            .layer_count(4),
        Format: Format::R8G8B8A8_UNORM,
        Width: 640,
        Height: 360,
    }
}

fn image_view_resource() -> NVSDK_NGX_Resource_VK {
    NVSDK_NGX_Resource_VK {
        Resource: NVSDK_NGX_Resource_VK__bindgen_ty_1::from_image_view_info(image_view_info()),
        Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW,
        ReadWrite: false,
    }
}

fn buffer_resource() -> NVSDK_NGX_Resource_VK {
    NVSDK_NGX_Resource_VK {
        Resource: NVSDK_NGX_Resource_VK__bindgen_ty_1::from_buffer_info(NVSDK_NGX_BufferInfo_VK {
            Buffer: Buffer::from_raw(0x5678),
            SizeInBytes: 4096,
        }),
        Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER,
        ReadWrite: true,
    }
}

#[test]
fn an_image_view_resource_reads_back_every_field_it_was_built_with() {
    let resource = image_view_resource();
    let image = resource
        .image_view_info()
        .expect("an image view resource has its info");
    assert_eq!(image.ImageView, ImageView::from_raw(21));
    assert_eq!(image.Image, Image::from_raw(22));
    assert_eq!(image.SubresourceRange.base_mip_level, 1);
    assert_eq!(image.SubresourceRange.level_count, 2);
    assert_eq!(image.SubresourceRange.base_array_layer, 3);
    assert_eq!(image.SubresourceRange.layer_count, 4);
    assert!(image.Format == Format::R8G8B8A8_UNORM);
    assert_eq!(image.Width, 640);
    assert_eq!(image.Height, 360);
}

#[test]
fn a_buffer_resource_reads_back_its_handle_and_size() {
    let resource = buffer_resource();
    let buffer = resource
        .buffer_info()
        .expect("a buffer resource has its info");
    assert_eq!(buffer.Buffer, Buffer::from_raw(0x5678));
    assert_eq!(buffer.SizeInBytes, 4096);
}

#[test]
fn a_buffer_resource_has_no_image_view_info() {
    assert!(buffer_resource().image_view_info().is_none());
}

#[test]
fn an_image_view_resource_has_no_buffer_info() {
    assert!(image_view_resource().buffer_info().is_none());
}
