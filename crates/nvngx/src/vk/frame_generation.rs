//! The Frame Generation (DLSSG) feature.
//!
//! See `DLSS/doc/DLSS-FG Programming Guide.pdf` and the SDK headers
//! `nvsdk_ngx_helpers_dlssg_vk.h`, `nvsdk_ngx_params_dlssg.h`,
//! `nvsdk_ngx_defs_dlssg.h` for the canonical API description.

use nvngx_sys::{
    NVSDK_NGX_DLSSG_Create_Params, NVSDK_NGX_DLSSG_Opt_Eval_Params, NVSDK_NGX_PrecisionInfo,
    NVSDK_NGX_VK_DLSSG_Eval_Params,
};

use super::*;

bitflags::bitflags! {
    /// Bitmask version of [`nvngx_sys::NVSDK_NGX_DLSSG_EvalFlags`].
    /// Bindgen exposes the underlying SDK type as a single-variant
    /// `enum`, but the corresponding `DLSSG.EvalFlags` parameter is a
    /// bitfield in the C header.
    #[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
    pub struct DlssgEvalFlags: u32 {
        /// Default behaviour writes interpolated pixels inside the
        /// backbuffer extent and uninterpolated pixels outside; with
        /// this flag set, only the inside of the extent is updated.
        const UPDATE_ONLY_INSIDE_EXTENTS = 1 << 0;
    }
}

/// Create parameters for the Frame Generation feature.
#[repr(transparent)]
#[derive(Debug)]
pub struct FrameGenerationCreateParameters(pub(crate) NVSDK_NGX_DLSSG_Create_Params);

impl FrameGenerationCreateParameters {
    /// Creates a new set of create parameters for the Frame Generation
    /// feature.
    pub fn new(
        width: u32,
        height: u32,
        native_backbuffer_format: u32,
        render_width: Option<u32>,
        render_height: Option<u32>,
        dynamic_resolution_scaling: bool,
    ) -> Self {
        Self(NVSDK_NGX_DLSSG_Create_Params {
            Width: width,
            Height: height,
            NativeBackbufferFormat: native_backbuffer_format,
            RenderWidth: render_width.unwrap_or(width),
            RenderHeight: render_height.unwrap_or(height),
            DynamicResolutionScaling: dynamic_resolution_scaling,
        })
    }
}

/// The Frame Generation evaluation parameters.
///
/// Similar to [`nvngx_sys::NVSDK_NGX_VK_DLSSG_Eval_Params`] and
/// [`nvngx_sys::NVSDK_NGX_DLSSG_Opt_Eval_Params`]. Pointers in the
/// underlying SDK eval struct are refreshed immediately before evaluation, so
/// this object may be moved after setting resources. Vulkan resources themselves
/// remain owned by the caller and must outlive GPU execution.
#[derive(Debug)]
pub struct FrameGenerationEvaluationParameters {
    /// The backbuffer resource.
    pub(crate) backbuffer_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The depth buffer.
    pub(crate) depth_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The motion vectors.
    pub(crate) motion_vectors_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The HUD-less resource.
    pub(crate) hudless_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The UI resource.
    pub(crate) ui_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Single-channel UI opacity.
    pub(crate) ui_alpha_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Bidirectional distortion field.
    pub(crate) bidirectional_distortion_field_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The output interpolated frame.
    pub(crate) output_interp_frame_resource: Option<NVSDK_NGX_Resource_VK>,
    /// The output real frame.
    pub(crate) output_real_frame_resource: Option<NVSDK_NGX_Resource_VK>,
    /// Output buffer that the snippet writes a single byte into to
    /// indicate that the host should not display the interpolated
    /// frame.
    pub(crate) output_disable_interpolation_resource: Option<NVSDK_NGX_Resource_VK>,

    /// The evaluation parameters.
    pub(crate) eval_params: NVSDK_NGX_VK_DLSSG_Eval_Params,
    /// The optional evaluation parameters (camera, scene, etc.).
    pub(crate) opt_eval_params: NVSDK_NGX_DLSSG_Opt_Eval_Params,
}

