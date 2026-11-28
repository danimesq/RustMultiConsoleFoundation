# 🌈 Nintendo 3DS backend and multi-display support plan

**Status:** documentation-only architecture proposal; no 3DS backend is implemented by this document.  
**Date:** 2026-11-28  
**Priority:** first console vertical slice, enabled by access to physical Nintendo 3DS hardware.

## 🌈 1. Objective

Make Nintendo 3DS the first console backend used to validate RustMultiConsoleFoundation's platform-neutral contracts against real hardware.

The 3DS is an unusually useful architecture test: Rust has a Tier 3 target, the homebrew ecosystem provides Rust bindings/tooling, the device has two physical displays of different sizes, the lower display is touch-sensitive, and the upper display can provide glasses-free stereoscopic output on 3D-capable models.

The primary consumer is [StreetChavesRust](https://github.com/danimesq/StreetChavesRust). [ImpossibleEngine](https://github.com/danimesq/ImpossibleEngine) may later export compiled projects through the same Foundation backend. Neither consumer should implement hardware services itself.

## 🌈 2. Support terminology and compiler reality

The Rust target is `armv6k-nintendo-3ds`, classified by upstream Rust as Tier 3. Tier 3 means the target is recognized but is not guaranteed the same build/test guarantees as higher tiers. Upstream documents `std` as partially supported and mostly working, but some APIs are unimplemented (for example `std::process`). Rust does not ship precompiled target artifacts; `cargo-3ds` is the recommended workflow and uses `build-std`. Dynamic linking and the default Rust test runner are not supported, and the standard-library test suite is not yet supported. Do not assume every crate using `std` will compile.

The Rust3DS ecosystem provides target-specific integration, bindings and Cargo tooling. The upstream target guide documents the need for devkitARM-provided target libc and helper crates such as `pthread-3ds` and `shim-3ds` for selected `std` APIs. This makes a practical homebrew path available, but it does not make this Foundation backend implemented.

Use separate status labels:
- **Target exists:** rustc knows the target.
- **Toolchain builds:** pinned compiler/linker/native dependencies produce an artifact.
- **Artifact boots:** the executable starts in a named emulator or physical device.
- **Backend works:** Foundation platform contracts are implemented and tested.
- **Consumer supported:** a representative game/project slice passes the target acceptance criteria.

References:
- [Rust target documentation](https://doc.rust-lang.org/rustc/platform-support/armv6k-nintendo-3ds.html)
- [Rust3DS organization](https://github.com/rust3ds)
- [ctru-rs documentation](https://rust3ds.github.io/ctru-rs/)
- [cargo-3ds](https://github.com/rust3ds/cargo-3ds)

## 🌈 3. Dependency inventory

This is a candidate inventory. Before adding dependencies to the workspace, pin versions/revisions and record their license, toolchain requirements, unsafe/FFI surface, maintenance status and actual target build result.

| Layer | Library/tool | Role | Plan |
|---|---|---|---|
| Rust target | `armv6k-nintendo-3ds` | ARMv6K/Horizon target | Required |
| Toolchain | devkitARM + devkitPro `3ds-dev` | Cross-linker, C toolchain and native 3DS libraries | Required external prerequisite |
| Cargo integration | `cargo-3ds` | Target build/run/test workflow and `.3dsx` packaging | Required for initial workflow |
| System API | `ctru-rs` / crate `ctru` | Safe Rust interface to Horizon services | Required |
| Low-level bindings | `ctru-sys` | Bindings to libctru; isolate unsafe usage | Required underneath/high-level escape hatch |
| `std` compatibility helpers | `pthread-3ds`, `shim-3ds`, and related Rust3DS helper crates | Supply selected libc/pthread APIs needed by portions of `std` | Needed only for the chosen `std` profile; confirm cargo-3ds dependency setup |
| Native system library | `libctru` | Graphics, HID, filesystem, lifecycle and system services | Required underneath |
| GPU API | `citro3d` | PICA200 GPU/rendering interface | Required for accelerated rendering |
| Rust GPU wrappers | `citro3d-rs` | Rust bindings/wrappers around citro3d | Candidate; audit maturity/API coverage |
| 2D helpers | `citro2d` | Sprites, primitives, atlases and text helpers built on citro3d | Recommended if its features fit; C FFI |
| Texture converter | `tex3ds` | Host-side conversion to 3DS texture formats | Required for selected asset pipeline |
| Shader assembler | `picasso` | PICA shader assembly | Optional, only for custom shaders |
| Audio | `ctru::services::ndsp` / NDSP | Hardware DSP and PCM playback | Required for audio-enabled profile |
| Input | `ctru` HID APIs / libctru HID | Buttons, analog controls and touchscreen | Required |
| Storage | `ctru` FS, RomFS, SDMC | Packaged resources, saves and user files | Required |
| Device testing | Rust3DS `test-runner`, `3dslink` | Send/run test artifacts on emulator/hardware | Required validation path |
| Build helpers | devkitPro tools / 3dsxtool | Homebrew executable packaging and launch workflow | Pin exact host tools |

### 🌈 3.1 Shared Rust crates to evaluate

These are not a mandatory dependency bundle. Each crate must build for the selected 3DS target and features before use.

| Crate | Candidate role | Review note |
|---|---|---|
| `glam` | Math | Confirm scalar/features and target compile |
| `bitflags` | Buttons and capability flags | Small shared utility |
| `bytemuck` | Explicit GPU/data buffer layouts | Audit Pod invariants; never cast arbitrary structs |
| `log` | Logging facade | Select a Foundation 3DS logger |
| `serde` | Host-side and portable structured data | Keep format/features lean |
| `postcard` | Compact versioned records/save data | Define schema/versioning first |
| `heapless` | Fixed-capacity queues/collections | Use where measured memory bounds require it |
| `fixed` | Fixed-point experiments | Do not change source-compatible simulation arithmetic without evidence |
| `thiserror` | Typed error definitions | Verify feature set and target build |

Avoid unconditional heavy dependencies. Use Cargo features and target-specific dependency sections. A successful host build is not evidence that a crate works on ARMv6K.

## 🌈 4. The Foundation must support multiple displays

The 3DS has two physical displays with different native properties. They are not one virtual 400 × 480 display.

| Display | Native logical resolution | Capabilities |
|---|---:|---|
| Top | 400 × 240 | 3D-capable models can present distinct left/right stereoscopic views |
| Bottom | 320 × 240 | Touch input |

The top panel's 3D mode uses 400 × 240 pixels per eye (often described as an 800 × 240 panel surface). The bottom display remains 320 × 240 and touch-sensitive. 2DS models do not support stereoscopic presentation.

The low-level libctru graphics API selects a screen and, for the top display, a stereo side when obtaining a framebuffer. Double-buffered framebuffer addresses can change across frame swaps. The backend must follow the native lifecycle and reacquire the correct pointer; raw framebuffer pointers must never escape the backend.

References:
- [Nintendo 3DS hardware specifications](https://csassets.nintendo.com/noaext/image/private/t_KA_PDF/manual-nintendo-3ds-operations-english)
- [Nintendo 3DS family comparison](https://www.nintendo.com/eu/media/downloads/systems_7/nintendo_3ds_24/3DS_Family_PDF_table_enGB.pdf)
- [ctru-sys gfxGetFramebuffer](https://rust3ds.github.io/ctru-rs/crates/ctru_sys/fn.gfxGetFramebuffer.html)

### 🌈 4.1 Proposed neutral display contract

Extend the current `foundation-runtime` contract additively or behind a versioned API. Preserve all existing SDL3 and Canvas 2D consumers.

Conceptual types (not a frozen public API):

```rust
struct DisplayId(u16);

struct DisplayDescriptor {
    id: DisplayId,
    width: u16,
    height: u16,
    touch: bool,
    stereoscopic_views: u8,
}

struct PointerEvent {
    display: DisplayId,
    x: f32,
    y: f32,
    phase: PointerPhase,
}

struct DisplayDrawList {
    display: DisplayId,
    commands: Vec<DrawCommand>,
}
```

Required semantics:
- Discover zero or more displays at host initialization.
- Query native resolution and capabilities per display.
- Associate draw output with a display ID.
- Keep a distinct coordinate transform/viewport per display.
- Route touch/pointer events with the originating display and local coordinates.
- Present all display outputs under a host-defined frame lifecycle.
- Support multiple render updates without implying independent hardware refresh clocks.
- Provide a single-display fallback with no special case required in game logic.

The concrete representation should respect allocation budgets and the existing `FrameOutput`/draw-command API. A game should not need to know if the host has one display, two displays, or a window that can be rearranged.

### 🌈 4.2 Capability model

Add versioned capability identifiers equivalent to:
- `MULTI_DISPLAY`
- `TOUCH_INPUT`
- `STEREOSCOPIC_DISPLAY`
- `MOTION_SENSOR`
- `MICROPHONE_INPUT`
- `CAMERA_CAPTURE`
- `LOCAL_WIRELESS`
- `NFC`
- `PCM_AUDIO`
- `ROMFS_READ_ONLY`
- `REMOVABLE_STORAGE`
- `MODEL_SPECIFIC_CONTROLS`

Capabilities must be detected or configured by the backend, not inferred merely from a generic target triple. New 3DS-only controls/NFC and 2DS stereoscopic absence must be represented accurately. Expose optional services without requiring every game to use them.

## 🌈 5. Backend crate shape

Start with a small number of crates/modules; split public crates only when a second consumer or backend needs the boundary.

Candidate structure:

```text
crates/
  foundation-runtime/       # Existing neutral host/consumer API.
  foundation-platform-3ds/  # ctru-rs lifecycle, HID, FS and capabilities.
  foundation-graphics-3ds/  # citro3d/citro2d drawing and display presentation.
  foundation-audio-3ds/     # NDSP audio adapter.
  foundation-packaging/     # Later 3DS build/profile/resource staging integration.
```

Dependency direction:

```text
StreetChavesRust / ImpossibleEngine compiled project
                       |
                       v
             foundation-runtime API
                       |
                       v
              Foundation 3DS host
            /          |           \\
       Graphics       Audio       Input/FS
       citro3d/2d      NDSP        libctru
```

No dependency flows from Foundation back into either consumer.

## 🌈 6. Graphics and asset strategy

Use the 3DS-native PICA200 graphics stack:
- citro3d for GPU setup, render targets, shaders and hardware drawing;
- citro2d for sprite/texture-atlas/primitive/text helpers where appropriate;
- tex3ds for host-side conversion into target texture formats;
- picasso only when custom PICA shaders are required.

Do not assume SDL, wgpu, winit or Bevy's default renderer is available on this target. Bevy ECS may be evaluated separately without making its renderer mandatory.

The asset pipeline should:
1. preserve canonical source assets and provenance;
2. convert only assets needed by a target build;
3. produce a versioned manifest with stable IDs, dimensions, formats and hashes;
4. place immutable resources in RomFS and user data/saves in SDMC/FS;
5. provide smaller variants when memory measurements justify them;
6. keep license review separate from conversion.

## 🌈 7. Audio, input and storage

### 🌈 Audio

Use NDSP through ctru-rs as the initial audio host. Start with bounded PCM playback and a Foundation-owned semantic audio request/mixer contract.

NDSP requires DSP firmware extracted from the user's own console. libctru commonly expects `sdmc:/3ds/dspfirm.cdc`. Never commit, bundle, fetch or redistribute the firmware. Provide a clear missing-firmware diagnostic and allow a silent mode for graphics/input smoke testing.

### 🌈 Input

Normalize:
- button down/held/up edges;
- analog stick axes with documented calibration/dead-zone policy;
- touch begin/move/end with display ID and display-local coordinates;
- optional model-specific controls behind capability flags.

Native HID identifiers, polling and ctru types stay inside the platform backend.

### 🌈 Storage

- RomFS: immutable packaged resources.
- SDMC/FS: configuration, user saves, logs and optional user content.
- Save records: versioned, bounded and validated.
- Never expose raw device paths as a requirement in the game/runtime API.

### 🌈 Optional 3DS services

Motion sensors, microphone, camera, local wireless and NFC are optional capabilities. They must not be mandatory for the first backend slice. StreetPass-inspired asynchronous exchange is a later feasibility study; do not depend on SpotPass or internet features.

Nintendo ended internet-dependent online features for 3DS software on 2024-04-08; Nintendo explicitly says StreetPass local communication remains available and SpotPass features relying on online communication do not. Foundation should therefore prioritize local/offline use and treat any StreetPass homebrew access as unverified until proven.

Reference: [Nintendo support: 3DS online-service discontinuation](https://pt-americas-support.nintendo.com/app/answers/detail/a_id/63230/p/605/c/950).

## 🌈 8. Build and packaging plan

Initial homebrew deliverable: `.3dsx`. Do not require `.cia` creation or signed retail-style distribution for the first milestone.

Required pinned prerequisites:
- Rust nightly and `armv6k-nintendo-3ds`;
- devkitARM/devkitPro and native libraries;
- cargo-3ds;
- host-side texture/shader tools as used;
- a named emulator and physical 3DS device for validation.

The eventual Foundation build profile should verify tools, compile the consumer, stage target assets and manifests, invoke the pinned 3DS build/package workflow and record tool versions, commands, source revision and artifact hashes. Desktop and WASM builds must not acquire 3DS-only dependencies.

## 🌈 9. Implementation roadmap

1. **Toolchain proof:** compile a minimal Rust `.3dsx`; boot on a named emulator and physical 3DS.
2. **Dual-display proof:** render different patterns on top and bottom, confirm native dimensions, validate buffer lifecycle, read touch coordinates.
3. **Input/audio/storage proof:** normalize controls, test touch, initialize NDSP with user-provided firmware, read RomFS and write a save fixture to SDMC.
4. **Neutral API extension:** implement display discovery, per-display drawing, touch routing and capability queries without breaking existing SDL3/Canvas hosts.
5. **Consumer slice:** run a small StreetChavesRust scene using both screens and Foundation-only host services.
6. **Second consumer proof:** export a small ImpossibleEngine compiled project through the same backend after its compiler/runtime contract supports the needed features.
7. **Optimization:** measure RAM, VRAM, CPU/GPU time, frame pacing, asset sizes, audio buffering and save reliability.

## 🌈 10. Definition of done

**Experimental backend:** reproducible build boots and displays independent output on both screens with working basic input.

**Implemented backend:** the platform contracts are consumed by a game/project; top/bottom displays, touch, audio, resources, saving, lifecycle and capability fallback pass documented tests on a named emulator and physical hardware; memory/performance budgets and known limitations are published.

A compiler output or emulator screenshot alone does not establish Foundation support.

## 🌈 11. Bevy relationship

Bevy remains optional. ECS/scheduling can be evaluated for headless or target-independent runtime logic. The 3DS graphics backend initially uses native PICA200 libraries; do not pull Bevy's desktop renderer, wgpu, windowing or UI features into the 3DS target unless a separate proof establishes compatibility. Foundation must remain usable by plain Rust consumers.

## 🌈 12. External references

- [Rust target: armv6k-nintendo-3ds](https://doc.rust-lang.org/rustc/platform-support/armv6k-nintendo-3ds.html)
- [Rust3DS organization](https://github.com/rust3ds)
- [ctru-rs source](https://github.com/rust3ds/ctru-rs) and [API documentation](https://rust3ds.github.io/ctru-rs/)
- [cargo-3ds](https://github.com/rust3ds/cargo-3ds)
- [citro3d-rs](https://github.com/rust3ds/citro3d-rs)
- [libctru](https://github.com/devkitPro/libctru)
- [citro3d](https://github.com/devkitPro/citro3d)
- [citro2d](https://github.com/devkitPro/citro2d)
- [tex3ds](https://github.com/devkitPro/tex3ds)
- [3DS examples](https://github.com/devkitPro/3ds-examples)

Review current release versions, revisions, licenses, native dependencies and actual target compatibility before enabling or vendoring any package.
