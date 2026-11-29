#🌈 Consumer runtime integration contract

This document defines the boundary between a generated Rust game and RustMultiConsoleFoundation. It is intentionally independent of any one game, editor, or project format.

##🌈 Responsibilities

A consumer owns its own semantic/game layer:

- Project-specific data structures and state.
- Gameplay rules, event ordering, conditions, actions, timers and collision decisions.
- Mapping authored objects and assets into consumer state.
- Producing ordered rendering and audio intents.

Foundation owns platform integration:

- Monotonic time and frame coordination.
- Normalized keyboard, pointer and player input.
- Window/display lifecycle and presentation.
- Backend-neutral draw commands and texture registration.
- Audio device integration and clip registration.
- Capability reporting, pause/input reset and target packaging.

Foundation must not parse an editor's source project, interpret its Event Sheets, or contain one crate per consumer game.

##🌈 Stable host boundary

The current public consumer-facing contract is in `foundation-runtime`:

- `RuntimeConfig`: title, logical dimensions and scaling preference.
- `RuntimeHost`: capabilities, monotonic clock, normalized input, presentation and audio dispatch.
- `FrameContext`: frame number, elapsed time, delta and `InputSnapshot`.
- `InputSnapshot` / `PlayerInputSnapshot`: normalized host input.
- `FrameOutput`: ordered `DrawCommand` values and semantic `AudioRequest` values.
- `TextureRegistrar` / `AudioClipRegistrar`: host-owned opaque resource handles.

A consumer's update function should be a pure boundary from host context to consumer state and frame intents wherever practical:

```rust
use foundation_runtime::{FrameContext, FrameOutput};

pub trait ConsumerGame {
    fn update(&mut self, frame: &FrameContext) -> FrameOutput;
}
```

The trait above is an illustrative consumer-side interface, not an additional mandatory Foundation trait. The existing `Runtime::step` accepts an update callback directly.

##🌈 Platform selection

Consumers select a target through build configuration and Foundation packaging adapters. Game logic must not import SDL types, browser DOM types, libctru types, or a console SDK. Host-specific code belongs in target adapters or thin generated entrypoints, never in the semantic model.

- Native desktop: `foundation-runtime` with `native-sdl3`.
- Browser: `foundation-runtime` with `web-canvas` on `wasm32-unknown-unknown`.
- Nintendo 3DS: `foundation-platform-3ds` on the Horizon target; use `MultiDisplayRuntimeHost` when the consumer needs both LCDs.
- Other console backends: add reusable host/platform support here only when the corresponding platform contract and validation exist.

##🌈 Conformance and boundaries

A target build is not a gameplay test. Record these separately:

1. Consumer source generated.
2. Generated Rust compiled against the public Foundation API.
3. Target-specific consumer binary linked.
4. Binary launched on an emulator or physical device.
5. Input, rendering, audio and lifecycle tested on that target.

Never promote a compile-only result to a launch/gameplay validation claim.
