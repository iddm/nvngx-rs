//! Rust implementations of the NGX Vulkan SDK helpers.
//!
//! Parameter names and behavior follow DLSS 310.9.16.

use crate::*;
use NVSDK_NGX_Result::*;

// Match the SDK's zero-as-default convention (negative values and NaNs pass through).
fn nonzero_or_one(value: f32) -> f32 {
    if value == 0.0 { 1.0 } else { value }
}

macro_rules! set {
    ($params:expr, $kind:ident, $($name:ident => $value:expr),* $(,)?) => {
        $(set!(@one $params, $kind, $name, $value);)*
    };
    (@one $params:expr, UI, $name:ident, $value:expr) => {
        NVSDK_NGX_Parameter_SetUI($params, $name.as_ptr().cast(), $value as u32)
    };
    (@one $params:expr, I, $name:ident, $value:expr) => {
        NVSDK_NGX_Parameter_SetI($params, $name.as_ptr().cast(), $value as i32)
    };
    (@one $params:expr, F, $name:ident, $value:expr) => {
        NVSDK_NGX_Parameter_SetF($params, $name.as_ptr().cast(), $value)
    };
    (@one $params:expr, VoidPointer, $name:ident, $value:expr) => {
        NVSDK_NGX_Parameter_SetVoidPointer($params, $name.as_ptr().cast(), $value.cast())
    };
}