impl Default for FrameGenerationEvaluationParameters {
    fn default() -> Self {
        // `nvngx_sys`'s Default mirrors the C++ inline initialisers
        // (see the bindgen `.no_default(...)` note in
        // `nvngx-sys/build.rs`). `mvecScale` has no C++ inline
        // default; without overriding it here the snippet's helper
        // would scale every motion vector by zero.
        let opt_eval_params = NVSDK_NGX_DLSSG_Opt_Eval_Params {
            mvecScale: [1.0, 1.0],
            ..NVSDK_NGX_DLSSG_Opt_Eval_Params::default()
        };

        Self {
            backbuffer_resource: None,
            depth_resource: None,
            motion_vectors_resource: None,
            hudless_resource: None,
            ui_resource: None,
            ui_alpha_resource: None,
            bidirectional_distortion_field_resource: None,
            output_interp_frame_resource: None,
            output_real_frame_resource: None,
            output_disable_interpolation_resource: None,
            eval_params: NVSDK_NGX_VK_DLSSG_Eval_Params::default(),
            opt_eval_params,
        }
    }
}

impl FrameGenerationEvaluationParameters {
    /// Creates a new set of evaluation parameters for Frame Generation.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the backbuffer (required).
    pub fn set_backbuffer(&mut self, description: VkImageResourceDescription) {
        self.backbuffer_resource = Some(description.into());
    }

    /// Sets the depth buffer (required).
    pub fn set_depth(&mut self, description: VkImageResourceDescription) {
        self.depth_resource = Some(description.into());
    }

    /// Sets the motion vectors (required).
    /// The `scale` controls normalization of motion vectors; if omitted,
    /// `[1.0, 1.0]` is used (pixel space).
    pub fn set_motion_vectors(
        &mut self,
        description: VkImageResourceDescription,
        scale: Option<[f32; 2]>,
    ) {
        const DEFAULT_SCALING: [f32; 2] = [1.0f32, 1.0f32];

        self.motion_vectors_resource = Some(description.into());
        let scales = scale.unwrap_or(DEFAULT_SCALING);
        self.opt_eval_params.mvecScale = scales;
    }

    /// Sets the HUD-less resource (optional).
    pub fn set_hudless(&mut self, description: VkImageResourceDescription) {
        self.hudless_resource = Some(description.into());
    }

    /// Sets the UI resource (optional).
    pub fn set_ui(&mut self, description: VkImageResourceDescription) {
        self.ui_resource = Some(description.into());
    }

    /// Sets the single-channel UI opacity resource (optional, values from 0 to 1).
    pub fn set_ui_alpha(&mut self, description: VkImageResourceDescription) {
        self.ui_alpha_resource = Some(description.into());
    }

    /// Sets the bidirectional distortion field resource (optional).
    pub fn set_bidirectional_distortion_field(&mut self, description: VkImageResourceDescription) {
        self.bidirectional_distortion_field_resource = Some(description.into());
    }

    /// Sets the output interpolated frame (required).
    pub fn set_output_interpolated_frame(&mut self, description: VkImageResourceDescription) {
        self.output_interp_frame_resource = Some(description.into());
    }

    /// Sets the output real frame (optional).
    pub fn set_output_real_frame(&mut self, description: VkImageResourceDescription) {
        self.output_real_frame_resource = Some(description.into());
    }

    /// Sets the optional output buffer that the snippet writes to so
    /// it can ask the host to skip displaying the interpolated frame.
    /// Must be at least 4 bytes; the snippet writes `1` to the first
    /// byte if the interpolated frame should not be displayed.
    /// Returns an error for a read-only buffer or a size outside 4..=u32::MAX.
    pub fn set_output_disable_interpolation(
        &mut self,
        description: VkBufferResourceDescription,
    ) -> Result {
        if description.size_in_bytes < 4 || !matches!(description.mode, VkResourceMode::Writable) {
            return Err(nvngx_sys::Error::Other(
                "FG interpolation-disable output must be a writable buffer of at least 4 bytes."
                    .into(),
            ));
        }
        self.output_disable_interpolation_resource = Some(description.try_into()?);
        Ok(())
    }

    /// Sets the multi-frame count and the current intermediate frame
    /// index (DLSS 4 multi-frame generation). For 2x, `count=1, index=1`.
    /// For 4x the host calls evaluate three times with `count=3` and
    /// `index=1..=3` (defaults to `(1, 1)`).
    /// Keep all inputs unchanged for the sequence and preserve each output
    /// before the next evaluation overwrites it. The feature validates the
    /// count, device limit and index order during evaluation.
    pub fn set_multi_frame(&mut self, count: u32, index: u32) {
        self.opt_eval_params.multiFrameCount = count;
        self.opt_eval_params.multiFrameIndex = index;
    }

