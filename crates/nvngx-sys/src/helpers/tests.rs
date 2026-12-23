//! Test the helper protocol without requiring a GPU or initializing NGX.
use super::*;
use ash::vk::Handle;
use std::{
    collections::HashMap,
    ffi::{CStr, c_char, c_void},
    ptr::null_mut,
};

#[derive(Debug, PartialEq)]
enum Value {
    Uint(u32),
    Int(i32),
    Float(f32),
    Pointer(*mut c_void),
}

struct Parameters {
    values: HashMap<Vec<u8>, Value>,
    dispatch: Option<(VkDevice, VkCommandBuffer, NVSDK_NGX_Feature)>,
    evaluated: Option<(VkCommandBuffer, *const NVSDK_NGX_Handle)>,
    result: NVSDK_NGX_Result,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            values: HashMap::new(),
            dispatch: None,
            evaluated: None,
            result: NVSDK_NGX_Result_Success,
        }
    }
}
impl Parameters {
    fn ptr(&mut self) -> *mut NVSDK_NGX_Parameter {
        (self as *mut Self).cast()
    }
    fn get(&self, name: &[u8]) -> Option<&Value> {
        self.values.get(&name[..name.len() - 1])
    }
}

macro_rules! setter {
    ($fn:ident, $ty:ty, $variant:ident) => {
        pub(super) unsafe fn $fn(
            params: *mut NVSDK_NGX_Parameter,
            name: *const c_char,
            value: $ty,
        ) {
            // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
            unsafe {
                (*params.cast::<Parameters>()).values.insert(
                    CStr::from_ptr(name).to_bytes().to_vec(),
                    Value::$variant(value),
                );
            }
        }
    };
}
setter!(NVSDK_NGX_Parameter_SetUI, u32, Uint);
setter!(NVSDK_NGX_Parameter_SetI, i32, Int);
setter!(NVSDK_NGX_Parameter_SetF, f32, Float);
setter!(NVSDK_NGX_Parameter_SetVoidPointer, *mut c_void, Pointer);

macro_rules! getter {
    ($fn:ident, $ty:ty, $variant:ident) => {
        pub(super) unsafe fn $fn(
            params: *mut NVSDK_NGX_Parameter,
            name: *const c_char,
            out: *mut $ty,
        ) -> NVSDK_NGX_Result {
            // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
            unsafe {
                match (*params.cast::<Parameters>())
                    .values
                    .get(CStr::from_ptr(name).to_bytes())
                {
                    Some(Value::$variant(value)) => {
                        *out = *value;
                        NVSDK_NGX_Result_Success
                    }
                    _ => NVSDK_NGX_Result_FAIL_UnsupportedParameter,
                }
            }
        }
    };
}
getter!(NVSDK_NGX_Parameter_GetUI, u32, Uint);
getter!(NVSDK_NGX_Parameter_GetF, f32, Float);
getter!(NVSDK_NGX_Parameter_GetVoidPointer, *mut c_void, Pointer);

pub(super) unsafe fn NVSDK_NGX_VULKAN_CreateFeature1(
    device: VkDevice,
    cmd: VkCommandBuffer,
    feature: NVSDK_NGX_Feature,
    params: *mut NVSDK_NGX_Parameter,
    _: *mut *mut NVSDK_NGX_Handle,
) -> NVSDK_NGX_Result {
    // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
    unsafe {
        let params = &mut *params.cast::<Parameters>();
        params.dispatch = Some((device, cmd, feature));
        params.result
    }
}
pub(super) unsafe fn NVSDK_NGX_VULKAN_CreateFeature(
    cmd: VkCommandBuffer,
    feature: NVSDK_NGX_Feature,
    params: *mut NVSDK_NGX_Parameter,
    handle: *mut *mut NVSDK_NGX_Handle,
) -> NVSDK_NGX_Result {
    // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
    unsafe { NVSDK_NGX_VULKAN_CreateFeature1(VkDevice::null(), cmd, feature, params, handle) }
}
pub(super) unsafe fn NVSDK_NGX_VULKAN_EvaluateFeature_C(
    cmd: VkCommandBuffer,
    handle: *const NVSDK_NGX_Handle,
    params: *const NVSDK_NGX_Parameter,
    callback: PFN_NVSDK_NGX_ProgressCallback_C,
) -> NVSDK_NGX_Result {
    // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
    unsafe {
        assert!(callback.is_none());
        let params = &mut *params.cast_mut().cast::<Parameters>();
        params.evaluated = Some((cmd, handle));
        params.result
    }
}