unsafe fn is_image_view(resource: *const NVSDK_NGX_Resource_VK) -> bool {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        resource.is_null()
            || (*resource).Type
                == NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_CREATE_DLSS_EXT1(
    InDevice: VkDevice,
    InCmdList: VkCommandBuffer,
    InCreationNodeMask: u32,
    InVisibilityNodeMask: u32,
    ppOutHandle: *mut *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssCreateParams: *mut NVSDK_NGX_DLSS_Create_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssCreateParams;
        set!(pInParams, UI, NVSDK_NGX_Parameter_CreationNodeMask => InCreationNodeMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_VisibilityNodeMask => InVisibilityNodeMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_Width => p.Feature.InWidth);
        set!(pInParams, UI, NVSDK_NGX_Parameter_Height => p.Feature.InHeight);
        set!(pInParams, UI, NVSDK_NGX_Parameter_OutWidth => p.Feature.InTargetWidth);
        set!(pInParams, UI, NVSDK_NGX_Parameter_OutHeight => p.Feature.InTargetHeight);
        set!(pInParams, I, NVSDK_NGX_Parameter_PerfQualityValue => p.Feature.InPerfQualityValue);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Feature_Create_Flags => p.InFeatureCreateFlags);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Enable_Output_Subrects => p.InEnableOutputSubrects);
        if InDevice != VkDevice::null() {
            NVSDK_NGX_VULKAN_CreateFeature1(
                InDevice,
                InCmdList,
                NVSDK_NGX_Feature::NVSDK_NGX_Feature_SuperSampling,
                pInParams,
                ppOutHandle,
            )
        } else {
            NVSDK_NGX_VULKAN_CreateFeature(
                InCmdList,
                NVSDK_NGX_Feature::NVSDK_NGX_Feature_SuperSampling,
                pInParams,
                ppOutHandle,
            )
        }
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_EVALUATE_DLSS_EXT(
    InCmdList: VkCommandBuffer,
    pInHandle: *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssEvalParams: *mut NVSDK_NGX_VK_DLSS_Eval_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssEvalParams;
        if ![
            p.Feature.pInColor,
            p.pInMotionVectors,
            p.Feature.pInOutput,
            p.pInDepth,
            p.pInTransparencyMask,
            p.pInExposureTexture,
            p.pInBiasCurrentColorMask,
            p.pInMotionVectors3D,
            p.pInIsParticleMask,
            p.pInAnimatedTextureMask,
            p.pInDepthHighRes,
            p.pInPositionViewSpace,
            p.pInRayTracingHitDistance,
            p.pInMotionVectorsReflections,
        ]
        .into_iter()
        .all(|resource| is_image_view(resource))
            || !p
                .GBufferSurface
                .pInAttrib
                .into_iter()
                .all(|resource| is_image_view(resource))
        {
            return NVSDK_NGX_Result_FAIL_InvalidParameter;
        }
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Color => p.Feature.pInColor);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Output => p.Feature.pInOutput);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Depth => p.pInDepth);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_MotionVectors => p.pInMotionVectors);
        set!(pInParams, F, NVSDK_NGX_Parameter_Jitter_Offset_X => p.InJitterOffsetX);
        set!(pInParams, F, NVSDK_NGX_Parameter_Jitter_Offset_Y => p.InJitterOffsetY);
        set!(pInParams, F, NVSDK_NGX_Parameter_Sharpness => p.Feature.InSharpness);
        set!(pInParams, I, NVSDK_NGX_Parameter_Reset => p.InReset);
        set!(pInParams, F, NVSDK_NGX_Parameter_MV_Scale_X => nonzero_or_one(p.InMVScaleX));
        set!(pInParams, F, NVSDK_NGX_Parameter_MV_Scale_Y => nonzero_or_one(p.InMVScaleY));
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_TransparencyMask => p.pInTransparencyMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_ExposureTexture => p.pInExposureTexture);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_Mask => p.pInBiasCurrentColorMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Albedo => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_ALBEDO as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Roughness => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_ROUGHNESS as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Metallic => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_METALLIC as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Specular => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SPECULAR as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Subsurface => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SUBSURFACE as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Normals => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_NORMALS as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_ShadingModelId => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SHADINGMODELID as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_MaterialId => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_MATERIALID as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_8 => p.GBufferSurface.pInAttrib[8]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_9 => p.GBufferSurface.pInAttrib[9]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_10 => p.GBufferSurface.pInAttrib[10]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_11 => p.GBufferSurface.pInAttrib[11]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_12 => p.GBufferSurface.pInAttrib[12]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_13 => p.GBufferSurface.pInAttrib[13]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_14 => p.GBufferSurface.pInAttrib[14]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_15 => p.GBufferSurface.pInAttrib[15]);
        set!(pInParams, UI, NVSDK_NGX_Parameter_TonemapperType => p.InToneMapperType);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_MotionVectors3D => p.pInMotionVectors3D);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_IsParticleMask => p.pInIsParticleMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_AnimatedTextureMask => p.pInAnimatedTextureMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DepthHighRes => p.pInDepthHighRes);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Position_ViewSpace => p.pInPositionViewSpace);
        set!(pInParams, F, NVSDK_NGX_Parameter_FrameTimeDeltaInMsec => p.InFrameTimeDeltaInMsec);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_RayTracingHitDistance => p.pInRayTracingHitDistance);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_MotionVectorsReflection => p.pInMotionVectorsReflections);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Color_Subrect_Base_X => p.InColorSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Color_Subrect_Base_Y => p.InColorSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Depth_Subrect_Base_X => p.InDepthSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Depth_Subrect_Base_Y => p.InDepthSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_MV_SubrectBase_X => p.InMVSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_MV_SubrectBase_Y => p.InMVSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Translucency_SubrectBase_X => p.InTranslucencySubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Translucency_SubrectBase_Y => p.InTranslucencySubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_SubrectBase_X => p.InBiasCurrentColorSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_SubrectBase_Y => p.InBiasCurrentColorSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Output_Subrect_Base_X => p.InOutputSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Output_Subrect_Base_Y => p.InOutputSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Width => p.InRenderSubrectDimensions.Width);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Height => p.InRenderSubrectDimensions.Height);
        set!(pInParams, F, NVSDK_NGX_Parameter_DLSS_Pre_Exposure => nonzero_or_one(p.InPreExposure));
        set!(pInParams, F, NVSDK_NGX_Parameter_DLSS_Exposure_Scale => nonzero_or_one(p.InExposureScale));
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Indicator_Invert_X_Axis => p.InIndicatorInvertXAxis);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Indicator_Invert_Y_Axis => p.InIndicatorInvertYAxis);
        NVSDK_NGX_VULKAN_EvaluateFeature_C(InCmdList, pInHandle, pInParams, None)
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_CREATE_DLSSD_EXT1(
    InDevice: VkDevice,
    InCmdList: VkCommandBuffer,
    InCreationNodeMask: u32,
    InVisibilityNodeMask: u32,
    ppOutHandle: *mut *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssDCreateParams: *mut NVSDK_NGX_DLSSD_Create_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssDCreateParams;
        set!(pInParams, UI, NVSDK_NGX_Parameter_CreationNodeMask => InCreationNodeMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_VisibilityNodeMask => InVisibilityNodeMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_Width => p.InWidth);
        set!(pInParams, UI, NVSDK_NGX_Parameter_Height => p.InHeight);
        set!(pInParams, UI, NVSDK_NGX_Parameter_OutWidth => p.InTargetWidth);
        set!(pInParams, UI, NVSDK_NGX_Parameter_OutHeight => p.InTargetHeight);
        set!(pInParams, I, NVSDK_NGX_Parameter_PerfQualityValue => p.InPerfQualityValue);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Feature_Create_Flags => p.InFeatureCreateFlags);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Enable_Output_Subrects => p.InEnableOutputSubrects);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Denoise_Mode => NVSDK_NGX_DLSS_Denoise_Mode::NVSDK_NGX_DLSS_Denoise_Mode_DLUnified);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Roughness_Mode => p.InRoughnessMode);
        set!(pInParams, UI, NVSDK_NGX_Parameter_Use_HW_Depth => p.InUseHWDepth);
        if InDevice != VkDevice::null() {
            NVSDK_NGX_VULKAN_CreateFeature1(
                InDevice,
                InCmdList,
                NVSDK_NGX_Feature::NVSDK_NGX_Feature_RayReconstruction,
                pInParams,
                ppOutHandle,
            )
        } else {
            NVSDK_NGX_VULKAN_CreateFeature(
                InCmdList,
                NVSDK_NGX_Feature::NVSDK_NGX_Feature_RayReconstruction,
                pInParams,
                ppOutHandle,
            )
        }
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_EVALUATE_DLSSD_EXT(
    InCmdList: VkCommandBuffer,
    pInHandle: *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssDEvalParams: *mut NVSDK_NGX_VK_DLSSD_Eval_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssDEvalParams;
        if ![
            p.pInColor,
            p.pInAlpha,
            p.pInMotionVectors,
            p.pInOutput,
            p.pInOutputAlpha,
            p.pInDepth,
            p.pInDiffuseAlbedo,
            p.pInSpecularAlbedo,
            p.pInTransparencyMask,
            p.pInExposureTexture,
            p.pInBiasCurrentColorMask,
            p.pInMotionVectors3D,
            p.pInIsParticleMask,
            p.pInAnimatedTextureMask,
            p.pInDepthHighRes,
            p.pInPositionViewSpace,
            p.pInRayTracingHitDistance,
            p.pInMotionVectorsReflections,
            p.pInReflectedAlbedo,
            p.pInColorBeforeParticles,
            p.pInColorAfterParticles,
            p.pInColorBeforeTransparency,
            p.pInColorAfterTransparency,
            p.pInColorBeforeFog,
            p.pInColorAfterFog,
            p.pInScreenSpaceSubsurfaceScatteringGuide,
            p.pInColorBeforeScreenSpaceSubsurfaceScattering,
            p.pInColorAfterScreenSpaceSubsurfaceScattering,
            p.pInScreenSpaceRefractionGuide,
            p.pInColorBeforeScreenSpaceRefraction,
            p.pInColorAfterScreenSpaceRefraction,
            p.pInDepthOfFieldGuide,
            p.pInColorBeforeDepthOfField,
            p.pInColorAfterDepthOfField,
            p.pInDiffuseHitDistance,
            p.pInSpecularHitDistance,
            p.pInDiffuseRayDirection,
            p.pInSpecularRayDirection,
            p.pInDiffuseRayDirectionHitDistance,
            p.pInSpecularRayDirectionHitDistance,
            p.pInTransparencyLayer,
            p.pInTransparencyLayerOpacity,
            p.pInTransparencyLayerMvecs,
            p.pInDisocclusionMask,
            p.pInResponsivityMask,
        ]
        .into_iter()
        .all(|resource| is_image_view(resource))
            || !p
                .GBufferSurface
                .pInAttrib
                .into_iter()
                .all(|resource| is_image_view(resource))
        {
            return NVSDK_NGX_Result_FAIL_InvalidParameter;
        }
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Color => p.pInColor);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Output => p.pInOutput);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Depth => p.pInDepth);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_MotionVectors => p.pInMotionVectors);
        set!(pInParams, F, NVSDK_NGX_Parameter_Jitter_Offset_X => p.InJitterOffsetX);
        set!(pInParams, F, NVSDK_NGX_Parameter_Jitter_Offset_Y => p.InJitterOffsetY);
        set!(pInParams, I, NVSDK_NGX_Parameter_Reset => p.InReset);
        set!(pInParams, F, NVSDK_NGX_Parameter_MV_Scale_X => nonzero_or_one(p.InMVScaleX));
        set!(pInParams, F, NVSDK_NGX_Parameter_MV_Scale_Y => nonzero_or_one(p.InMVScaleY));
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_TransparencyMask => p.pInTransparencyMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_ExposureTexture => p.pInExposureTexture);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_Mask => p.pInBiasCurrentColorMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Albedo => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_ALBEDO as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Roughness => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_ROUGHNESS as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Metallic => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_METALLIC as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Specular => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SPECULAR as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Subsurface => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SUBSURFACE as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Normals => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_NORMALS as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_ShadingModelId => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_SHADINGMODELID as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_MaterialId => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_MATERIALID as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_8 => p.GBufferSurface.pInAttrib[8]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_9 => p.GBufferSurface.pInAttrib[9]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_SpecularMvec => p.pInMotionVectorsReflections);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_11 => p.GBufferSurface.pInAttrib[11]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_12 => p.GBufferSurface.pInAttrib[12]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_13 => p.GBufferSurface.pInAttrib[13]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_14 => p.GBufferSurface.pInAttrib[14]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Atrrib_15 => p.GBufferSurface.pInAttrib[15]);
        set!(pInParams, UI, NVSDK_NGX_Parameter_TonemapperType => p.InToneMapperType);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_MotionVectors3D => p.pInMotionVectors3D);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_IsParticleMask => p.pInIsParticleMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_AnimatedTextureMask => p.pInAnimatedTextureMask);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DepthHighRes => p.pInDepthHighRes);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_Position_ViewSpace => p.pInPositionViewSpace);
        set!(pInParams, F, NVSDK_NGX_Parameter_FrameTimeDeltaInMsec => p.InFrameTimeDeltaInMsec);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_RayTracingHitDistance => p.pInRayTracingHitDistance);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Color_Subrect_Base_X => p.InColorSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Color_Subrect_Base_Y => p.InColorSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Depth_Subrect_Base_X => p.InDepthSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Depth_Subrect_Base_Y => p.InDepthSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_MV_SubrectBase_X => p.InMVSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_MV_SubrectBase_Y => p.InMVSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Translucency_SubrectBase_X => p.InTranslucencySubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Translucency_SubrectBase_Y => p.InTranslucencySubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_SubrectBase_X => p.InBiasCurrentColorSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Bias_Current_Color_SubrectBase_Y => p.InBiasCurrentColorSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Output_Subrect_Base_X => p.InOutputSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Output_Subrect_Base_Y => p.InOutputSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Width => p.InRenderSubrectDimensions.Width);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Render_Subrect_Dimensions_Height => p.InRenderSubrectDimensions.Height);
        set!(pInParams, F, NVSDK_NGX_Parameter_DLSS_Pre_Exposure => nonzero_or_one(p.InPreExposure));
        set!(pInParams, F, NVSDK_NGX_Parameter_DLSS_Exposure_Scale => nonzero_or_one(p.InExposureScale));
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Indicator_Invert_X_Axis => p.InIndicatorInvertXAxis);
        set!(pInParams, I, NVSDK_NGX_Parameter_DLSS_Indicator_Invert_Y_Axis => p.InIndicatorInvertYAxis);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Emissive => p.GBufferSurface.pInAttrib[NVSDK_NGX_GBufferType::NVSDK_NGX_GBUFFER_EMISSIVE as usize]);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DiffuseAlbedo => p.pInDiffuseAlbedo);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_SpecularAlbedo => p.pInSpecularAlbedo);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Normals => p.pInNormals);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_GBuffer_Roughness => p.pInRoughness);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_DiffuseAlbedo_Subrect_Base_X => p.InDiffuseAlbedoSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_DiffuseAlbedo_Subrect_Base_Y => p.InDiffuseAlbedoSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_SpecularAlbedo_Subrect_Base_X => p.InSpecularAlbedoSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_SpecularAlbedo_Subrect_Base_Y => p.InSpecularAlbedoSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Normals_Subrect_Base_X => p.InNormalsSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Normals_Subrect_Base_Y => p.InNormalsSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Roughness_Subrect_Base_X => p.InRoughnessSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_Input_Roughness_Subrect_Base_Y => p.InRoughnessSubrectBase.Y);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_Alpha => p.pInAlpha);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_OutputAlpha => p.pInOutputAlpha);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ReflectedAlbedo => p.pInReflectedAlbedo);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeParticles => p.pInColorBeforeParticles);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterParticles => p.pInColorAfterParticles);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeTransparency => p.pInColorBeforeTransparency);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterTransparency => p.pInColorAfterTransparency);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeFog => p.pInColorBeforeFog);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterFog => p.pInColorAfterFog);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceSubsurfaceScatteringGuide => p.pInScreenSpaceSubsurfaceScatteringGuide);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceSubsurfaceScattering => p.pInColorBeforeScreenSpaceSubsurfaceScattering);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceSubsurfaceScattering => p.pInColorAfterScreenSpaceSubsurfaceScattering);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceRefractionGuide => p.pInScreenSpaceRefractionGuide);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceRefraction => p.pInColorBeforeScreenSpaceRefraction);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceRefraction => p.pInColorAfterScreenSpaceRefraction);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_DepthOfFieldGuide => p.pInDepthOfFieldGuide);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorBeforeDepthOfField => p.pInColorBeforeDepthOfField);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ColorAfterDepthOfField => p.pInColorAfterDepthOfField);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_DiffuseHitDistance => p.pInDiffuseHitDistance);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_SpecularHitDistance => p.pInSpecularHitDistance);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirection => p.pInDiffuseRayDirection);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirection => p.pInSpecularRayDirection);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirectionHitDistance => p.pInDiffuseRayDirectionHitDistance);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirectionHitDistance => p.pInSpecularRayDirectionHitDistance);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_Alpha_Subrect_Base_X => p.InAlphaSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_Alpha_Subrect_Base_Y => p.InAlphaSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_OutputAlpha_Subrect_Base_X => p.InOutputAlphaSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_OutputAlpha_Subrect_Base_Y => p.InOutputAlphaSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ReflectedAlbedo_Subrect_Base_X => p.InReflectedAlbedoSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ReflectedAlbedo_Subrect_Base_Y => p.InReflectedAlbedoSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeParticles_Subrect_Base_X => p.InColorBeforeParticlesSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeParticles_Subrect_Base_Y => p.InColorBeforeParticlesSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterParticles_Subrect_Base_X => p.InColorAfterParticlesSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterParticles_Subrect_Base_Y => p.InColorAfterParticlesSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeTransparency_Subrect_Base_X => p.InColorBeforeTransparencySubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeTransparency_Subrect_Base_Y => p.InColorBeforeTransparencySubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterTransparency_Subrect_Base_X => p.InColorAfterTransparencySubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterTransparency_Subrect_Base_Y => p.InColorAfterTransparencySubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeFog_Subrect_Base_X => p.InColorBeforeFogSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeFog_Subrect_Base_Y => p.InColorBeforeFogSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterFog_Subrect_Base_X => p.InColorAfterFogSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterFog_Subrect_Base_Y => p.InColorAfterFogSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceSubsurfaceScatteringGuide_Subrect_Base_X => p.InScreenSpaceSubsurfaceScatteringGuideSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceSubsurfaceScatteringGuide_Subrect_Base_Y => p.InScreenSpaceSubsurfaceScatteringGuideSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceSubsurfaceScattering_Subrect_Base_X => p.InColorBeforeScreenSpaceSubsurfaceScatteringSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceSubsurfaceScattering_Subrect_Base_Y => p.InColorBeforeScreenSpaceSubsurfaceScatteringSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceSubsurfaceScattering_Subrect_Base_X => p.InColorAfterScreenSpaceSubsurfaceScatteringSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceSubsurfaceScattering_Subrect_Base_Y => p.InColorAfterScreenSpaceSubsurfaceScatteringSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceRefractionGuide_Subrect_Base_X => p.InScreenSpaceRefractionGuideSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ScreenSpaceRefractionGuide_Subrect_Base_Y => p.InScreenSpaceRefractionGuideSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceRefraction_Subrect_Base_X => p.InColorBeforeScreenSpaceRefractionSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeScreenSpaceRefraction_Subrect_Base_Y => p.InColorBeforeScreenSpaceRefractionSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceRefraction_Subrect_Base_X => p.InColorAfterScreenSpaceRefractionSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterScreenSpaceRefraction_Subrect_Base_Y => p.InColorAfterScreenSpaceRefractionSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DepthOfFieldGuide_Subrect_Base_X => p.InDepthOfFieldGuideSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DepthOfFieldGuide_Subrect_Base_Y => p.InDepthOfFieldGuideSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeDepthOfField_Subrect_Base_X => p.InColorBeforeDepthOfFieldSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorBeforeDepthOfField_Subrect_Base_Y => p.InColorBeforeDepthOfFieldSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterDepthOfField_Subrect_Base_X => p.InColorAfterDepthOfFieldSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ColorAfterDepthOfField_Subrect_Base_Y => p.InColorAfterDepthOfFieldSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseHitDistance_Subrect_Base_X => p.InDiffuseHitDistanceSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseHitDistance_Subrect_Base_Y => p.InDiffuseHitDistanceSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularHitDistance_Subrect_Base_X => p.InSpecularHitDistanceSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularHitDistance_Subrect_Base_Y => p.InSpecularHitDistanceSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirection_Subrect_Base_X => p.InDiffuseRayDirectionSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirection_Subrect_Base_Y => p.InDiffuseRayDirectionSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirection_Subrect_Base_X => p.InSpecularRayDirectionSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirection_Subrect_Base_Y => p.InSpecularRayDirectionSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirectionHitDistance_Subrect_Base_X => p.InDiffuseRayDirectionHitDistanceSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_DiffuseRayDirectionHitDistance_Subrect_Base_Y => p.InDiffuseRayDirectionHitDistanceSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirectionHitDistance_Subrect_Base_X => p.InSpecularRayDirectionHitDistanceSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_SpecularRayDirectionHitDistance_Subrect_Base_Y => p.InSpecularRayDirectionHitDistanceSubrectBase.Y);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_WORLD_TO_VIEW_MATRIX => p.pInWorldToViewMatrix);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_VIEW_TO_CLIP_MATRIX => p.pInViewToClipMatrix);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_TransparencyLayer => p.pInTransparencyLayer);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_TransparencyLayerOpacity => p.pInTransparencyLayerOpacity);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_TransparencyLayerMvecs => p.pInTransparencyLayerMvecs);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSS_DisocclusionMask => p.pInDisocclusionMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayer_Subrect_Base_X => p.InTransparencyLayerSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayer_Subrect_Base_Y => p.InTransparencyLayerSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayerOpacity_Subrect_Base_X => p.InTransparencyLayerOpacitySubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayerOpacity_Subrect_Base_Y => p.InTransparencyLayerOpacitySubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayerMvecs_Subrect_Base_X => p.InTransparencyLayerMvecsSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_TransparencyLayerMvecs_Subrect_Base_Y => p.InTransparencyLayerMvecsSubrectBase.Y);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_DisocclusionMask_Subrect_Base_X => p.InDisocclusionMaskSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSS_DisocclusionMask_Subrect_Base_Y => p.InDisocclusionMaskSubrectBase.Y);
        set!(pInParams, VoidPointer, NVSDK_NGX_Parameter_DLSSD_ResponsivityMask => p.pInResponsivityMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ResponsivityMask_Subrect_Base_X => p.InResponsivityMaskSubrectBase.X);
        set!(pInParams, UI, NVSDK_NGX_Parameter_DLSSD_ResponsivityMask_Subrect_Base_Y => p.InResponsivityMaskSubrectBase.Y);
        NVSDK_NGX_VULKAN_EvaluateFeature_C(InCmdList, pInHandle, pInParams, None)
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_CREATE_DLSSG(
    InCmdList: VkCommandBuffer,
    InCreationNodeMask: u32,
    InVisibilityNodeMask: u32,
    ppOutHandle: *mut *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssgCreateParams: *mut NVSDK_NGX_DLSSG_Create_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssgCreateParams;
        set!(pInParams, UI, NVSDK_NGX_Parameter_CreationNodeMask => InCreationNodeMask);
        set!(pInParams, UI, NVSDK_NGX_Parameter_VisibilityNodeMask => InVisibilityNodeMask);
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_Width => p.Width);
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_Height => p.Height);
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BackbufferFormat => p.NativeBackbufferFormat);
        // The Vulkan SDK helper omits these fields; the D3D12 helper and
        // FG programming guide specify them for both graphics APIs.
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InternalWidth => p.RenderWidth);
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InternalHeight => p.RenderHeight);
        set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DynamicResolution => p.DynamicResolutionScaling);
        NVSDK_NGX_VULKAN_CreateFeature(
            InCmdList,
            NVSDK_NGX_Feature::NVSDK_NGX_Feature_FrameGeneration,
            pInParams,
            ppOutHandle,
        )
    }
}

