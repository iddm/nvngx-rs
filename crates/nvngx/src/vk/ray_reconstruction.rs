//! The Ray Reconstruction feature.
//!
//! See `DLSS/doc/DLSS-RR Integration Guide.pdf` and the SDK headers
//! `nvsdk_ngx_helpers_dlssd_vk.h`, `nvsdk_ngx_params_dlssd.h`,
//! `nvsdk_ngx_defs_dlssd.h` for the canonical API description.

use nvngx_sys::{
    NVSDK_NGX_DLSS_Denoise_Mode, NVSDK_NGX_DLSS_Depth_Type, NVSDK_NGX_DLSS_Roughness_Mode,
    NVSDK_NGX_DLSSD_Create_Params, NVSDK_NGX_ToneMapperType, NVSDK_NGX_VK_DLSSD_Eval_Params,
};

use super::*;

impl From<SuperSamplingOptimalSettings> for RayReconstructionCreateParameters {
    fn from(value: SuperSamplingOptimalSettings) -> Self {
        Self::new(
            value.render_width,
            value.render_height,
            value.target_width,
            value.target_height,
            Some(value.desired_quality_level),
            None,
            None,
            None,
        )
    }
}

/// Create parameters for the Ray Reconstruction feature.
#[repr(transparent)]
#[derive(Debug)]
pub struct RayReconstructionCreateParameters(pub(crate) nvngx_sys::NVSDK_NGX_DLSSD_Create_Params);

impl RayReconstructionCreateParameters {
    /// Creates a new set of create parameters for the SuperSampling
    /// feature.
    #[allow(clippy::too_many_arguments)] // Struct constructor
    pub fn new(
        render_width: u32,
        render_height: u32,
        target_width: u32,
        target_height: u32,
        quality_value: Option<NVSDK_NGX_PerfQuality_Value>,
        denoise_mode: Option<NVSDK_NGX_DLSS_Denoise_Mode>,
        roughness_mode: Option<NVSDK_NGX_DLSS_Roughness_Mode>,
        depth_type: Option<NVSDK_NGX_DLSS_Depth_Type>,
    ) -> Self {
        Self(NVSDK_NGX_DLSSD_Create_Params {
            InWidth: render_width,
            InHeight: render_height,
            InTargetWidth: target_width,
            InTargetHeight: target_height,
            // Equivalent to 0
            InPerfQualityValue: quality_value
                .unwrap_or(NVSDK_NGX_PerfQuality_Value::NVSDK_NGX_PerfQuality_Value_MaxPerf),
            InDenoiseMode: denoise_mode
                .unwrap_or(NVSDK_NGX_DLSS_Denoise_Mode::NVSDK_NGX_DLSS_Denoise_Mode_DLUnified),
            InRoughnessMode: roughness_mode
                .unwrap_or(NVSDK_NGX_DLSS_Roughness_Mode::NVSDK_NGX_DLSS_Roughness_Mode_Unpacked),
            InUseHWDepth: depth_type
                .unwrap_or(NVSDK_NGX_DLSS_Depth_Type::NVSDK_NGX_DLSS_Depth_Type_Linear),
            InFeatureCreateFlags: 0,
            InEnableOutputSubrects: false,
        })
    }

    /// OR-merges the given
    /// [`NVSDK_NGX_DLSS_Feature_Flags`](nvngx_sys::NVSDK_NGX_DLSS_Feature_Flags)
    /// bits into the existing flag set. The flags advertise
    /// properties of the host's input (HDR, jittered/low-resolution
    /// motion vectors, inverted depth, auto-exposure, alpha
    /// upscaling). Without at least the flags matching the host's
    /// actual G-buffer encoding, DLSS-RR `CreateFeature` typically
    /// fails with `Result_FAIL_InvalidParameter`.
    pub fn with_flags(mut self, flags: nvngx_sys::NVSDK_NGX_DLSS_Feature_Flags) -> Self {
        self.0.InFeatureCreateFlags |= flags.0;
        self
    }

