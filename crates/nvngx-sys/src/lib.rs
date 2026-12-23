//! `nvngx-sys` provides low-level "sys" bindings to the NVIDIA NGX library.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::all)]

use ash::vk::{
    Buffer as VkBuffer, CommandBuffer as VkCommandBuffer, Device as VkDevice,
    ExtensionProperties as VkExtensionProperties, Format as VkFormat, Image as VkImage,
    ImageSubresourceRange as VkImageSubresourceRange, ImageView as VkImageView,
    Instance as VkInstance, PFN_vkGetDeviceProcAddr, PFN_vkGetInstanceProcAddr,
    PhysicalDevice as VkPhysicalDevice,
};

include!("bindings.rs");

/// Platform ABI type used by NGX for wide strings (UTF-16 on Windows,
/// UTF-32 on Linux).
#[cfg(target_os = "windows")]
pub type wchar_t = u16;
#[cfg(not(target_os = "windows"))]
pub type wchar_t = u32;

mod helpers;
pub use helpers::*;

mod resource_vk;

pub mod error;
pub use error::*;

/// Defaults specified by the NGX SDK, including its nonzero optional values.
impl Default for NVSDK_NGX_DLSSG_Opt_Eval_Params {
    fn default() -> Self {
        Self {
            multiFrameCount: 1,
            multiFrameIndex: 1,
            minRelativeLinearDepthObjectSeparation: 40.0f32,
            ..unsafe { ::std::mem::zeroed() }
        }
    }
}
