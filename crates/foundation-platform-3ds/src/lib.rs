//! Nintendo 3DS platform integration for RustMultiConsoleFoundation.
//!
//! The first backend uses ctru-rs/libctru for Horizon services and a small CPU
//! renderer for the console's BGR8 framebuffers. Game consumers continue to use
//! Foundation-owned display IDs, draw commands, audio clips and normalized input snapshots.

#![cfg_attr(all(target_os = "horizon", feature = "ctru"), feature(allocator_api))]

mod software;

pub use foundation_runtime::{
    AudioClipId, AudioClipRegistrar, AudioRequest, DisplayDescriptor, DisplayFrameOutput,
    DisplayId, DrawCommand, MultiDisplayFrameOutput, MultiDisplayRuntimeHost, Rect, Runtime,
    RuntimeConfig, RuntimeError, RuntimeHost, TextureRegistrar,
};

/// Logical display mapped to the physical upper LCD (400x240).
pub const DISPLAY_TOP: DisplayId = DisplayId::PRIMARY;
/// Logical display mapped to the physical touch LCD (320x240).
pub const DISPLAY_BOTTOM: DisplayId = DisplayId::SECONDARY;

/// True only when compiled for Horizon with the ctru feature enabled.
pub const fn is_3ds_backend_enabled() -> bool {
    cfg!(all(target_os = "horizon", feature = "ctru"))
}

#[cfg(all(target_os = "horizon", feature = "ctru"))]
mod horizon;

#[cfg(all(target_os = "horizon", feature = "ctru"))]
pub use horizon::ThreeDsHost;

#[cfg(all(test, not(all(target_os = "horizon", feature = "ctru"))))]
mod tests {
    #[test]
    fn backend_is_gated_to_the_horizon_target() {
        // Host-side tests must never accidentally pull console SDK libraries
        // into desktop or browser builds.
        assert!(!super::is_3ds_backend_enabled());
    }
}