#[test]
fn image_resource_preserves_descriptor_and_access() {
    let range = VkImageSubresourceRange::default()
        .base_mip_level(2)
        .level_count(3)
        .base_array_layer(4)
        .layer_count(5);
    let resource = HELPERS_NVSDK_NGX_Create_ImageView_Resource_VK(
        VkImageView::from_raw(11),
        VkImage::from_raw(12),
        range,
        VkFormat::R16G16B16A16_SFLOAT,
        1920,
        1080,
        true,
    );
    assert!(unsafe { is_image_view(&resource) });
    assert!(resource.ReadWrite);
    let image = resource.image_view_info().expect("an image view");
    assert_eq!(image.ImageView, VkImageView::from_raw(11));
    assert_eq!(image.Image, VkImage::from_raw(12));
    assert_eq!(image.SubresourceRange.base_mip_level, 2);
    assert_eq!(image.SubresourceRange.level_count, 3);
    assert_eq!(image.SubresourceRange.base_array_layer, 4);
    assert_eq!(image.SubresourceRange.layer_count, 5);
    assert!(image.Format == VkFormat::R16G16B16A16_SFLOAT);
    assert_eq!((image.Width, image.Height), (1920, 1080));
}

#[test]
fn create_routes_device_and_preserves_errors() {
    for device in [VkDevice::null(), VkDevice::from_raw(17)] {
        let mut params = Parameters::default();
        params.result = NVSDK_NGX_Result_FAIL_OutOfGPUMemory;
        let mut create = NVSDK_NGX_DLSS_Create_Params::default();
        create.Feature.InWidth = 1280;
        create.Feature.InTargetWidth = 1920;
        create.InFeatureCreateFlags = 5;
        create.InEnableOutputSubrects = true;
        let cmd = VkCommandBuffer::from_raw(18);
        let result = unsafe {
            HELPERS_NGX_VULKAN_CREATE_DLSS_EXT1(
                device,
                cmd,
                2,
                4,
                &mut null_mut(),
                params.ptr(),
                &mut create,
            )
        };
        assert_eq!(result, NVSDK_NGX_Result_FAIL_OutOfGPUMemory);
        assert_eq!(
            params.dispatch,
            Some((
                device,
                cmd,
                NVSDK_NGX_Feature::NVSDK_NGX_Feature_SuperSampling
            ))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_Width),
            Some(&Value::Uint(1280))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_OutWidth),
            Some(&Value::Uint(1920))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_CreationNodeMask),
            Some(&Value::Uint(2))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_VisibilityNodeMask),
            Some(&Value::Uint(4))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_DLSS_Feature_Create_Flags),
            Some(&Value::Int(5))
        );
        assert_eq!(
            params.get(NVSDK_NGX_Parameter_DLSS_Enable_Output_Subrects),
            Some(&Value::Int(1))
        );
    }
}

#[test]
fn ray_reconstruction_sets_denoising_mode() {
    let mut params = Parameters::default();
    let mut create = NVSDK_NGX_DLSSD_Create_Params::default();
    unsafe {
        HELPERS_NGX_VULKAN_CREATE_DLSSD_EXT1(
            VkDevice::null(),
            VkCommandBuffer::null(),
            1,
            1,
            &mut null_mut(),
            params.ptr(),
            &mut create,
        );
    }
    assert_eq!(
        params.dispatch.unwrap().2,
        NVSDK_NGX_Feature::NVSDK_NGX_Feature_RayReconstruction
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Denoise_Mode),
        Some(&Value::Int(
            NVSDK_NGX_DLSS_Denoise_Mode::NVSDK_NGX_DLSS_Denoise_Mode_DLUnified as i32
        ))
    );
}

