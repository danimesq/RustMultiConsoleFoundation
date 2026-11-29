# 🌈 Nintendo 3DS: Foundation platform, graphics and audio

**Status:** the Horizon host, software renderer and NDSP backend have cross-compiled. Physical-device testing is still pending.

## 🌈 What this backend provides

The optional **foundation-platform-3ds** crate keeps Horizon-specific code outside the platform-neutral runtime and the SDL3/Canvas hosts.

- Initializes APT lifecycle, HID, GFX and NDSP through ctru-rs/libctru.
- Exposes the top LCD (400×240) and bottom touchscreen LCD (320×240) as separate Foundation displays.
- Maps D-pad/Circle Pad, A/B/X/Y, L/R, touchscreen and START into normalized Foundation input.
- Renders Foundation Clear, Rect and Texture commands into the two BGR8 CPU framebuffers.
- Implements a CPU software renderer with RGBA texture registration, alpha blending, sprite source rectangles and horizontal flipping.
- Converts Foundation's canonical 44.1 kHz signed 16-bit stereo PCM clips into LINEAR-memory NDSP wave buffers.
- Handles play, loop, stop-clip, stop-all and beep requests.
- Keeps the game/video host running if NDSP cannot initialize, and reports audio as unavailable.

The dual-screen example draws separate content on both screens and emits one short diagnostic beep on the first frame when NDSP initialized successfully. A missing DSP firmware file does not prevent the graphics smoke test from running.

## 🌈 Audio setup and DSP firmware

NDSP requires DSP firmware dumped from a real 3DS. The ctru-rs documentation says that libctru expects:

~~~text
sdmc:/3ds/dspfirm.cdc
~~~

Use a homebrew utility such as DSP1 on your own console to dump the firmware. The Foundation does not bundle this firmware. With the file absent, the display host continues to work, ThreeDsHost::audio_initialization_error() exposes the reason, and RuntimeHost::capabilities().audio reports audio as unavailable.

Audio clips registered through AudioClipRegistrar are decoded by Foundation's shared WAV decoder into 44.1 kHz stereo PCM. NDSP uses LINEAR-allocated wave buffers and retains each buffer until playback completes or its channel queue is cleared. This is important: libctru requires queued wave metadata and sample memory to remain alive during playback.

## 🌈 Host setup

Install the devkitPro 3DS toolchain and libraries on the build machine:

~~~sh
sudo dkp-pacman -S 3ds-dev
rustup toolchain install nightly
cargo install --locked cargo-3ds
~~~

Follow the Rust3DS getting-started guide for devkitARM, PATH, LLVM/bindgen and the native libraries:

- [Rust3DS getting started](https://github.com/rust3ds/ctru-rs/wiki/Getting-Started)
- [cargo-3ds](https://github.com/rust3ds/cargo-3ds)
- [ctru-rs NDSP documentation](https://rust3ds.github.io/ctru-rs/crates/ctru/services/ndsp/index.html)
- [Rust armv6k-nintendo-3ds target](https://doc.rust-lang.org/rustc/platform-support/armv6k-nintendo-3ds.html)

## 🌈 Build

From the Foundation repository root:

~~~sh
cargo +nightly 3ds build \
  --package foundation-platform-3ds \
  --features ctru \
  --example dual_screen_smoke \
  --release
~~~

Expected file:

~~~text
target/armv6k-nintendo-3ds/release/examples/dual_screen_smoke.3dsx
~~~

## 🌈 Run on a console

With a homebrew-enabled 3DS on the same network and the Rust3DS 3dslink workflow available:

~~~sh
cargo +nightly 3ds run \
  --address <3DS-IP> \
  --package foundation-platform-3ds \
  --features ctru \
  --example dual_screen_smoke \
  --release
~~~

The upper screen shows the first smoke composition; the lower screen has an independent 320×240 layout and touchscreen marker. If NDSP initialized, a short 880 Hz diagnostic tone plays at startup. START exits.

A physical console run is still required to verify framebuffer orientation, visible colors, buffer swaps, touch positions, audio output and frame pacing. CI proves cross-compilation and packaging, not hardware execution.

## 🌈 Renderer and hardware limits

- The current renderer is CPU-based. It is a bring-up path, not the PICA200 GPU backend.
- citro3d/PICA200 acceleration and stereoscopic left/right rendering are future work.
- Read-only RomFS mounting is implemented; writable storage, save data and broader filesystem APIs remain future work.
- New 3DS-only capabilities are not detected.
- No physical 3DS execution result is claimed by this document.

## 🌈 About .3dsx, .cia and .3ds

cargo-3ds build creates a homebrew .3dsx executable. It does not create a retail game-card image. Foundation now provides that separate packaging step through the `foundation-3ds-packager` CLI. It accepts the cargo-3ds target ELF and the same staged RomFS tree, creates the RomFS archive with dnasdw/3dstool, generates the homebrew RSF, then invokes Makerom for both test-target CIA and CCI/NCSD (.3ds) outputs. The original .3dsx remains independently usable. These test-target images are not retail-signed Nintendo game cards. See [Nintendo 3DS CCI/CIA packaging](nintendo-3ds-cci-cia-packaging.md) for configuration and commands.

Useful background:

- [cargo-3ds build/run commands](https://github.com/rust3ds/cargo-3ds)
- [Makerom formats and target modes](https://github.com/3DSGuy/Project_CTR/blob/master/makerom/README.md)
- [NCSD/CCI image format](https://www.3dbrew.org/wiki/NCSD)

## 🌈 Next implementation gates

1. Verify the dual-screen image and NDSP diagnostic beep on physical hardware.
2. Add the citro3d/PICA200 accelerated renderer as an optional backend.
3. Extend the 3DS host's storage and RomFS/save-data support.
4. Integrate the Foundation-owned CCI/CIA packager into consumer CI and verify the resulting images on Azahar and physical hardware.


## 🌈 Bundled read-only assets (RomFS)

`ThreeDsHost::new()` now attempts to mount the application's embedded RomFS and keeps the mount alive for the lifetime of the host. Consumers can inspect `romfs_is_mounted()` and `romfs_initialization_error()` for diagnostics. The mount is optional at the Foundation layer so generic dual-screen smoke applications can still run without packaged files; game consumers may read their files with ordinary `std::fs` paths such as `romfs:/game/Dados/Recursos.ini`.

For `.3dsx`, `cargo-3ds` embeds the configured `romfs_dir`. For `.3ds` and `.cia`, the Foundation packaging adapter creates a RomFS binary from that same directory with dnasdw/3dstool and passes it to Makerom using `-romfs`. See [the CCI/CIA packaging guide](nintendo-3ds-cci-cia-packaging.md).


## 🌈 Foundation-owned CCI/CIA packaging

The shared implementation now lives in `crates/foundation-packaging/src/three_ds.rs` with the `foundation-3ds-packager` CLI. It owns RomFS archive creation, homebrew RSF generation, Makerom invocation for CCI and CIA, and non-empty output validation. Consumer repositories provide only their build output, RomFS resources and target metadata.

See [the packaging guide](nintendo-3ds-cci-cia-packaging.md).