/// Prepare the NGX parameters and dispatch the Vulkan operation.
///
/// # Safety
/// All required pointers must be valid for the duration of the call. Resource
/// pointers may be null when optional; non-null resources and the NGX parameter
/// map must remain valid while the runtime uses them. Vulkan synchronization is
/// the caller's responsibility.
pub unsafe fn HELPERS_NGX_VULKAN_EVALUATE_DLSSG(
    InCmdList: VkCommandBuffer,
    pInHandle: *mut NVSDK_NGX_Handle,
    pInParams: *mut NVSDK_NGX_Parameter,
    pInDlssgEvalParams: *mut NVSDK_NGX_VK_DLSSG_Eval_Params,
    pInDlssgOptEvalParams: *mut NVSDK_NGX_DLSSG_Opt_Eval_Params,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let p = &*pInDlssgEvalParams;
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_Backbuffer => p.pBackbuffer);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_MVecs => p.pMVecs);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_Depth => p.pDepth);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_HUDLess => p.pHudless);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_UI => p.pUI);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_UIAlpha => p.pUIAlpha);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionField => p.pBidirectionalDistortionField);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_OutputInterpolated => p.pOutputInterpFrame);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_OutputReal => p.pOutputRealFrame);
        set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_OutputDisableInterpolation => p.pOutputDisableInterpolation);
        if let Some(opt) = pInDlssgOptEvalParams.as_mut() {
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MultiFrameCount => opt.multiFrameCount);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MultiFrameIndex => opt.multiFrameIndex);
            set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_CameraViewToClip => opt.cameraViewToClip.as_mut_ptr());
            set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_ClipToCameraView => opt.clipToCameraView.as_mut_ptr());
            set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_ClipToLensClip => opt.clipToLensClip.as_mut_ptr());
            set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_ClipToPrevClip => opt.clipToPrevClip.as_mut_ptr());
            set!(pInParams, VoidPointer, NVSDK_NGX_DLSSG_Parameter_PrevClipToClip => opt.prevClipToClip.as_mut_ptr());
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_JitterOffsetX => opt.jitterOffset[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_JitterOffsetY => opt.jitterOffset[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_MvecScaleX => opt.mvecScale[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_MvecScaleY => opt.mvecScale[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraPinholeOffsetX => opt.cameraPinholeOffset[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraPinholeOffsetY => opt.cameraPinholeOffset[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraPosX => opt.cameraPos[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraPosY => opt.cameraPos[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraPosZ => opt.cameraPos[2]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraUpX => opt.cameraUp[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraUpY => opt.cameraUp[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraUpZ => opt.cameraUp[2]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraRightX => opt.cameraRight[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraRightY => opt.cameraRight[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraRightZ => opt.cameraRight[2]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraFwdX => opt.cameraFwd[0]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraFwdY => opt.cameraFwd[1]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraFwdZ => opt.cameraFwd[2]);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraNear => opt.cameraNear);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraFar => opt.cameraFar);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraFOV => opt.cameraFOV);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_CameraAspectRatio => opt.cameraAspectRatio);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_ColorBuffersHDR => opt.colorBuffersHDR);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DepthInverted => opt.depthInverted);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_CameraMotionIncluded => opt.cameraMotionIncluded);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_Reset => opt.reset);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_AutomodeOverrideReset => opt.automodeOverrideReset);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_NotRenderingGameFrames => opt.notRenderingGameFrames);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OrthoProjection => opt.orthoProjection);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_MvecInvalidValue => opt.motionVectorsInvalidValue);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MvecDilated => opt.motionVectorsDilated);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MenuDetectionEnabled => opt.menuDetectionEnabled);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MVecsSubrectBaseX => opt.mvecsSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MVecsSubrectBaseY => opt.mvecsSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MVecsSubrectWidth => opt.mvecsSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_MVecsSubrectHeight => opt.mvecsSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DepthSubrectBaseX => opt.depthSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DepthSubrectBaseY => opt.depthSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DepthSubrectWidth => opt.depthSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_DepthSubrectHeight => opt.depthSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_HUDLessSubrectBaseX => opt.hudLessSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_HUDLessSubrectBaseY => opt.hudLessSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_HUDLessSubrectWidth => opt.hudLessSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_HUDLessSubrectHeight => opt.hudLessSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UISubrectBaseX => opt.uiSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UISubrectBaseY => opt.uiSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UISubrectWidth => opt.uiSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UISubrectHeight => opt.uiSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionFieldSubrectBaseX => opt.bidirectionalDistFieldSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionFieldSubrectBaseY => opt.bidirectionalDistFieldSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionFieldSubrectWidth => opt.bidirectionalDistFieldSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionFieldSubrectHeight => opt.bidirectionalDistFieldSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionField_LowPrecision_IsLowPrecision => opt.bidirectionalDistFieldPrecisionInfo.IsLowPrecision);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionField_LowPrecision_Bias => opt.bidirectionalDistFieldPrecisionInfo.Bias);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_BidirectionalDistortionField_LowPrecision_Scale => opt.bidirectionalDistFieldPrecisionInfo.Scale);
            set!(pInParams, F, NVSDK_NGX_DLSSG_Parameter_MinRelativeLinearDepthObjectSeparation => opt.minRelativeLinearDepthObjectSeparation);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InputBackbufferSubrectBaseX => opt.backbufferSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InputBackbufferSubrectBaseY => opt.backbufferSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InputBackbufferSubrectWidth => opt.backbufferSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_InputBackbufferSubrectHeight => opt.backbufferSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UIAlphaSubrectBaseX => opt.uiAlphaSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UIAlphaSubrectBaseY => opt.uiAlphaSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UIAlphaSubrectWidth => opt.uiAlphaSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_UIAlphaSubrectHeight => opt.uiAlphaSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputInterpolatedSubrectBaseX => opt.outputInterpSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputInterpolatedSubrectBaseY => opt.outputInterpSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputInterpolatedSubrectWidth => opt.outputInterpSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputInterpolatedSubrectHeight => opt.outputInterpSubrectSize.Height);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputRealSubrectBaseX => opt.outputRealSubrectBase.X);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputRealSubrectBaseY => opt.outputRealSubrectBase.Y);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputRealSubrectWidth => opt.outputRealSubrectSize.Width);
            set!(pInParams, UI, NVSDK_NGX_DLSSG_Parameter_OutputRealSubrectHeight => opt.outputRealSubrectSize.Height);
        }
        NVSDK_NGX_VULKAN_EvaluateFeature_C(InCmdList, pInHandle, pInParams, None)
    }
}