    /// Enables per-evaluation output subrects. When set, evaluation
    /// can target a sub-region of the output image rather than the
    /// whole thing.
    pub fn with_output_subrects(mut self, enabled: bool) -> Self {
        self.0.InEnableOutputSubrects = enabled;
        self
    }
}

/// The Ray Reconstruction evaluation parameters.
///
/// Similar to [`nvngx_sys::NVSDK_NGX_VK_DLSSD_Eval_Params`]. Pointers
/// inside the underlying eval struct are refreshed immediately before evaluation,
/// so this object may be moved after setting resources. Vulkan resources themselves
/// remain owned by the caller and must outlive GPU execution.
#[derive(Debug, Default)]
pub struct RayReconstructionEvaluationParameters {
    /// The vulkan resource which is an input to the evaluation
    /// parameters (for the upscaling).
    pub(crate) input_color_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The vulkan resource which is the output of the evaluation,
    /// so the upscaled image.
    pub(crate) output_color_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The depth buffer.
    pub(crate) depth_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The motion vectors.
    pub(crate) motion_vectors_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The diffuse albedo.
    pub(crate) diffuse_albedo_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The specular albedo.
    pub(crate) specular_albedo_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The normals.
    pub(crate) normals_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The roughness.
    pub(crate) roughness_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The alpha channel.
    pub(crate) alpha_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The output alpha channel.
    pub(crate) output_alpha_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The transparency mask.
    pub(crate) transparency_mask_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The exposure texture.
    pub(crate) exposure_texture_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Mask used to bias the current color contribution per pixel.
    pub(crate) bias_current_color_mask_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The diffuse hit distance.
    pub(crate) diffuse_hit_distance_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The specular hit distance.
    pub(crate) specular_hit_distance_resource: Option<NVSDK_NGX_Resource_VK>,
    /// 3D motion vectors (when supplying full 3D MVs).
    pub(crate) motion_vectors_3d_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Mask flagging pixels that contain particles.
    pub(crate) is_particle_mask_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Mask covering pixels with animated textures.
    pub(crate) animated_texture_mask_resource: Option<NVSDK_NGX_Resource_VK>,
    /// High-resolution depth buffer.
    pub(crate) depth_high_res_resource: Option<NVSDK_NGX_Resource_VK>,
    /// View-space position buffer.
    pub(crate) position_view_space_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Ray-tracing hit distance buffer.
    pub(crate) ray_tracing_hit_distance_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Motion vectors of reflected objects (mirrors etc.).
    pub(crate) motion_vectors_reflections_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Optional transparency layer color.
    pub(crate) transparency_layer_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Optional transparency layer opacity.
    pub(crate) transparency_layer_opacity_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Optional transparency layer motion vectors.
    pub(crate) transparency_layer_mvecs_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Optional disocclusion mask.
    pub(crate) disocclusion_mask_resource: Option<NVSDK_NGX_Resource_VK>,

    // Owned copies avoid borrowing the caller's matrix storage across frames.
    world_to_view_matrix: Option<[[f32; 4]; 4]>,
    view_to_clip_matrix: Option<[[f32; 4]; 4]>,

    /// This member isn't visible, as it shouldn't be managed by
    /// the user of this struct. Instead, this struct provides an
    /// interface that populates this object and keeps it well-
    /// maintained.
    pub(crate) parameters: NVSDK_NGX_VK_DLSSD_Eval_Params,
}

impl RayReconstructionEvaluationParameters {
    /// Creates a new set of evaluation parameters for SuperSampling.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the color input parameter (the image to upscale).
    pub fn set_color_input(&mut self, description: VkImageResourceDescription) {
        self.input_color_resource = Some(description.into());
    }

    /// Sets the color output (the upscaled image) information.
    pub fn set_color_output(&mut self, description: VkImageResourceDescription) {
        self.output_color_resource = Some(description.into());
    }

