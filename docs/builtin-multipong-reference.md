#🌈 multiPong belongs to the consumer project

**Architecture decision (2026-11-29):** multiPong is an ImpossibleEngine sample project and compiler conformance fixture. It is not a built-in Foundation game and must not be implemented as a Foundation workspace crate.

##🌈 Ownership

- **ImpossibleEngine** owns the editable `.ieproj`, object types, layouts, Event Sheets, semantic analysis, intermediate representation and Rust code generation.
- **Generated consumer crate** owns the project's compiled state machine, gameplay rules, object updates, collision decisions and presentation commands.
- **RustMultiConsoleFoundation** owns platform-neutral runtime contracts, host adapters, capabilities, target profiles, toolchains and packaging.
- **Target backends** translate Foundation-facing draw/input/audio/resource operations into SDL3, browser APIs, Horizon services or another platform SDK.

The Foundation must not know that a consumer is Pong, Flappy Madruga, Street Chaves, or any other named game. Adding a game must not add another game-specific crate to this workspace.

##🌈 What Pong can validate

Pong remains a useful small conformance fixture because it exercises input, deterministic updates, drawing, timing, audio and packaging without a large content pipeline. Its source and generated output belong to ImpossibleEngine's test/example tree.

A successful Foundation host test validates only the host/runtime path. It does not prove the consumer's gameplay compiler, generated rules, asset conversion, or physical-device behavior.

##🌈 Non-goals for this repository

- No `foundation-multipong` crate or per-game executable.
- No `.ieproj` parser or Event Sheet compiler.
- No Pong-specific collision, scoring, menu, CPU opponent, or win-condition logic.
- No project-name or game-ID checks in Foundation build scripts.

The public integration surface is documented in [Consumer runtime integration](consumer-runtime-integration.md).
