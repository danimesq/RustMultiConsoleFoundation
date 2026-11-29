#🌈 Atari 2600 ROM backend and multiPong integration

Status: architecture and implementation plan, 29 November 2026. No Atari 2600 Foundation backend, multiPong ROM, or physical-console validation is claimed by this document.

##🌈 Goal

Add an Atari 2600 output to the Foundation's Pong conformance workload without changing the existing platform-neutral game rules or regressing the native, WebAssembly and Nintendo 3DS paths.

The ImpossibleEngine project is the authoring/editor-facing definition of Pong. Foundation multiPong is the conformance consumer and executable reference for Foundation APIs and target compilers. Both must share the same semantic rules and deterministic test fixtures; they must not drift into two unrelated Pong implementations.

The key authoring promise is that developers describe objects, sprite frames, animation, input and game behavior. They do not write TIA register sequences or hand-time every scanline. Foundation owns the target lowering, resource allocation, scanline scheduling, kernel generation, ROM layout and diagnostics.

##🌈 Current repository state

The current Foundation main branch has a detailed multiPong architecture/research document, but that document explicitly says multiPong has not yet been implemented or validated. The repository currently exposes runtime/platform code and packaging adapters, not an executable Pong game. The ImpossibleEngine main branch likewise has no tracked runnable Pong project in its current tree.

Treat this document as a technical decision and implementation plan, not a completion report. Add a runnable reference game and record per-target evidence before updating support claims.

##🌈 Shared game contract

Keep the following layers distinct:

1. **Portable simulation:** deterministic game state, paddle movement, ball movement, collision, scoring, serving/reset rules, match states and fixed-step updates. No hardware registers, SDL handles, DOM callbacks or 3DS SDK types.
2. **Normalized input:** map keyboard, gamepad, browser input and console controls to a small set of semantic actions.
3. **Render intent:** logical objects and primitive intents such as paddle, ball, court, divider and score glyphs. Preserve stable object IDs, dimensions, transforms, z-order, visibility and animation/frame intent.
4. **Audio intent:** collision, score, serve and menu events. A target may synthesize an equivalent sound, use a target-specific effect, or report audio as unavailable.
5. **Target capability analysis:** compare requested output with hardware limits and actual backend implementation status.
6. **Target lowering:** convert the same semantic game and render intent into each target's native assets, code and presentation path.
7. **Build manifest and conformance:** record the toolchain, profile, source hashes, transformations, resource budgets, artifacts, diagnostics and validation status.

The ImpossibleEngine Pong project should be the authored project fixture. Foundation multiPong should consume the same rules or generated semantic contract and pass the same golden tests. Shared fixtures should cover input sequences and expected state snapshots for movement, collision, scoring, serve/reset and match-state transitions.

Do not make the platform-neutral core depend on Bevy, Rapier, SDL, Web APIs, the 3DS SDK, TIA, PPU, VIC-II or any emulator. A target-specific adapter may use its own SDK and internal renderer.

##🌈 Atari 2600 hardware model and authoring contract

Atari 2600 is not a tilemap target. The TIA exposes two player objects, two missiles, a ball and a playfield, while gameplay code must feed graphics in sync with the television beam. The console has no conventional framebuffer. Consequently, a generic modern sprite atlas cannot simply be uploaded to video memory.

The creator-facing source remains high level:

- Import ordinary source images and animation frames.
- Preserve logical sprite dimensions, frame duration, pivot/hotspot and object identity.
- Provide optional Atari-specific frame/palette variants when automatic conversion would damage the intended art.
- State conservative scene budgets and visual priorities where automatic scheduling needs guidance.
- Never require per-scanline Assembly in the game project or editor.

The Foundation asset and render compilers must perform the target-specific work:

- Convert source art into TIA-compatible player bit patterns, ball data and playfield bitfields.
- Map logical objects to P0/P1, missile objects, ball and playfield roles where possible.
- Analyze vertical overlap and horizontal placement before choosing a representation.
- Schedule reuse/multiplexing when it can preserve the requested scene within the cycle and visual budget.
- Generate or select a verified kernel template and the data tables it consumes.
- Account for WSYNC, horizontal positioning, visible scanlines, VBLANK/overscan work, RAM use, ROM capacity and video standard.
- Emit diagnostics that identify the logical objects and scanline ranges affected by a conflict.