    /// Sets the motion vectors.
    /// In case the `scale` argument is omitted, the `1.0f32` scaling is
    /// used.
    pub fn set_motions_vectors(
        &mut self,
        description: VkImageResourceDescription,
        scale: Option<[f32; 2]>,
    ) {
        // 1.0f32 means no scaling (they are already in the pixel space).
        const DEFAULT_SCALING: [f32; 2] = [1.0f32, 1.0f32];

        self.motion_vectors_resource = Some(description.into());
        let scales = scale.unwrap_or(DEFAULT_SCALING);
        self.parameters.InMVScaleX = scales[0];
        self.parameters.InMVScaleY = scales[1];
    }

    /// Sets the depth buffer.
    pub fn set_depth_buffer(&mut self, description: VkImageResourceDescription) {
        self.depth_resource = Some(description.into());
    }

    /// Sets the diffuse albedo.
    pub fn set_diffuse_albedo(&mut self, description: VkImageResourceDescription) {
        self.diffuse_albedo_resource = Some(description.into());
    }

    /// Sets the specular albedo.
    pub fn set_specular_albedo(&mut self, description: VkImageResourceDescription) {
        self.specular_albedo_resource = Some(description.into());
    }

    /// Sets the normals.
    pub fn set_normals(&mut self, description: VkImageResourceDescription) {
        self.normals_resource = Some(description.into());
    }

    /// Sets the roughness.
    pub fn set_roughness(&mut self, description: VkImageResourceDescription) {
        self.roughness_resource = Some(description.into());
    }

    /// Sets the alpha channel.
    pub fn set_alpha(&mut self, description: VkImageResourceDescription) {
        self.alpha_resource = Some(description.into());
    }

    /// Sets the output alpha channel.
    pub fn set_output_alpha(&mut self, description: VkImageResourceDescription) {
        self.output_alpha_resource = Some(description.into());
    }

    /// Sets the transparency mask.
    pub fn set_transparency_mask(&mut self, description: VkImageResourceDescription) {
        self.transparency_mask_resource = Some(description.into());
    }

    /// Sets the exposure texture.
    pub fn set_exposure_texture(&mut self, description: VkImageResourceDescription) {
        self.exposure_texture_resource = Some(description.into());
    }

    /// Sets the diffuse hit distance.
    pub fn set_diffuse_hit_distance(&mut self, description: VkImageResourceDescription) {
        self.diffuse_hit_distance_resource = Some(description.into());
    }

    /// Sets the specular hit distance.
    pub fn set_specular_hit_distance(&mut self, description: VkImageResourceDescription) {
        self.specular_hit_distance_resource = Some(description.into());
    }

    /// Sets the world-to-view matrix. Required with specular hit
    /// distances when reflection motion vectors are not supplied.
    /// Use row-major storage and row vectors (`position * matrix`).
    pub fn set_world_to_view_matrix(&mut self, matrix: &[[f32; 4]; 4]) {
        self.world_to_view_matrix = Some(*matrix);
    }

    /// Sets the view-to-clip matrix, using row-major storage and
    /// row vectors (`position * matrix`). See [`Self::set_world_to_view_matrix`].
    pub fn set_view_to_clip_matrix(&mut self, matrix: &[[f32; 4]; 4]) {
        self.view_to_clip_matrix = Some(*matrix);
    }

    /// Sets the bias-current-color mask.
    pub fn set_bias_current_color_mask(&mut self, description: VkImageResourceDescription) {
        self.bias_current_color_mask_resource = Some(description.into());
    }

    /// Sets the 3D motion vectors resource. (Method spelling
    /// matches the existing [`Self::set_motions_vectors`].)
    pub fn set_motions_vectors_3d(&mut self, description: VkImageResourceDescription) {
        self.motion_vectors_3d_resource = Some(description.into());
    }