    /// Selects an output multiplier and a one-based generated-frame index.
    /// For example, 4x requires three evaluations with indices 1, 2 and 3.
    /// A multiplier of 1 means bypassing FG, so it is rejected here.
    /// The device's maximum is checked by [`FrameGenerationFeature::evaluate`].
    ///
    /// ```
    /// let mut params = nvngx::FrameGenerationEvaluationParameters::new();
    /// for index in 1..4 {
    ///     params.set_frame_generation_multiplier(4, index).unwrap();
    ///     // Configure the feature's parameters this way, evaluate once, then
    ///     // preserve/present that output before evaluating the next index.
    /// }
    /// assert!(params.set_frame_generation_multiplier(1, 1).is_err());
    /// ```
    pub fn set_frame_generation_multiplier(&mut self, multiplier: u32, index: u32) -> Result {
        let count = multiplier
            .checked_sub(1)
            .filter(|&count| count > 0)
            .ok_or_else(|| {
                nvngx_sys::Error::Other(
                    "FG multiplier must be at least 2; bypass FG for 1x.".into(),
                )
            })?;
        if !(1..=count).contains(&index) {
            return Err(nvngx_sys::Error::Other(
                "FG index must be in 1..multiplier.".into(),
            ));
        }
        self.set_multi_frame(count, index);
        Ok(())
    }

    /// Sets the camera view-to-clip matrix (should NOT contain TAA jitter).
    pub fn set_camera_view_to_clip(&mut self, matrix: &[[f32; 4]; 4]) {
        self.opt_eval_params.cameraViewToClip = *matrix;
    }

    /// Sets the clip-to-camera-view matrix.
    pub fn set_clip_to_camera_view(&mut self, matrix: &[[f32; 4]; 4]) {
        self.opt_eval_params.clipToCameraView = *matrix;
    }

    /// Sets the clip-to-lens-clip matrix used to describe lens
    /// distortion in clip space.
    pub fn set_clip_to_lens_clip(&mut self, matrix: &[[f32; 4]; 4]) {
        self.opt_eval_params.clipToLensClip = *matrix;
    }

    /// Sets the clip-to-previous-clip matrix.
    pub fn set_clip_to_prev_clip(&mut self, matrix: &[[f32; 4]; 4]) {
        self.opt_eval_params.clipToPrevClip = *matrix;
    }

    /// Sets the previous-clip-to-clip matrix.
    pub fn set_prev_clip_to_clip(&mut self, matrix: &[[f32; 4]; 4]) {
        self.opt_eval_params.prevClipToClip = *matrix;
    }

    /// Sets the clip space jitter offset.
    pub fn set_jitter_offset(&mut self, x: f32, y: f32) {
        self.opt_eval_params.jitterOffset = [x, y];
    }

    /// Sets the camera pinhole offset.
    pub fn set_camera_pinhole_offset(&mut self, x: f32, y: f32) {
        self.opt_eval_params.cameraPinholeOffset = [x, y];
    }

    /// Sets the camera position in world space.
    pub fn set_camera_position(&mut self, pos: [f32; 3]) {
        self.opt_eval_params.cameraPos = pos;
    }

    /// Sets the camera orientation vectors in world space.
    pub fn set_camera_vectors(&mut self, up: [f32; 3], right: [f32; 3], forward: [f32; 3]) {
        self.opt_eval_params.cameraUp = up;
        self.opt_eval_params.cameraRight = right;
        self.opt_eval_params.cameraFwd = forward;
    }

    /// Sets the camera near and far plane distances.
    pub fn set_camera_near_far(&mut self, near: f32, far: f32) {
        self.opt_eval_params.cameraNear = near;
        self.opt_eval_params.cameraFar = far;
    }

    /// Sets the camera field of view in radians.
    pub fn set_camera_fov(&mut self, fov: f32) {
        self.opt_eval_params.cameraFOV = fov;
    }

    /// Sets the camera aspect ratio (width / height).
    pub fn set_camera_aspect_ratio(&mut self, aspect: f32) {
        self.opt_eval_params.cameraAspectRatio = aspect;
    }

    /// Sets whether the color buffers are full HDR.
    pub fn set_color_buffers_hdr(&mut self, hdr: bool) {
        self.opt_eval_params.colorBuffersHDR = hdr;
    }

    /// Sets whether depth values are inverted (closer = higher value).
    pub fn set_depth_inverted(&mut self, inverted: bool) {
        self.opt_eval_params.depthInverted = inverted;
    }

    /// Sets whether camera motion is included in the motion vector buffer.
    pub fn set_camera_motion_included(&mut self, included: bool) {
        self.opt_eval_params.cameraMotionIncluded = included;
    }

    /// Sets whether the projection matrix is orthographic.
    pub fn set_ortho_projection(&mut self, ortho: bool) {
        self.opt_eval_params.orthoProjection = ortho;
    }