#[test]
fn frame_generation_uses_feature_specific_dimensions() {
    let mut params = Parameters::default();
    let mut create = NVSDK_NGX_DLSSG_Create_Params {
        Width: 1920,
        Height: 1080,
        NativeBackbufferFormat: 97,
        RenderWidth: 1280,
        RenderHeight: 720,
        DynamicResolutionScaling: true,
    };
    unsafe {
        HELPERS_NGX_VULKAN_CREATE_DLSSG(
            VkCommandBuffer::null(),
            1,
            1,
            &mut null_mut(),
            params.ptr(),
            &mut create,
        );
    }
    assert_eq!(
        params.dispatch.unwrap().2,
        NVSDK_NGX_Feature::NVSDK_NGX_Feature_FrameGeneration
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_Width),
        Some(&Value::Uint(1920))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_Height),
        Some(&Value::Uint(1080))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_BackbufferFormat),
        Some(&Value::Uint(97))
    );
    assert!(params.get(NVSDK_NGX_Parameter_Width).is_none());
    assert!(params.get(NVSDK_NGX_Parameter_Height).is_none());
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_InternalWidth),
        Some(&Value::Uint(1280))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_InternalHeight),
        Some(&Value::Uint(720))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_DynamicResolution),
        Some(&Value::Uint(1))
    );
    // Reusing the map must also clear a previously enabled dynamic-resolution flag.
    create.DynamicResolutionScaling = false;
    unsafe {
        HELPERS_NGX_VULKAN_CREATE_DLSSG(
            VkCommandBuffer::null(),
            1,
            1,
            &mut null_mut(),
            params.ptr(),
            &mut create,
        );
    }
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_DynamicResolution),
        Some(&Value::Uint(0))
    );
}

#[test]
fn evaluation_applies_defaults_and_forwards_resources() {
    let mut params = Parameters::default();
    params.result = NVSDK_NGX_Result_FAIL_PlatformError;
    let mut image = NVSDK_NGX_Resource_VK::default();
    let mut eval = NVSDK_NGX_VK_DLSS_Eval_Params::default();
    eval.Feature.pInColor = &mut image;
    eval.InMVScaleY = -2.0;
    eval.InExposureScale = 3.0;
    eval.InColorSubrectBase.X = 21;
    eval.InRenderSubrectDimensions = NVSDK_NGX_Dimensions {
        Width: 1280,
        Height: 720,
    };
    let cmd = VkCommandBuffer::from_raw(23);
    let result =
        unsafe { HELPERS_NGX_VULKAN_EVALUATE_DLSS_EXT(cmd, null_mut(), params.ptr(), &mut eval) };
    assert_eq!(result, NVSDK_NGX_Result_FAIL_PlatformError);
    assert_eq!(params.evaluated, Some((cmd, std::ptr::null())));
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Width),
        Some(&Value::Uint(1280))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Height),
        Some(&Value::Uint(720))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_Color),
        Some(&Value::Pointer(
            (&mut image as *mut NVSDK_NGX_Resource_VK).cast()
        ))
    );
    for name in [
        NVSDK_NGX_Parameter_MV_Scale_X.as_slice(),
        NVSDK_NGX_Parameter_DLSS_Pre_Exposure.as_slice(),
    ] {
        assert_eq!(params.get(name), Some(&Value::Float(1.0)));
    }
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_MV_Scale_Y),
        Some(&Value::Float(-2.0))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Exposure_Scale),
        Some(&Value::Float(3.0))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Input_Color_Subrect_Base_X),
        Some(&Value::Uint(21))
    );
}