    /// Sets the particle-mask resource.
    pub fn set_is_particle_mask(&mut self, description: VkImageResourceDescription) {
        self.is_particle_mask_resource = Some(description.into());
    }

    /// Sets the animated-texture mask resource.
    pub fn set_animated_texture_mask(&mut self, description: VkImageResourceDescription) {
        self.animated_texture_mask_resource = Some(description.into());
    }

    /// Sets the high-resolution depth resource.
    pub fn set_depth_high_res(&mut self, description: VkImageResourceDescription) {
        self.depth_high_res_resource = Some(description.into());
    }

    /// Sets the view-space position resource.
    pub fn set_position_view_space(&mut self, description: VkImageResourceDescription) {
        self.position_view_space_resource = Some(description.into());
    }

    /// Sets the ray-tracing hit-distance resource (per-effect noise
    /// approximation).
    pub fn set_ray_tracing_hit_distance(&mut self, description: VkImageResourceDescription) {
        self.ray_tracing_hit_distance_resource = Some(description.into());
    }

    /// Sets the motion vectors of reflected objects. (Method
    /// spelling matches the existing [`Self::set_motions_vectors`].)
    pub fn set_motions_vectors_reflections(&mut self, description: VkImageResourceDescription) {
        self.motion_vectors_reflections_resource = Some(description.into());
    }

    /// Sets the optional transparency-layer color resource.
    pub fn set_transparency_layer(&mut self, description: VkImageResourceDescription) {
        self.transparency_layer_resource = Some(description.into());
    }

    /// Sets the optional transparency-layer opacity resource.
    pub fn set_transparency_layer_opacity(&mut self, description: VkImageResourceDescription) {
        self.transparency_layer_opacity_resource = Some(description.into());
    }

    /// Sets the optional transparency-layer motion vectors resource.
    pub fn set_transparency_layer_mvecs(&mut self, description: VkImageResourceDescription) {
        self.transparency_layer_mvecs_resource = Some(description.into());
    }

    /// Sets the optional disocclusion-mask resource.
    pub fn set_disocclusion_mask(&mut self, description: VkImageResourceDescription) {
        self.disocclusion_mask_resource = Some(description.into());
    }

    /// Sets the pre-exposure value. Defaults to `1.0` if set to `0.0`.
    pub fn set_pre_exposure(&mut self, value: f32) {
        self.parameters.InPreExposure = value;
    }

    /// Sets the exposure scale. Defaults to `1.0` if set to `0.0`.
    pub fn set_exposure_scale(&mut self, value: f32) {
        self.parameters.InExposureScale = value;
    }

    /// Sets the jitter offsets (like TAA).
    pub fn set_jitter_offsets(&mut self, x: f32, y: f32) {
        self.parameters.InJitterOffsetX = x;
        self.parameters.InJitterOffsetY = y;
    }

    /// Sets/unsets the reset flag.
    pub fn set_reset(&mut self, should_reset: bool) {
        self.parameters.InReset = if should_reset { 1 } else { 0 };
    }

    /// Sets the time elapsed since the previous frame, in milliseconds.
    /// Used to scale denoising/anti-aliasing strength based on motion.
    pub fn set_frame_time_delta_msec(&mut self, msec: f32) {
        self.parameters.InFrameTimeDeltaInMsec = msec;
    }

    /// Sets the tone-mapper type used by the application.
    pub fn set_tone_mapper_type(&mut self, ty: NVSDK_NGX_ToneMapperType) {
        self.parameters.InToneMapperType = ty;
    }

    /// Sets the debug-indicator inversion flags (used to flip the
    /// developer overlay axes).
    pub fn set_indicator_invert_axes(&mut self, invert_x: bool, invert_y: bool) {
        self.parameters.InIndicatorInvertXAxis = i32::from(invert_x);
        self.parameters.InIndicatorInvertYAxis = i32::from(invert_y);
    }