    /// Sets/unsets the reset flag (previous frame has no connection to
    /// the current one).
    pub fn set_reset(&mut self, reset: bool) {
        self.opt_eval_params.reset = reset;
    }

    /// Sets whether the application is not currently rendering game frames
    /// (e.g. paused in menu, playing video cut-scenes).
    pub fn set_not_rendering_game_frames(&mut self, not_rendering: bool) {
        self.opt_eval_params.notRenderingGameFrames = not_rendering;
    }

    /// Sets the sentinel value used to mark un-initialised motion
    /// vectors. Defaults to `0`.
    pub fn set_motion_vectors_invalid_value(&mut self, value: f32) {
        self.opt_eval_params.motionVectorsInvalidValue = value;
    }

    /// Sets whether the supplied motion vectors are already dilated.
    pub fn set_motion_vectors_dilated(&mut self, dilated: bool) {
        self.opt_eval_params.motionVectorsDilated = dilated;
    }

    /// Sets whether the snippet should run fullscreen menu detection.
    pub fn set_menu_detection_enabled(&mut self, enabled: bool) {
        self.opt_eval_params.menuDetectionEnabled = enabled;
    }

    /// Sets the precision info that describes how the
    /// bidirectional distortion field resource is encoded.
    pub fn set_bidirectional_distortion_field_precision(
        &mut self,
        is_low_precision: bool,
        bias: f32,
        scale: f32,
    ) {
        self.opt_eval_params.bidirectionalDistFieldPrecisionInfo = NVSDK_NGX_PrecisionInfo {
            IsLowPrecision: u32::from(is_low_precision),
            Bias: bias,
            Scale: scale,
        };
    }

    /// Sets the heuristic used to threshold the minimum linear depth
    /// difference between two screen-space objects. Defaults to 40.
    pub fn set_min_relative_linear_depth_object_separation(&mut self, value: f32) {
        self.opt_eval_params.minRelativeLinearDepthObjectSeparation = value;
    }

    /// Sets the subrect (origin + size) for the motion vectors resource.
    pub fn set_motion_vectors_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.mvecsSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.mvecsSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the depth resource.
    pub fn set_depth_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.depthSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.depthSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the HUD-less resource.
    pub fn set_hudless_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.hudLessSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.hudLessSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the UI resource.
    pub fn set_ui_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.uiSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.uiSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the bidirectional distortion field resource.
    pub fn set_bidirectional_distortion_field_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.bidirectionalDistFieldSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.bidirectionalDistFieldSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the backbuffer resource.
    pub fn set_backbuffer_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.backbufferSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.backbufferSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the UI alpha resource.
    pub fn set_ui_alpha_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.uiAlphaSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.uiAlphaSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the interpolated output.
    pub fn set_output_interpolated_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.outputInterpSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.outputInterpSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Sets the subrect for the real-frame output.
    pub fn set_output_real_subrect(&mut self, base: [u32; 2], size: [u32; 2]) {
        self.opt_eval_params.outputRealSubrectBase = NVSDK_NGX_Coordinates {
            X: base[0],
            Y: base[1],
        };
        self.opt_eval_params.outputRealSubrectSize = NVSDK_NGX_Dimensions {
            Width: size[0],
            Height: size[1],
        };
    }

    /// Returns a pointer to the evaluation parameters.
    pub(crate) fn get_eval_params(&mut self) -> *mut NVSDK_NGX_VK_DLSSG_Eval_Params {
        // Rebuild pointers only at the call boundary: moving this owner is safe.
        self.eval_params.pBackbuffer = self
            .backbuffer_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pDepth = self
            .depth_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pMVecs = self
            .motion_vectors_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pHudless = self
            .hudless_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pUI = self
            .ui_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pUIAlpha = self
            .ui_alpha_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pBidirectionalDistortionField = self
            .bidirectional_distortion_field_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pOutputInterpFrame = self
            .output_interp_frame_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pOutputRealFrame = self
            .output_real_frame_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        self.eval_params.pOutputDisableInterpolation = self
            .output_disable_interpolation_resource
            .as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        std::ptr::addr_of_mut!(self.eval_params)
    }
}

/// Tracks completed CPU recording calls, not GPU completion or presentation.
#[derive(Debug)]
struct MultiFrameSequence {
    pending: Option<PendingFrame>,
    /// The device's maximum count, read once when the feature is created.
    maximum: u32,
}

/// One evaluation's place in a multi-frame sequence, as the caller set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MultiFrameRequest {
    count: u32,
    index: u32,
    reset: bool,
}

