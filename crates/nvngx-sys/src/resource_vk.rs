//! Typed construction and reading of the Vulkan resource union.
//!
//! bindgen models the C union as zero-size `__BindgenUnionField` members
//! beside a 48-byte storage array. Their `as_ref`/`as_mut` transmute a
//! reference to a zero-size field into one to the whole member, which reads
//! and writes outside the borrowed bytes (Miri: undefined behaviour). Every
//! access here goes through a pointer derived from the whole union instead.

use crate::{
    NVSDK_NGX_BufferInfo_VK, NVSDK_NGX_ImageViewInfo_VK, NVSDK_NGX_Resource_VK,
    NVSDK_NGX_Resource_VK__bindgen_ty_1, NVSDK_NGX_Resource_VK_Type,
};

// Both members start at offset 0 (bindgen's layout asserts); these make sure
// each fits the union's storage and alignment, so the casts below stay in
// bounds and aligned.
const _: () = {
    assert!(
        size_of::<NVSDK_NGX_ImageViewInfo_VK>() <= size_of::<NVSDK_NGX_Resource_VK__bindgen_ty_1>()
    );
    assert!(
        align_of::<NVSDK_NGX_ImageViewInfo_VK>()
            <= align_of::<NVSDK_NGX_Resource_VK__bindgen_ty_1>()
    );
    assert!(
        size_of::<NVSDK_NGX_BufferInfo_VK>() <= size_of::<NVSDK_NGX_Resource_VK__bindgen_ty_1>()
    );
    assert!(
        align_of::<NVSDK_NGX_BufferInfo_VK>() <= align_of::<NVSDK_NGX_Resource_VK__bindgen_ty_1>()
    );
};

impl NVSDK_NGX_Resource_VK__bindgen_ty_1 {
    /// Returns the union holding `image_view_info`, every other byte zero.
    ///
    /// Pair it with `NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW` in the resource.
    ///
    /// # Examples
    ///
    /// ```
    /// use nvngx_sys::{
    ///     NVSDK_NGX_ImageViewInfo_VK, NVSDK_NGX_Resource_VK, NVSDK_NGX_Resource_VK__bindgen_ty_1,
    ///     NVSDK_NGX_Resource_VK_Type,
    /// };
    ///
    /// let resource = NVSDK_NGX_Resource_VK {
    ///     Resource: NVSDK_NGX_Resource_VK__bindgen_ty_1::from_image_view_info(
    ///         NVSDK_NGX_ImageViewInfo_VK {
    ///             Width: 640,
    ///             Height: 360,
    ///             ..Default::default()
    ///         },
    ///     ),
    ///     Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW,
    ///     ReadWrite: false,
    /// };
    /// assert_eq!(resource.image_view_info().map(|image| image.Width), Some(640));
    /// assert!(resource.buffer_info().is_none());
    /// ```
    pub const fn from_image_view_info(image_view_info: NVSDK_NGX_ImageViewInfo_VK) -> Self {
        let NVSDK_NGX_ImageViewInfo_VK {
            ImageView,
            Image,
            SubresourceRange,
            Format,
            Width,
            Height,
        } = image_view_info;
        // Field by field, never the whole struct: a whole-struct write would
        // copy its padding bytes, uninitialised, into the byte storage.
        // SAFETY: every member is plain data, for which all-zero bytes are
        // valid; the member fits the union's bytes and alignment (asserted
        // above) and starts at offset 0.
        unsafe {
            let mut union: Self = ::std::mem::zeroed();
            let member = ::std::ptr::from_mut(&mut union).cast::<NVSDK_NGX_ImageViewInfo_VK>();
            (&raw mut (*member).ImageView).write(ImageView);
            (&raw mut (*member).Image).write(Image);
            (&raw mut (*member).SubresourceRange).write(SubresourceRange);
            (&raw mut (*member).Format).write(Format);
            (&raw mut (*member).Width).write(Width);
            (&raw mut (*member).Height).write(Height);
            union
        }
    }

    /// Returns the union holding `buffer_info`, every other byte zero.
    ///
    /// Pair it with `NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER` in the resource.
    ///
    /// # Examples
    ///
    /// ```
    /// use nvngx_sys::{
    ///     NVSDK_NGX_BufferInfo_VK, NVSDK_NGX_Resource_VK, NVSDK_NGX_Resource_VK__bindgen_ty_1,
    ///     NVSDK_NGX_Resource_VK_Type,
    /// };
    ///
    /// let resource = NVSDK_NGX_Resource_VK {
    ///     Resource: NVSDK_NGX_Resource_VK__bindgen_ty_1::from_buffer_info(
    ///         NVSDK_NGX_BufferInfo_VK {
    ///             SizeInBytes: 4096,
    ///             ..Default::default()
    ///         },
    ///     ),
    ///     Type: NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER,
    ///     ReadWrite: true,
    /// };
    /// assert_eq!(resource.buffer_info().map(|buffer| buffer.SizeInBytes), Some(4096));
    /// assert!(resource.image_view_info().is_none());
    /// ```
    pub const fn from_buffer_info(buffer_info: NVSDK_NGX_BufferInfo_VK) -> Self {
        let NVSDK_NGX_BufferInfo_VK {
            Buffer,
            SizeInBytes,
        } = buffer_info;
        // Field by field, as in `from_image_view_info`: this struct has 4
        // padding bytes after `SizeInBytes`.
        // SAFETY: as in `from_image_view_info`, for the buffer member.
        unsafe {
            let mut union: Self = ::std::mem::zeroed();
            let member = ::std::ptr::from_mut(&mut union).cast::<NVSDK_NGX_BufferInfo_VK>();
            (&raw mut (*member).Buffer).write(Buffer);
            (&raw mut (*member).SizeInBytes).write(SizeInBytes);
            union
        }
    }
}

impl NVSDK_NGX_Resource_VK {
    /// Returns the image view this resource describes, or `None` when it
    /// describes a buffer.
    pub const fn image_view_info(&self) -> Option<&NVSDK_NGX_ImageViewInfo_VK> {
        if !matches!(
            self.Type,
            NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_IMAGEVIEW
        ) {
            return None;
        }
        // SAFETY: `Type` names the image view member as the one written; it
        // fits the union's bytes and alignment and starts at offset 0.
        Some(unsafe { &*::std::ptr::from_ref(&self.Resource).cast::<NVSDK_NGX_ImageViewInfo_VK>() })
    }

    /// Returns the buffer this resource describes, or `None` when it
    /// describes an image view.
    pub const fn buffer_info(&self) -> Option<&NVSDK_NGX_BufferInfo_VK> {
        if !matches!(
            self.Type,
            NVSDK_NGX_Resource_VK_Type::NVSDK_NGX_RESOURCE_VK_TYPE_VK_BUFFER
        ) {
            return None;
        }
        // SAFETY: as in `image_view_info`, for the buffer member.
        Some(unsafe { &*::std::ptr::from_ref(&self.Resource).cast::<NVSDK_NGX_BufferInfo_VK>() })
    }
}

#[cfg(test)]
mod tests;