#[test]
fn invalid_images_are_rejected_before_mutating_parameters() {
    let mut params = Parameters::default();
    let mut buffer = NVSDK_NGX_Resource_VK {
        Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER,
        ..Default::default()
    };
    // One raw pointer for both fields: a second `&mut buffer` would invalidate
    // the first pointer before the helpers read it.
    let buffer_pointer = &raw mut buffer;
    let mut ss = NVSDK_NGX_VK_DLSS_Eval_Params::default();
    ss.GBufferSurface.pInAttrib[15] = buffer_pointer;
    let mut rr = NVSDK_NGX_VK_DLSSD_Eval_Params::default();
    rr.pInResponsivityMask = buffer_pointer;
    unsafe {
        assert_eq!(
            HELPERS_NGX_VULKAN_EVALUATE_DLSS_EXT(
                VkCommandBuffer::null(),
                null_mut(),
                params.ptr(),
                &mut ss
            ),
            NVSDK_NGX_Result_FAIL_InvalidParameter
        );
        assert_eq!(
            HELPERS_NGX_VULKAN_EVALUATE_DLSSD_EXT(
                VkCommandBuffer::null(),
                null_mut(),
                params.ptr(),
                &mut rr
            ),
            NVSDK_NGX_Result_FAIL_InvalidParameter
        );
    }
    assert!(params.values.is_empty());
    assert!(params.evaluated.is_none());
}

#[test]
fn ray_reconstruction_passes_matrices_and_transparency_resources() {
    let mut params = Parameters::default();
    let mut matrix = [0.0f32; 16];
    let mut image = NVSDK_NGX_Resource_VK::default();
    // One raw pointer for both fields, as in
    // `invalid_images_are_rejected_before_mutating_parameters`.
    let image_pointer = &raw mut image;
    let mut eval = NVSDK_NGX_VK_DLSSD_Eval_Params::default();
    eval.pInWorldToViewMatrix = matrix.as_mut_ptr();
    eval.pInTransparencyLayer = image_pointer;
    eval.InTransparencyLayerSubrectBase.X = 7;
    eval.InRenderSubrectDimensions = NVSDK_NGX_Dimensions {
        Width: 1280,
        Height: 720,
    };
    eval.pInResponsivityMask = image_pointer;
    eval.InResponsivityMaskSubrectBase.Y = 9;
    unsafe {
        HELPERS_NGX_VULKAN_EVALUATE_DLSSD_EXT(
            VkCommandBuffer::null(),
            null_mut(),
            params.ptr(),
            &mut eval,
        );
    }
    assert!(params.evaluated.is_some());
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Width),
        Some(&Value::Uint(1280))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Height),
        Some(&Value::Uint(720))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSSD_ResponsivityMask),
        Some(&Value::Pointer(
            (&mut image as *mut NVSDK_NGX_Resource_VK).cast()
        ))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSSD_ResponsivityMask_Subrect_Base_Y),
        Some(&Value::Uint(9))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_WORLD_TO_VIEW_MATRIX),
        Some(&Value::Pointer(matrix.as_mut_ptr().cast()))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_TransparencyLayer),
        Some(&Value::Pointer(
            (&mut image as *mut NVSDK_NGX_Resource_VK).cast()
        ))
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_DLSS_TransparencyLayer_Subrect_Base_X),
        Some(&Value::Uint(7))
    );
}