impl MultiFrameRequest {
    /// The count, index and reset the caller set on the evaluation options.
    fn of(options: &NVSDK_NGX_DLSSG_Opt_Eval_Params) -> Self {
        Self {
            count: options.multiFrameCount,
            index: options.multiFrameIndex,
            reset: options.reset,
        }
    }
}

/// The next frame an unfinished multi-frame sequence expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PendingFrame {
    count: u32,
    next_index: u32,
}

impl MultiFrameSequence {
    const fn new(maximum: u32) -> Self {
        Self {
            pending: None,
            maximum,
        }
    }

    /// Records one evaluation: `evaluate` runs only for a request that fits
    /// the sequence, and the sequence advances only when it succeeds.
    fn record(&mut self, request: MultiFrameRequest, evaluate: impl FnOnce() -> Result) -> Result {
        self.validate(request)?;
        // A failed SDK call must not advance the sequence.
        evaluate()?;
        self.complete(request);
        Ok(())
    }

    fn validate(&self, request: MultiFrameRequest) -> Result {
        let MultiFrameRequest {
            count,
            index,
            reset,
        } = request;
        let max = self.maximum;
        if count == 0 || count > max || !(1..=count).contains(&index) {
            return Err(nvngx_sys::Error::Other(format!(
                "Invalid FG sequence: count={count}, index={index}, device maximum={max}."
            )));
        }
        // The SDK allows reset at index 1 to abandon an incomplete sequence.
        let expected = self.pending.unwrap_or(PendingFrame {
            count,
            next_index: 1,
        });
        let requested = PendingFrame {
            count,
            next_index: index,
        };
        if !(reset && index == 1) && expected != requested {
            return Err(nvngx_sys::Error::Other(
                "FG indices must run consecutively from 1 through count; change count only between sequences.".into()
            ));
        }
        Ok(())
    }

    fn complete(&mut self, request: MultiFrameRequest) {
        let MultiFrameRequest { count, index, .. } = request;
        self.pending = (index < count).then_some(PendingFrame {
            count,
            next_index: index + 1,
        });
    }
}

/// The number of intermediate frames a device may generate per real frame,
/// from what NGX advertises: `None`, 0 and 1 all mean 2x only (one frame).
const fn multi_frame_count_max_from(advertised: Option<u32>) -> u32 {
    match advertised {
        Some(count) if count > 1 => count,
        _ => 1,
    }
}

/// A helpful type alias to quickly mention "DLSSG".
pub type DlssgFeature = FrameGenerationFeature;

/// A Frame Generation (or "DLSSG") feature.
#[derive(Debug)]
pub struct FrameGenerationFeature {
    feature: Feature,
    parameters: FrameGenerationEvaluationParameters,
    sequence: MultiFrameSequence,
}

impl FrameGenerationFeature {
    /// Creates a new Frame Generation feature.
    pub fn new(feature: Feature) -> Result<Self> {
        if !feature.is_frame_generation() {
            return Err(nvngx_sys::Error::Other(
                "Attempt to create a frame generation feature with another feature.".to_owned(),
            ));
        }

        let sequence = MultiFrameSequence::new(Self::query_multi_frame_count_max(&feature));
        Ok(Self {
            feature,
            parameters: FrameGenerationEvaluationParameters::new(),
            sequence,
        })
    }

    /// Reads the device's maximum once. NGX advertises it only as an output
    /// capability parameter (`nvsdk_ngx_defs_dlssg.h`, "access via
    /// GetDeviceCapabilityParameters"), so a feature created from an allocated
    /// map does not carry it; the feature's own map is the fallback when the
    /// capability query fails (an older driver).
    fn query_multi_frame_count_max(feature: &Feature) -> u32 {
        let name = nvngx_sys::NVSDK_NGX_DLSSG_Parameter_MultiFrameCountMax;
        let advertised = FeatureParameters::get_capability_parameters()
            .and_then(|capabilities| capabilities.get_u32(name))
            .or_else(|_| feature.get_parameters().get_u32(name));
        multi_frame_count_max_from(advertised.ok())
    }

    /// Returns the inner feature object.
    pub fn get_inner(&self) -> &Feature {
        &self.feature
    }

    /// Returns the inner feature object (mutable).
    pub fn get_inner_mut(&mut self) -> &mut Feature {
        &mut self.feature
    }

    /// See [`FeatureParameters::is_frame_generation_initialised`].
    pub fn is_initialised(&self) -> bool {
        self.feature
            .get_parameters()
            .is_frame_generation_initialised()
    }

    /// Returns the evaluation parameters.
    pub fn get_evaluation_parameters_mut(&mut self) -> &mut FrameGenerationEvaluationParameters {
        &mut self.parameters
    }

