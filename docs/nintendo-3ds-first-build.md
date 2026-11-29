# 🌈 Nintendo 3DS first build: Foundation platform and graphics

**Status:** first implementation slice; CI cross-build verified, physical-device validation pending.

**Build evidence (2026-11-28):** the dedicated GitHub Actions cross-build completed successfully for `armv6k-nintendo-3ds` and uploaded `foundation-3ds-dual-screen-smoke`. The CI artifact contains a valid `.3dsx` file. This confirms compilation and packaging only; framebuffer layout, colors, touch coordinates, swaps and timing still require a run on physical 3DS hardware.

- [Successful Nintendo 3DS cross-build run](https://github.com/danimesq/RustMultiConsoleFoundation/actions/runs/46206527380)


## 🌈 What exists in this slice

The optional \`foundation-platform-3ds\` crate introduces a Horizon host without adding Nintendo SDK dependencies to the platform-neutral runtime or desktop/browser hosts.

- Initializes the application lifecycle with \`Apt\`, input with \`Hid\`, and graphics with \`Gfx\`.
- Exposes two Foundation display IDs: primary/top (400×240) and secondary/bottom (320×240).
- Maps D-pad/Circle Pad, A/B/X/Y, touchscreen and START into Foundation input snapshots.
- Implements a small CPU renderer for Foundation \`Clear\`, \`Rect\` and \`Texture\` commands.
- Renders each display into its own BGR8 framebuffer through ctru-rs/libctru.
- Includes a dual-screen smoke example with distinct content on both displays.

This is deliberately not the citro3d/PICA200 GPU backend yet. It is a small software-rendering proof that minimizes SDK surface area and makes the display contract testable. The renderer does not enable stereoscopic output.

## 🌈 Host setup

Install the devkitPro 3DS toolchain and libraries on the build machine. On a supported devkitPro installation, the required package group is:

\`\`\`sh
sudo dkp-pacman -S 3ds-dev
\`\`\`

Install Rust Nightly and cargo-3ds:

\`\`\`sh
rustup toolchain install nightly
cargo install --locked cargo-3ds
\`\`\`

The Rust3DS setup guide should be followed for the host's PATH, devkitARM, LLVM/bindgen and native library configuration:
- [Rust3DS getting started](https://github.com/rust3ds/ctru-rs/wiki/Getting-Started)
- [cargo-3ds usage](https://github.com/rust3ds/cargo-3ds)
- [Rust target details](https://doc.rust-lang.org/rustc/platform-support/armv6k-nintendo-3ds.html)

## 🌈 Build

From the Foundation repository root:

\`\`\`sh
cargo +nightly 3ds build \\
  --package foundation-platform-3ds \\
  --features ctru \\
  --example dual_screen_smoke \\
  --release
\`\`\`

Expected homebrew output:

\`\`\`text
target/armv6k-nintendo-3ds/release/examples/dual_screen_smoke.3dsx
\`\`\`

The build compiles the example for the target's \`armv6k-nintendo-3ds\` target. A normal host-side \`cargo build\` intentionally does not link ctru-rs because that dependency is gated to \`target_os = "horizon"\`.

## 🌈 Run on a console

With a homebrew-enabled 3DS on the same network and the Rust3DS \`3dslink\` workflow available:

\`\`\`sh
cargo +nightly 3ds run \\
  --address <3DS-IP> \\
  --package foundation-platform-3ds \\
  --features ctru \\
  --example dual_screen_smoke \\
  --release
\`\`\`

The example draws a fighter-like composition on the upper screen and four independent color panels on the lower screen. START exits. The lower display also reads touchscreen coordinates.

A physical console run is still required to verify the framebuffer memory orientation, visible colors, buffer swaps, touch positions and frame pacing. CI can establish cross-compilation, but cannot replace that hardware test.

## 🌈 Current limitations

- NDSP audio is not enabled in this first graphics slice. The backend reports audio unavailable rather than pretending that an audio device works. A later audio PR must initialize NDSP, handle bounded PCM buffers and explain the user-provided DSP firmware requirement.
- The CPU renderer is a bring-up path. PICA200/citro3d acceleration is a later optimization.
- Stereoscopic left/right rendering is not implemented.
- 3DS model differences and New 3DS-only capabilities are not detected yet.
- Storage, RomFS and saves are not implemented by this slice.
- The backend uses CPU framebuffer memory. It does not use VRAM render targets.
- No physical hardware test result is claimed by this document.

## 🌈 Next implementation gates

1. Build the \`.3dsx\` in the dedicated CI workflow.
2. Test the artifact in Citra/Lime3DS where the chosen environment supports the current homebrew output.
3. Test on physical 3DS hardware with 3dslink or SD-card installation.
4. Verify display color/channel order and pixel rotation from a photographed/screenshot result.
5. Add NDSP PCM output with the correct firmware diagnostic.
6. Add a separate citro3d backend when the software-renderer contract is stable.
7. Integrate StreetChavesRust through Foundation's public APIs only.

## 🌈 Upstream references

- [ctru-rs](https://github.com/rust3ds/ctru-rs)
- [ctru-rs dual-screen example](https://github.com/rust3ds/ctru-rs/blob/master/ctru-rs/examples/hello-both-screens.rs)
- [ctru-rs bitmap framebuffer example](https://github.com/rust3ds/ctru-rs/blob/master/ctru-rs/examples/gfx-bitmap.rs)
- [cargo-3ds](https://github.com/rust3ds/cargo-3ds)
- [Foundation Nintendo 3DS backend architecture](nintendo-3ds-backend.md)