/// Query optimal rendering dimensions using the callback supplied by NGX.
/// Older runtimes may omit dynamic bounds; those default to the optimal size.
///
/// # Safety
/// `pInParams` must be a valid NGX parameter map. All output pointers must point
/// to writable values. Any callback in the map must follow the NGX callback ABI.
pub unsafe fn HELPERS_NGX_DLSS_GET_OPTIMAL_SETTINGS(
    pInParams: *mut NVSDK_NGX_Parameter,
    InUserSelectedWidth: u32,
    InUserSelectedHeight: u32,
    InPerfQualityValue: NVSDK_NGX_PerfQuality_Value,
    pOutRenderOptimalWidth: *mut u32,
    pOutRenderOptimalHeight: *mut u32,
    pOutRenderMaxWidth: *mut u32,
    pOutRenderMaxHeight: *mut u32,
    pOutRenderMinWidth: *mut u32,
    pOutRenderMinHeight: *mut u32,
    pOutSharpness: *mut f32,
) -> NVSDK_NGX_Result {
    // SAFETY: The caller supplies valid NGX pointers and Vulkan handles as documented.
    unsafe {
        let mut callback = std::ptr::null_mut();
        NVSDK_NGX_Parameter_GetVoidPointer(
            pInParams,
            NVSDK_NGX_Parameter_DLSSOptimalSettingsCallback
                .as_ptr()
                .cast(),
            &mut callback,
        );
        if callback.is_null() {
            return NVSDK_NGX_Result_FAIL_OutOfDate;
        }
        set!(pInParams, UI,
            NVSDK_NGX_Parameter_Width => InUserSelectedWidth,
            NVSDK_NGX_Parameter_Height => InUserSelectedHeight,
        );
        set!(pInParams, I,
            NVSDK_NGX_Parameter_PerfQualityValue => InPerfQualityValue,
            // Older runtimes still expect this key.
            NVSDK_NGX_Parameter_RTXValue => false,
        );
        let callback: unsafe extern "C" fn(*mut NVSDK_NGX_Parameter) -> NVSDK_NGX_Result =
            std::mem::transmute(callback);
        let result = callback(pInParams);
        if (result as u32 & 0xFFF00000) == NVSDK_NGX_Result_Fail as u32 {
            return result;
        }
        NVSDK_NGX_Parameter_GetUI(
            pInParams,
            NVSDK_NGX_Parameter_OutWidth.as_ptr().cast(),
            pOutRenderOptimalWidth,
        );
        NVSDK_NGX_Parameter_GetUI(
            pInParams,
            NVSDK_NGX_Parameter_OutHeight.as_ptr().cast(),
            pOutRenderOptimalHeight,
        );
        *pOutRenderMaxWidth = *pOutRenderOptimalWidth;
        *pOutRenderMaxHeight = *pOutRenderOptimalHeight;
        *pOutRenderMinWidth = *pOutRenderOptimalWidth;
        *pOutRenderMinHeight = *pOutRenderOptimalHeight;
        for (name, output) in [
            (
                NVSDK_NGX_Parameter_DLSS_Get_Dynamic_Max_Render_Width.as_slice(),
                pOutRenderMaxWidth,
            ),
            (
                NVSDK_NGX_Parameter_DLSS_Get_Dynamic_Max_Render_Height.as_slice(),
                pOutRenderMaxHeight,
            ),
            (
                NVSDK_NGX_Parameter_DLSS_Get_Dynamic_Min_Render_Width.as_slice(),
                pOutRenderMinWidth,
            ),
            (
                NVSDK_NGX_Parameter_DLSS_Get_Dynamic_Min_Render_Height.as_slice(),
                pOutRenderMinHeight,
            ),
        ] {
            NVSDK_NGX_Parameter_GetUI(pInParams, name.as_ptr().cast(), output);
        }
        NVSDK_NGX_Parameter_GetF(
            pInParams,
            NVSDK_NGX_Parameter_Sharpness.as_ptr().cast(),
            pOutSharpness,
        );
        result
    }
}