    /// Sets the rendering dimensions.
    pub fn set_rendering_dimensions(
        &mut self,
        rendering_offset: [u32; 2],
        rendering_size: [u32; 2],
    ) {
        self.parameters.InColorSubrectBase = NVSDK_NGX_Coordinates {
            X: rendering_offset[0],
            Y: rendering_offset[1],
        };
        self.parameters.InDepthSubrectBase = NVSDK_NGX_Coordinates {
            X: rendering_offset[0],
            Y: rendering_offset[1],
        };
        self.parameters.InTranslucencySubrectBase = NVSDK_NGX_Coordinates {
            X: rendering_offset[0],
            Y: rendering_offset[1],
        };
        self.parameters.InMVSubrectBase = NVSDK_NGX_Coordinates {
            X: rendering_offset[0],
            Y: rendering_offset[1],
        };
        self.parameters.InRenderSubrectDimensions = NVSDK_NGX_Dimensions {
            Width: rendering_size[0],
            Height: rendering_size[1],
        };
    }

    /// Sets the output subrect base (used together with
    /// `InEnableOutputSubrects`).
    pub fn set_output_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InOutputSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the diffuse-albedo input.
    pub fn set_diffuse_albedo_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InDiffuseAlbedoSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the specular-albedo input.
    pub fn set_specular_albedo_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InSpecularAlbedoSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the normals input.
    pub fn set_normals_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InNormalsSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the roughness input.
    pub fn set_roughness_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InRoughnessSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the alpha input.
    pub fn set_alpha_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InAlphaSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the alpha output.
    pub fn set_output_alpha_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InOutputAlphaSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Sets the per-resource subrect base for the bias-current-color mask.
    pub fn set_bias_current_color_subrect_base(&mut self, base: [u32; 2]) {
        self.parameters.InBiasCurrentColorSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
    }

    /// Returns the filled Ray Reconstruction parameters.
    pub(crate) fn get_rr_evaluation_parameters(
        &mut self,
    ) -> *mut nvngx_sys::NVSDK_NGX_VK_DLSSD_Eval_Params {
        self.parameters.pInWorldToViewMatrix = self
            .world_to_view_matrix
            .as_mut()
            .map_or(std::ptr::null_mut(), |matrix| matrix.as_mut_ptr().cast());
        self.parameters.pInViewToClipMatrix = self
            .view_to_clip_matrix
            .as_mut()
            .map_or(std::ptr::null_mut(), |matrix| matrix.as_mut_ptr().cast());
        // Rebuild pointers only at the call boundary: moving this owner is safe.
        self.parameters.pInColor = self
            .input_color_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInOutput = self
            .output_color_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInMotionVectors = self
            .motion_vectors_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInDepth = self
            .depth_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInDiffuseAlbedo = self
            .diffuse_albedo_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInSpecularAlbedo = self
            .specular_albedo_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInNormals = self
            .normals_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInRoughness = self
            .roughness_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInAlpha = self
            .alpha_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInOutputAlpha = self
            .output_alpha_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInTransparencyMask = self
            .transparency_mask_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInExposureTexture = self
            .exposure_texture_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInDiffuseHitDistance = self
            .diffuse_hit_distance_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInSpecularHitDistance = self
            .specular_hit_distance_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInBiasCurrentColorMask = self
            .bias_current_color_mask_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInMotionVectors3D = self
            .motion_vectors_3d_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInIsParticleMask = self
            .is_particle_mask_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInAnimatedTextureMask = self
            .animated_texture_mask_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInDepthHighRes = self
            .depth_high_res_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInPositionViewSpace = self
            .position_view_space_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInRayTracingHitDistance = self
            .ray_tracing_hit_distance_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInMotionVectorsReflections = self
            .motion_vectors_reflections_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInTransparencyLayer = self
            .transparency_layer_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInTransparencyLayerOpacity = self
            .transparency_layer_opacity_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInTransparencyLayerMvecs = self
            .transparency_layer_mvecs_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.parameters.pInDisocclusionMask = self
            .disocclusion_mask_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        std::ptr::addr_of_mut!(self.parameters)
    }