#[test]
fn frame_generation_optional_parameters_preserve_matrix_storage() {
    let mut params = Parameters::default();
    let mut eval = NVSDK_NGX_VK_DLSSG_Eval_Params::default();
    unsafe {
        HELPERS_NGX_VULKAN_EVALUATE_DLSSG(
            VkCommandBuffer::null(),
            null_mut(),
            params.ptr(),
            &mut eval,
            null_mut(),
        );
    }
    assert!(
        params
            .get(NVSDK_NGX_DLSSG_Parameter_MultiFrameCount)
            .is_none()
    );
    let mut opt = NVSDK_NGX_DLSSG_Opt_Eval_Params::default();
    opt.multiFrameCount = 3;
    opt.multiFrameIndex = 2;
    opt.depthInverted = true;
    opt.uiAlphaSubrectBase.X = 3;
    opt.outputInterpSubrectSize.Width = 1920;
    opt.outputRealSubrectSize.Height = 1080;
    unsafe {
        HELPERS_NGX_VULKAN_EVALUATE_DLSSG(
            VkCommandBuffer::null(),
            null_mut(),
            params.ptr(),
            &mut eval,
            &mut opt,
        );
    }
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_UIAlphaSubrectBaseX),
        Some(&Value::Uint(3))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_OutputInterpolatedSubrectWidth),
        Some(&Value::Uint(1920))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_OutputRealSubrectHeight),
        Some(&Value::Uint(1080))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_MultiFrameCount),
        Some(&Value::Uint(3))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_MultiFrameIndex),
        Some(&Value::Uint(2))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_DepthInverted),
        Some(&Value::Uint(1))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_MinRelativeLinearDepthObjectSeparation),
        Some(&Value::Float(40.0))
    );
    assert_eq!(
        params.get(NVSDK_NGX_DLSSG_Parameter_CameraViewToClip),
        Some(&Value::Pointer(opt.cameraViewToClip.as_mut_ptr().cast()))
    );
}

unsafe extern "C" fn optimal_callback(params: *mut NVSDK_NGX_Parameter) -> NVSDK_NGX_Result {
    // SAFETY: Tests pass pointers to live Parameters storage and valid output values.
    unsafe {
        NVSDK_NGX_Parameter_SetUI(params, NVSDK_NGX_Parameter_OutWidth.as_ptr().cast(), 1280);
        NVSDK_NGX_Parameter_SetUI(params, NVSDK_NGX_Parameter_OutHeight.as_ptr().cast(), 720);
        NVSDK_NGX_Parameter_SetF(params, NVSDK_NGX_Parameter_Sharpness.as_ptr().cast(), 0.25);
        (*params.cast::<Parameters>()).result
    }
}
fn optimal(params: &mut Parameters) -> (NVSDK_NGX_Result, [u32; 6], f32) {
    let mut out = [0; 6];
    let mut sharpness = 0.0;
    let result = unsafe {
        HELPERS_NGX_DLSS_GET_OPTIMAL_SETTINGS(
            params.ptr(),
            1920,
            1080,
            NVSDK_NGX_PerfQuality_Value::NVSDK_NGX_PerfQuality_Value_MaxQuality,
            &mut out[0],
            &mut out[1],
            &mut out[2],
            &mut out[3],
            &mut out[4],
            &mut out[5],
            &mut sharpness,
        )
    };
    (result, out, sharpness)
}
#[test]
fn optimal_settings_handles_missing_callback_errors_and_legacy_bounds() {
    let mut params = Parameters::default();
    assert_eq!(optimal(&mut params).0, NVSDK_NGX_Result_FAIL_OutOfDate);
    unsafe {
        NVSDK_NGX_Parameter_SetVoidPointer(
            params.ptr(),
            NVSDK_NGX_Parameter_DLSSOptimalSettingsCallback
                .as_ptr()
                .cast(),
            optimal_callback as *mut c_void,
        );
    }
    assert_eq!(
        optimal(&mut params),
        (
            NVSDK_NGX_Result_Success,
            [1280, 720, 1280, 720, 1280, 720],
            0.25
        )
    );
    assert_eq!(
        params.get(NVSDK_NGX_Parameter_RTXValue),
        Some(&Value::Int(0))
    );
    unsafe {
        NVSDK_NGX_Parameter_SetUI(
            params.ptr(),
            NVSDK_NGX_Parameter_DLSS_Get_Dynamic_Max_Render_Width
                .as_ptr()
                .cast(),
            1920,
        );
    }
    assert_eq!(optimal(&mut params).1, [1280, 720, 1920, 720, 1280, 720]);
    params.result = NVSDK_NGX_Result_FAIL_OutOfDate;
    assert_eq!(
        optimal(&mut params),
        (NVSDK_NGX_Result_FAIL_OutOfDate, [0; 6], 0.0)
    );
}