/// Construct an NGX image-view resource descriptor without calling native code.
pub fn HELPERS_NVSDK_NGX_Create_ImageView_Resource_VK(
    imageView: VkImageView,
    image: VkImage,
    subresourceRange: VkImageSubresourceRange,
    format: VkFormat,
    width: u32,
    height: u32,
    readWrite: bool,
) -> NVSDK_NGX_Resource_VK {
    let mut resource = NVSDK_NGX_Resource_VK {
        Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW,
        ReadWrite: readWrite,
        ..Default::default()
    };
    unsafe {
        *resource.Resource.ImageViewInfo.as_mut() = NVSDK_NGX_ImageViewInfo_VK {
            ImageView: imageView,
            Image: image,
            SubresourceRange: subresourceRange,
            Format: format,
            Width: width,
            Height: height,
        };
    }
    resource
}

#[cfg(test)]
use tests::{
    NVSDK_NGX_Parameter_GetF, NVSDK_NGX_Parameter_GetUI, NVSDK_NGX_Parameter_GetVoidPointer,
    NVSDK_NGX_Parameter_SetF, NVSDK_NGX_Parameter_SetI, NVSDK_NGX_Parameter_SetUI,
    NVSDK_NGX_Parameter_SetVoidPointer, NVSDK_NGX_VULKAN_CreateFeature,
    NVSDK_NGX_VULKAN_CreateFeature1, NVSDK_NGX_VULKAN_EvaluateFeature_C,
};

#[cfg(test)]
mod tests;