    // /// Returns an immutable reference to the color output.
    // pub fn get_color_output(&self) -> &VkImageResourceDescription {
    //     &self.color_output
    // }

    // /// Returns a mutable reference to the color output.
    // pub fn get_color_output_mut(&mut self) -> &mut VkImageResourceDescription {
    //     &mut self.color_output
    // }

    // /// Returns an immutable reference to the depth.
    // pub fn get_color(&self) -> &VkBufferResourceDescription {
    //     &self.depth
    // }

    // /// Returns a mutable reference to the depth.
    // pub fn get_color_mut(&mut self) -> &mut VkBufferResourceDescription {
    //     &mut self.depth
    // }
}

/// A helpful type alias to quickly mention "DLSS-RR".
pub type RRFeature = RayReconstructionFeature;

/// A Ray Reconstruction (or "DLSS-RR") feature.
#[derive(Debug)]
pub struct RayReconstructionFeature {
    feature: Feature,
    parameters: RayReconstructionEvaluationParameters,
    rendering_resolution: vk::Extent2D,
    target_resolution: vk::Extent2D,
}

impl RayReconstructionFeature {
    /// Creates a new Super Sampling feature.
    pub fn new(
        feature: Feature,
        rendering_resolution: vk::Extent2D,
        target_resolution: vk::Extent2D,
    ) -> Result<Self> {
        if !feature.is_ray_reconstruction() {
            return Err(nvngx_sys::Error::Other(
                "Attempt to create a ray reconstruction feature with another feature.".to_owned(),
            ));
        }

        Ok(Self {
            feature,
            parameters: RayReconstructionEvaluationParameters::new(),
            rendering_resolution,
            target_resolution,
        })
    }

    /// Returns the inner feature object.
    pub fn get_inner(&self) -> &Feature {
        &self.feature
    }

    /// Returns the inner feature object (mutable).
    pub fn get_inner_mut(&mut self) -> &mut Feature {
        &mut self.feature
    }

    /// Returns the rendering resolution (input resolution) of the
    /// image that needs to be upscaled to the `target_resolution`.
    pub const fn get_rendering_resolution(&self) -> vk::Extent2D {
        self.rendering_resolution
    }

    /// Returns the target resolution (output resolution) of the
    /// image that the original image should be upscaled to.
    pub const fn get_target_resolution(&self) -> vk::Extent2D {
        self.target_resolution
    }

    // /// Attempts to create the [`RayReconstructionFeature`] with the default
    // /// settings preset.
    // pub fn try_default() -> Result<Self> {
    //     let parameters = FeatureParameters::get_capability_parameters()?;
    //     Self::new(parameters)
    // }

    /// See [`FeatureParameters::is_ray_reconstruction_initialised`].
    pub fn is_initialised(&self) -> bool {
        self.feature
            .get_parameters()
            .is_ray_reconstruction_initialised()
    }

    /// Returns the evaluation parameters.
    pub fn get_evaluation_parameters_mut(&mut self) -> &mut RayReconstructionEvaluationParameters {
        &mut self.parameters
    }

    /// Evaluates the feature.
    ///
    /// # Errors
    ///
    /// Returns an error, recording nothing, when specular hit distances are set
    /// without reflection motion vectors and without both the world-to-view and
    /// view-to-clip matrices, or when NGX's evaluation fails.
    pub fn evaluate(&mut self, command_buffer: vk::CommandBuffer) -> Result {
        let feature = &self.feature;
        self.parameters.evaluate_with(|evaluation_parameters| {
            Result::from(unsafe {
                nvngx_sys::HELPERS_NGX_VULKAN_EVALUATE_DLSSD_EXT(
                    command_buffer,
                    feature.handle.0,
                    feature.parameters.0,
                    evaluation_parameters,
                )
            })
        })
    }
}