    /// Sets the optional linearized depth scalar applied before
    /// algorithm processing (defaults to `1.0`). Lower values such as
    /// `0.1` can help with compressed input depth ranges.
    pub fn set_linearized_depth_scale(&self, scale: f32) {
        self.feature.get_parameters().set_f32(
            nvngx_sys::NVSDK_NGX_DLSSG_Parameter_LinearizedDepth_Scale,
            scale,
        );
    }

    /// Sets the optional `LinearizedDepth_NearFarPartition` heuristic
    /// (defaults to `600.0`).
    pub fn set_linearized_depth_near_far_partition(&self, value: f32) {
        self.feature.get_parameters().set_f32(
            nvngx_sys::NVSDK_NGX_DLSSG_Parameter_LinearizedDepth_NearFarPartition,
            value,
        );
    }

    /// Sets the eval-flags bitfield. Multiple flags may be OR'd
    /// together; pass [`DlssgEvalFlags::empty()`] to clear.
    pub fn set_eval_flags(&self, flags: DlssgEvalFlags) {
        self.feature
            .get_parameters()
            .set_u32(nvngx_sys::NVSDK_NGX_DLSSG_Parameter_EvalFlags, flags.bits());
    }

    /// Sets the optional 64-bit backbuffer frame id. Increment once per rendered
    /// frame (including while FG is disabled), not once per generated frame.
    pub fn set_backbuffer_frame_id(&self, id: u64) {
        self.feature
            .get_parameters()
            .set_u64(nvngx_sys::NVSDK_NGX_DLSSG_Parameter_BackbufferFrameID, id);
    }

    /// Returns the maximum number of intermediate frames the device can
    /// generate per real frame (DLSS 4), read from NGX's capability map when
    /// the feature was created. Returns `1` (2x only) when the device
    /// advertises 0, 1 or nothing.
    pub fn multi_frame_count_max(&self) -> u32 {
        self.sequence.maximum
    }