The generated ROM still contains scanline-critical code. The developer simply does not author it. Foundation may use carefully tested hand-written Assembly templates, generated 6502 instructions, Rust MOS/LLVM-MOS or a hybrid approach behind the target interface. The backend must prove cycle behavior through tests and emulator/hardware validation; source-level abstraction does not make TIA timing disappear.

Automatic multiplexing must not be advertised as unlimited sprites. Some scenes cannot be represented without flicker, movement restrictions, reduced animation, alternate artwork or a changed composition. In those cases report a concrete diagnostic and suggested remedies; never silently drop an object or claim a successful build.

Atari's profile should report TIA-object pressure, playfield use, color limitations, available RAM, ROM usage, scanline scheduling feasibility, video standard and any multiplexing/flicker trade-off. A conventional tile-count metric does not describe Atari 2600 capacity.

##🌈 The Rust Pong ROM generator as a case study

The external [sl4ureano/pong2600_rust](https://github.com/sl4ureano/pong2600_rust) repository is useful evidence for a Rust-based host-side ROM-generation approach.

The inspected source tree contains:

- A small Rust assembler with labels and absolute/relative fixups.
- TIA/RIOT register constants.
- Separate emitted-code modules for the reset/frame flow, visible game kernel, splash screen, AI, physics, audio and tables.
- A host executable that assembles the modules and writes a 4 KiB ROM file.

The README describes the output as a 4 KiB NTSC Atari 2600 ROM. This is a useful implementation shape for a Foundation build tool: Rust runs on the host and emits the machine code and cartridge image. It is not evidence that the Foundation runtime can be linked unchanged to a 6507 target.

The repository is not a drop-in multiPong backend:

- Its physics and game behavior are emitted directly as 6502 instructions and use TIA memory/register conventions.
- Its kernel intentionally contains scanline-specific code. That is exactly the detail that must be hidden from ImpossibleEngine authors, not copied into the shared game core.
- Its game-specific structure should be translated into a target backend that consumes the Foundation's portable game/render contract.
- The README claims MIT, but the inspected root tree has no LICENSE file and GitHub repository metadata reports no detected license. Do not copy/vendor it or add it as a dependency until the author confirms the license and the exact revision's terms.
- Its Cargo manifest declares edition 2026. The current official Rust editions reference lists 2015, 2018, 2021 and 2024. Verify/fix the manifest against a pinned supported toolchain before using it as a reproducible build dependency.

Until license and build reproducibility are resolved, use the repository as an architecture reference only. Implement the Foundation backend independently and preserve the external link/attribution in research notes.

##🌈 Candidate toolchain strategy

Evaluate two complementary implementation routes rather than committing prematurely:

- **Host-side Rust ROM generator:** Rust code on the build host converts game/render IR into 6502 machine code, resolves labels, lays out the ROM and validates vectors/bounds. This is closest to the inspected Pong generator and keeps the TIA kernel under explicit Foundation control.
- **Rust MOS / LLVM-MOS:** investigate compiling a restricted no_std Rust target to the MOS 6502 family. It may be useful for portable logic or backend subsystems, but it does not supply a TIA-aware renderer, cycle-scheduled kernel, cartridge profile or tested Atari 2600 runtime by itself.

A hybrid is plausible: keep complex resource analysis/code generation on the host, use a compiler/toolchain for selected runtime routines, and use verified Assembly kernels where deterministic instruction timing is essential. Benchmark and validate an actual Pong ROM before selecting the production route.

Suggested internal Foundation boundary: an Atari target compiler accepts the shared game/render/resource IR plus an explicit Atari profile, returns a ROM artifact and a structured report, and never leaks TIA-specific structs into the portable runtime API. The exact Rust trait and crate name should be defined when implementation starts; do not freeze a speculative public API in documentation alone.

##🌈 NES and Commodore 64: related CPU family, separate targets

NES and Commodore 64 are explicitly in the Foundation's planned console scope, but they must not reuse Atari 2600's graphics scheduler.

- **NES:** the 2A03/2A07 combines a 6502-family CPU core with APU and I/O responsibilities; graphics are handled by the PPU. A usable backend also needs OAM/sprite handling, palettes, nametables, mapper/cartridge layout, memory planning and NTSC/PAL timing. Rust MOS is a candidate compiler route, not a complete NES SDK.
- **Commodore 64:** its 6510 CPU is object-code compatible with the 6502 family, but the machine has a distinct VIC-II renderer, SID audio, CIA I/O, 64 KiB address-space/banking model and program/cartridge formats. It needs C64-specific graphics, audio, memory and loader pipelines.
- **Atari 2600:** the 6507/TIA/RIOT model is distinct again and requires a beam-synchronized renderer and ROM-generation flow.

Reuse a MOS-family assembler or compiler component only where its ISA/ABI behavior is actually shared. Keep CPU startup, memory maps, graphics, sound, timing, controller and packaging layers target-specific.

##🌈 Target/build matrix for multiPong

| Target | Foundation path | Status policy |
|---|---|---|
| Native desktop | Portable simulation + native Foundation host | Existing host capability is not game validation; run the Pong sample and record gameplay tests |
| WebAssembly | Portable simulation + Foundation Web build/browser host | Record browser startup, scaling, input, audio and package evidence |
| Nintendo 3DS | Portable simulation + 3DS Horizon adapter and packaging pipeline | Separately record compilation, emulator launch, physical device and dual-screen/input results |
| Atari 2600 | New compiler/ROM generator, TIA asset lowering and scanline kernel scheduler | Planned until a ROM builds, runs in Stella, passes Pong conformance and is hardware-tested |
| NES | Future NES CPU/PPU/APU/mapper toolchain and asset pipeline | Planned research target; no Atari backend reuse |
| Commodore 64 | Future 6510/VIC-II/SID/CIA toolchain and asset pipeline | Planned research target; no Atari backend reuse |

The same gameplay rules do not imply identical presentation. Each target may use its own layout, sprite variant, score representation, sound synthesis and input mapping, provided the semantic rules and conformance fixtures remain aligned.

##🌈 Implementation phases

1. **Game baseline:** locate/add the ImpossibleEngine Pong project, implement the portable simulation core, and turn the Foundation multiPong decision into a runnable native reference with deterministic tests.
2. **Existing target regression:** route the same core to Native and Web. Add the 3DS game adapter against the existing Foundation platform API and validate the final homebrew artifact. Preserve current native/Web/3DS platform code.
3. **Atari profile and diagnostics:** define verified NTSC/PAL profiles, memory/ROM budgets, TIA object capacities, capability statuses and machine-readable asset/render diagnostics.
4. **Atari asset lowering:** convert a deliberately small Pong asset set into TIA player/playfield/audio data. Add golden tests for conversion, object mapping and resource accounting.
5. **Atari render compiler:** create and test a small family of TIA kernel templates; implement schedule analysis and safe fallback/error behavior. No scanline authoring in the game.
6. **Atari ROM build:** emit the first 4 KiB NTSC Pong ROM. Validate ROM size, vector placement, branch ranges, cycle/timing assumptions, input, scoring and sound in Stella; record physical-console validation separately.
7. **NES and C64 follow-ups:** implement independent target profiles, asset formats, low-level runtimes and packaging. Reuse semantic/game fixtures, not Atari-specific code.

##🌈 Validation gates

For every target, record the exact toolchain/profile, build command, artifact, build log, runtime host, emulator/device and validation level. Use separate labels:

- **Planned:** architecture and work items recorded.
- **Compiles:** target build completes reproducibly.
- **Emulator-tested:** game boots and reaches an interactive match in the named emulator.
- **Hardware-tested:** game is exercised on the physical target.
- **Conformant:** deterministic game tests and target gameplay checks pass, with known differences documented.

For Atari 2600, additionally validate ROM bounds/vectors, TIA write timing, scanline count, frame timing, resource schedule and absence of unexplained flicker. Do not infer a correct game from a successful ROM build.

##🌈 References

- [ImpossibleEngine built-in Pong cross-target plan](https://github.com/danimesq/ImpossibleEngine/blob/main/docs/BUILTIN-PONG-MULTITARGET-PLAN.md)
- [Rust Atari 2600 Pong ROM generator](https://github.com/sl4ureano/pong2600_rust)
- [Rust MOS / LLVM-MOS](https://www.llvm-mos.org/wiki/Rust)
- [NES 2A03 reference](https://www.nesdev.org/wiki/2A03)
- [Commodore 64 VIC-II technical reference](https://github.com/martinpiper/C64Docs/blob/master/VIC/vic-ii.txt)
- [Commodore 64 memory map reference](https://github.com/bdgscotland/c64-kb/blob/main/docs/hardware/c64-memory-map.md)