impl RayReconstructionEvaluationParameters {
    /// Hands the SDK's evaluation parameters to `evaluate` once the inputs
    /// are checked; a refused set never reaches it.
    fn evaluate_with(
        &mut self,
        evaluate: impl FnOnce(*mut nvngx_sys::NVSDK_NGX_VK_DLSSD_Eval_Params) -> Result,
    ) -> Result {
        self.validate_specular_inputs()?;
        evaluate(self.get_rr_evaluation_parameters())
    }

    fn validate_specular_inputs(&self) -> Result {
        if self.specular_hit_distance_resource.is_some()
            && self.motion_vectors_reflections_resource.is_none()
            && (self.world_to_view_matrix.is_none() || self.view_to_clip_matrix.is_none())
        {
            return Err(nvngx_sys::Error::Other(
                "RR specular hit distances require world-to-view and view-to-clip matrices when reflection motion vectors are absent.".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_input_reaches_ngx_through_its_own_pointer() {
        let image = |width| VkImageResourceDescription {
            width,
            ..Default::default()
        };
        let mut params = RayReconstructionEvaluationParameters::new();
        params.set_color_input(image(1));
        params.set_color_output(image(2));
        params.set_motions_vectors(image(3), None);
        params.set_depth_buffer(image(4));
        params.set_diffuse_albedo(image(5));
        params.set_specular_albedo(image(6));
        params.set_normals(image(7));
        params.set_roughness(image(8));
        params.set_alpha(image(9));
        params.set_output_alpha(image(10));
        params.set_transparency_mask(image(11));
        params.set_exposure_texture(image(12));
        params.set_diffuse_hit_distance(image(13));
        params.set_specular_hit_distance(image(14));
        params.set_bias_current_color_mask(image(15));
        params.set_is_particle_mask(image(16));
        params.set_animated_texture_mask(image(17));
        params.set_depth_high_res(image(18));
        params.set_position_view_space(image(19));
        params.set_ray_tracing_hit_distance(image(20));
        params.set_motions_vectors_reflections(image(21));
        params.set_transparency_layer(image(22));
        params.set_transparency_layer_opacity(image(23));
        params.set_transparency_layer_mvecs(image(24));
        params.set_disocclusion_mask(image(25));
        let eval = unsafe { &*params.get_rr_evaluation_parameters() };
        let pointers = [
            eval.pInColor,
            eval.pInOutput,
            eval.pInMotionVectors,
            eval.pInDepth,
            eval.pInDiffuseAlbedo,
            eval.pInSpecularAlbedo,
            eval.pInNormals,
            eval.pInRoughness,
            eval.pInAlpha,
            eval.pInOutputAlpha,
            eval.pInTransparencyMask,
            eval.pInExposureTexture,
            eval.pInDiffuseHitDistance,
            eval.pInSpecularHitDistance,
            eval.pInBiasCurrentColorMask,
            eval.pInIsParticleMask,
            eval.pInAnimatedTextureMask,
            eval.pInDepthHighRes,
            eval.pInPositionViewSpace,
            eval.pInRayTracingHitDistance,
            eval.pInMotionVectorsReflections,
            eval.pInTransparencyLayer,
            eval.pInTransparencyLayerOpacity,
            eval.pInTransparencyLayerMvecs,
            eval.pInDisocclusionMask,
        ];
        // SAFETY: each pointer refers to its still-live owned image descriptor.
        let widths = pointers.map(|resource| {
            unsafe { &*resource }
                .image_view_info()
                .expect("an image view")
                .Width
        });
        let expected: [u32; 25] = std::array::from_fn(|index| index as u32 + 1);
        assert_eq!(widths, expected);
    }

    #[test]
    fn specular_distances_without_matrices_never_reach_the_evaluation() {
        let mut params = RayReconstructionEvaluationParameters::new();
        params.set_specular_hit_distance(VkImageResourceDescription::default());
        let mut evaluations = 0;
        let refused = params.evaluate_with(|_| {
            evaluations += 1;
            Ok(())
        });
        assert!(refused.is_err());
        assert_eq!(evaluations, 0);
    }

    #[test]
    fn specular_distances_with_both_matrices_reach_the_evaluation_once() {
        let mut params = RayReconstructionEvaluationParameters::new();
        params.set_specular_hit_distance(VkImageResourceDescription::default());
        params.set_world_to_view_matrix(&[[1.0; 4]; 4]);
        params.set_view_to_clip_matrix(&[[2.0; 4]; 4]);
        let mut evaluations = 0;
        params
            .evaluate_with(|evaluation_parameters| {
                evaluations += 1;
                assert!(!evaluation_parameters.is_null());
                Ok(())
            })
            .unwrap();
        assert_eq!(evaluations, 1);
    }

    #[test]
    fn moved_resources_and_owned_matrices_remain_valid() {
        let mut params = RayReconstructionEvaluationParameters::new();
        params.set_color_input(VkImageResourceDescription {
            width: 1280,
            ..Default::default()
        });
        params.set_specular_hit_distance(VkImageResourceDescription::default());
        let mut matrix = [[1.0; 4]; 4];
        params.set_world_to_view_matrix(&matrix);
        params.set_view_to_clip_matrix(&matrix);
        matrix[0][0] = 9.0;
        params.get_rr_evaluation_parameters();
        let mut moved = Box::new(params);
        moved.validate_specular_inputs().unwrap();
        let eval = unsafe { &*moved.get_rr_evaluation_parameters() };
        assert_eq!(
            eval.pInColor.cast_const(),
            std::ptr::from_ref(moved.input_color_resource.as_ref().unwrap())
        );
        assert_eq!(
            eval.pInSpecularHitDistance.cast_const(),
            std::ptr::from_ref(moved.specular_hit_distance_resource.as_ref().unwrap())
        );
        assert_eq!(
            eval.pInWorldToViewMatrix.cast_const(),
            moved.world_to_view_matrix.as_ref().unwrap().as_ptr().cast()
        );
        assert_eq!(
            eval.pInViewToClipMatrix.cast_const(),
            moved.view_to_clip_matrix.as_ref().unwrap().as_ptr().cast()
        );
        // SAFETY: Both pointers were rebuilt from the live owner above.
        assert_eq!(unsafe { *eval.pInWorldToViewMatrix }, 1.0);
        assert_eq!(
            unsafe { &*eval.pInColor }
                .image_view_info()
                .expect("an image view")
                .Width,
            1280
        );
        assert!(eval.pInMotionVectorsReflections.is_null());
        assert!(eval.pInTransparencyLayer.is_null());
        assert_eq!(matrix[0][0], 9.0);
    }

    #[test]
    fn specular_hit_distances_require_matrices_unless_reflection_motion_is_supplied() {
        let mut params = RayReconstructionEvaluationParameters::new();
        params.validate_specular_inputs().unwrap();
        params.set_specular_hit_distance(VkImageResourceDescription::default());
        assert!(params.validate_specular_inputs().is_err());
        params.set_world_to_view_matrix(&[[0.0; 4]; 4]);
        assert!(params.validate_specular_inputs().is_err());
        params.set_view_to_clip_matrix(&[[0.0; 4]; 4]);
        params.validate_specular_inputs().unwrap();
        let mut explicit_motion = RayReconstructionEvaluationParameters::new();
        explicit_motion.set_specular_hit_distance(VkImageResourceDescription::default());
        explicit_motion.set_motions_vectors_reflections(VkImageResourceDescription::default());
        explicit_motion.validate_specular_inputs().unwrap();
    }
}