    /// Records one generated frame. For Mx output, call M-1 times with consecutive
    /// indices, preserving each output and synchronizing GPU accesses yourself.
    /// Inputs must remain unchanged within a sequence. This method neither submits
    /// the command buffer nor presents or paces frames.
    ///
    /// # Errors
    ///
    /// Returns an error, recording nothing, when the multi-frame count is 0 or
    /// above [`Self::multi_frame_count_max`], when the index is outside
    /// `1..=count` or does not follow the previous call's (a reset at index 1
    /// may start a new sequence), or when NGX's evaluation fails; a failed
    /// evaluation does not advance the sequence.
    pub fn evaluate(&mut self, command_buffer: vk::CommandBuffer) -> Result {
        let Self {
            feature,
            parameters,
            sequence,
        } = self;
        let request = MultiFrameRequest::of(&parameters.opt_eval_params);
        sequence.record(request, || {
            let eval = parameters.get_eval_params();
            let opt = std::ptr::addr_of_mut!(parameters.opt_eval_params);
            Result::from(unsafe {
                nvngx_sys::HELPERS_NGX_VULKAN_EVALUATE_DLSSG(
                    command_buffer,
                    feature.handle.0,
                    feature.parameters.0,
                    eval,
                    opt,
                )
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unadvertised_or_zero_maximum_still_allows_one_generated_frame() {
        assert_eq!(multi_frame_count_max_from(None), 1);
        assert_eq!(multi_frame_count_max_from(Some(0)), 1);
        assert_eq!(multi_frame_count_max_from(Some(1)), 1);
        assert_eq!(multi_frame_count_max_from(Some(3)), 3);
    }

    #[test]
    fn every_input_and_output_reaches_ngx_through_its_own_pointer() {
        let image = |width| VkImageResourceDescription {
            width,
            ..Default::default()
        };
        let mut params = FrameGenerationEvaluationParameters::new();
        params.set_backbuffer(image(1));
        params.set_depth(image(2));
        params.set_motion_vectors(image(3), None);
        params.set_hudless(image(4));
        params.set_ui(image(5));
        params.set_ui_alpha(image(6));
        params.set_bidirectional_distortion_field(image(7));
        params.set_output_interpolated_frame(image(8));
        params.set_output_real_frame(image(9));
        params
            .set_output_disable_interpolation(VkBufferResourceDescription {
                size_in_bytes: 4,
                mode: VkResourceMode::Writable,
                ..Default::default()
            })
            .unwrap();
        let eval = unsafe { &*params.get_eval_params() };
        let own = |resource: &Option<NVSDK_NGX_Resource_VK>| {
            std::ptr::from_ref(resource.as_ref().unwrap())
        };
        assert_eq!(
            eval.pBackbuffer.cast_const(),
            own(&params.backbuffer_resource)
        );
        assert_eq!(eval.pDepth.cast_const(), own(&params.depth_resource));
        assert_eq!(
            eval.pMVecs.cast_const(),
            own(&params.motion_vectors_resource)
        );
        assert_eq!(eval.pHudless.cast_const(), own(&params.hudless_resource));
        assert_eq!(eval.pUI.cast_const(), own(&params.ui_resource));
        assert_eq!(eval.pUIAlpha.cast_const(), own(&params.ui_alpha_resource));
        assert_eq!(
            eval.pBidirectionalDistortionField.cast_const(),
            own(&params.bidirectional_distortion_field_resource)
        );
        assert_eq!(
            eval.pOutputInterpFrame.cast_const(),
            own(&params.output_interp_frame_resource)
        );
        assert_eq!(
            eval.pOutputRealFrame.cast_const(),
            own(&params.output_real_frame_resource)
        );
        assert_eq!(
            eval.pOutputDisableInterpolation.cast_const(),
            own(&params.output_disable_interpolation_resource)
        );
        // SAFETY: each pointer refers to its still-live owned image descriptor.
        let widths = [
            eval.pBackbuffer,
            eval.pDepth,
            eval.pMVecs,
            eval.pHudless,
            eval.pUI,
            eval.pUIAlpha,
            eval.pBidirectionalDistortionField,
            eval.pOutputInterpFrame,
            eval.pOutputRealFrame,
        ]
        .map(|resource| {
            unsafe { &*resource }
                .image_view_info()
                .expect("an image view")
                .Width
        });
        assert_eq!(widths, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn resources_are_rebound_after_moving_parameters() {
        let mut params = FrameGenerationEvaluationParameters::new();
        params.set_backbuffer(VkImageResourceDescription {
            width: 1920,
            ..Default::default()
        });
        params.set_ui_alpha(VkImageResourceDescription {
            width: 960,
            ..Default::default()
        });
        params.get_eval_params();
        // Move after preparing once; every subsequent evaluation must refresh pointers.
        let mut moved = Box::new(params);
        let eval = unsafe { &*moved.get_eval_params() };
        assert_eq!(
            eval.pBackbuffer.cast_const(),
            std::ptr::from_ref(moved.backbuffer_resource.as_ref().unwrap())
        );
        assert_eq!(
            eval.pUIAlpha.cast_const(),
            std::ptr::from_ref(moved.ui_alpha_resource.as_ref().unwrap())
        );
        assert!(eval.pHudless.is_null());
        assert!(eval.pOutputDisableInterpolation.is_null());
        // SAFETY: The refreshed pointer refers to this still-live owned image descriptor.
        assert_eq!(
            unsafe { &*eval.pBackbuffer }
                .image_view_info()
                .expect("an image view")
                .Width,
            1920
        );
    }

    #[test]
    fn a_buffer_converts_with_its_handle_size_and_access() {
        use ash::vk::Handle;
        let buffer = |mode| VkBufferResourceDescription {
            buffer: vk::Buffer::from_raw(0x1234),
            size_in_bytes: 4,
            mode,
        };
        let writable = NVSDK_NGX_Resource_VK::try_from(buffer(VkResourceMode::Writable)).unwrap();
        let info = writable.buffer_info().expect("a buffer");
        assert_eq!(info.Buffer.as_raw(), 0x1234);
        assert_eq!(info.SizeInBytes, 4);
        assert!(writable.ReadWrite);
        let readable = NVSDK_NGX_Resource_VK::try_from(buffer(VkResourceMode::Readable)).unwrap();
        assert!(!readable.ReadWrite);
    }

    #[test]
    fn interpolation_disable_output_is_a_checked_buffer() {
        let mut params = FrameGenerationEvaluationParameters::new();
        let mut buffer = VkBufferResourceDescription {
            size_in_bytes: 4,
            mode: VkResourceMode::Writable,
            ..Default::default()
        };
        params.set_output_disable_interpolation(buffer).unwrap();
        let eval = unsafe { &*params.get_eval_params() };
        // SAFETY: The setter constructed and selected the BufferInfo union member.
        let resource = unsafe { &*eval.pOutputDisableInterpolation };
        assert_eq!(
            resource.Type,
            NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER
        );
        assert!(resource.ReadWrite);
        assert_eq!(resource.buffer_info().expect("a buffer").SizeInBytes, 4);
        buffer.size_in_bytes = 3;
        assert!(params.set_output_disable_interpolation(buffer).is_err());
        buffer.size_in_bytes = 4;
        buffer.mode = VkResourceMode::Readable;
        assert!(params.set_output_disable_interpolation(buffer).is_err());
        buffer.mode = VkResourceMode::Writable;
        // A size past `u32::MAX` exists only where `usize` is wider than 32 bits.
        #[cfg(target_pointer_width = "64")]
        {
            buffer.size_in_bytes = u32::MAX as usize + 1;
            assert!(params.set_output_disable_interpolation(buffer).is_err());
        }
    }

    #[test]
    fn multiplier_converts_to_intermediate_count_and_rejects_invalid_values() {
        let mut params = FrameGenerationEvaluationParameters::new();
        for multiplier in [2, 3, 4, 6] {
            for index in 1..multiplier {
                params
                    .set_frame_generation_multiplier(multiplier, index)
                    .unwrap();
                assert_eq!(params.opt_eval_params.multiFrameCount, multiplier - 1);
                assert_eq!(params.opt_eval_params.multiFrameIndex, index);
            }
        }
        for (multiplier, index) in [(0, 1), (1, 1), (4, 0), (4, 4)] {
            assert!(
                params
                    .set_frame_generation_multiplier(multiplier, index)
                    .is_err()
            );
        }
    }

    const fn request(count: u32, index: u32, reset: bool) -> MultiFrameRequest {
        MultiFrameRequest {
            count,
            index,
            reset,
        }
    }

    #[test]
    fn multi_frame_sequence_enforces_order_limits_and_reset() {
        let mut sequence = MultiFrameSequence::new(3);
        assert!(sequence.validate(request(0, 1, false)).is_err());
        assert!(sequence.validate(request(4, 1, false)).is_err());
        assert!(sequence.validate(request(3, 2, false)).is_err());
        sequence.validate(request(3, 1, false)).unwrap();
        sequence.complete(request(3, 1, false));
        assert!(sequence.validate(request(3, 1, false)).is_err());
        assert!(sequence.validate(request(3, 3, false)).is_err());
        assert!(sequence.validate(request(2, 2, false)).is_err());
        sequence.validate(request(3, 2, false)).unwrap();
        sequence.complete(request(3, 2, false));
        sequence.validate(request(3, 3, false)).unwrap();
        sequence.complete(request(3, 3, false));
        // A different multiplier is legal after the pair is complete.
        sequence.validate(request(2, 1, false)).unwrap();
        sequence.complete(request(2, 1, false));
        // Reset at index 1 may discard an incomplete pair, including changing count.
        sequence.validate(request(3, 1, true)).unwrap();
        sequence.complete(request(3, 1, true));
        assert!(sequence.validate(request(3, 3, true)).is_err());
        sequence.validate(request(3, 2, true)).unwrap();
    }

    #[test]
    fn a_fitting_request_runs_the_evaluation_and_advances_the_sequence() {
        let mut sequence = MultiFrameSequence::new(3);
        let mut evaluations = 0;
        sequence
            .record(request(3, 1, false), || {
                evaluations += 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(evaluations, 1);
        assert!(sequence.validate(request(3, 1, false)).is_err());
        sequence.validate(request(3, 2, false)).unwrap();
    }

    #[test]
    fn a_failed_evaluation_leaves_the_sequence_where_it_was() {
        let mut sequence = MultiFrameSequence::new(3);
        let failed = sequence.record(request(3, 1, false), || {
            Err(nvngx_sys::Error::Other("the SDK refused".into()))
        });
        assert!(failed.is_err());
        sequence.validate(request(3, 1, false)).unwrap();
        assert!(sequence.validate(request(3, 2, false)).is_err());
    }

    #[test]
    fn a_refused_request_never_reaches_the_evaluation() {
        let mut sequence = MultiFrameSequence::new(3);
        let mut evaluations = 0;
        let refused = sequence.record(request(4, 1, false), || {
            evaluations += 1;
            Ok(())
        });
        assert!(refused.is_err());
        assert_eq!(evaluations, 0);
    }

    #[test]
    fn a_request_carries_the_callers_count_index_and_reset() {
        let mut params = FrameGenerationEvaluationParameters::new();
        params.set_multi_frame(3, 2);
        params.set_reset(true);
        assert_eq!(
            MultiFrameRequest::of(&params.opt_eval_params),
            request(3, 2, true)
        );
        params.set_reset(false);
        assert!(!MultiFrameRequest::of(&params.opt_eval_params).reset);
    }
}
