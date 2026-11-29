# RustMultiConsoleFoundation

A reusable Rust game-development foundation for exploring native, web, legacy desktop, and classic-console targets. The project focuses on shared game logic with target-specific runtimes, renderers, assets, and build pipelines.

## 🌈 Runtime API and native SDL3 host

The `foundation-runtime` crate contains a platform-neutral consumer API, an optional **native SDL3 host**, and a browser **Canvas 2D + WebAudio host** for `wasm32-unknown-unknown`. The native host opens an actual window, accepts normalized keyboard input, uploads RGBA textures, executes renderer-neutral draw commands, loads WAV clips and plays audio through a Foundation-owned PCM mixer. The browser host consumes the same draw/audio requests using Canvas 2D and WebAudio, including browser-native audio decoding and alternate packaged encodings; WebGL is intentionally deferred.

Run the native proof application:

```sh
cargo run -p foundation-runtime --example native_sdl3_host --features native-sdl3
```

The demo opens a logical 400×300 pixel-art window, renders a texture and plays a tone when player one presses Z. Escape closes the window.

- Runtime API and service boundaries: [foundation-runtime API](docs/foundation-runtime-api.md)
- Native SDL3 host details: [native SDL3 host](docs/native-sdl3-host.md)
- Example source: `crates/foundation-runtime/examples/native_sdl3_host.rs`
- Platform-neutral tests: `cargo test -p foundation-runtime`
- Full host tests: `cargo test --workspace --features foundation-runtime/native-sdl3`
- WASM core compile check: `cargo check -p foundation-runtime --target wasm32-unknown-unknown`
- WASM Canvas 2D + WebAudio host: `cargo check -p foundation-runtime --target wasm32-unknown-unknown --features web-canvas`
- Browser host contract and manifest: [Canvas 2D + WebAudio guide](docs/web-canvas2d-webaudio.md)

Consumers depend on Foundation types and the optional `native-sdl3` feature. They do not import SDL types, create a second window, or implement a competing device callback. The game continues to own gameplay rules and source-specific asset interpretation.

## 🌈 Packaging

The Foundation includes a Rust packaging adapter powered by [Cargo Packager](https://github.com/crabnebula-dev/cargo-packager). It exposes Foundation-owned CLIs and library APIs for native installers, WebAssembly publishing, and Nintendo 3DS homebrew images.

### Windows NSIS installer

1. Build the game executable for the intended Windows target.
2. Copy `Packager.windows.example.toml` to `Packager.toml` in the game project.
3. Set the product metadata, executable name, and paths in `Packager.toml`.
4. Install the required platform packaging tools, including NSIS.
5. From the game project root, run:

```sh
cargo run -p foundation-packaging -- --config Packager.toml
```

The generated installer is written to the configured `out-dir`. Cargo Packager does not compile the game automatically in this integration: the game build must finish before packaging begins.

### WebAssembly browser build

Foundation owns a source-driven Web build. It compiles the consumer's Rust source, generates JavaScript/WASM glue and an HTML shell, stages resources, and writes a deployable directory plus an optional ZIP archive.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
cargo run -p foundation-packaging --bin foundation-web-build -- --config FoundationWebBuild.toml
```

See [Foundation WebAssembly export and browser runtime](docs/web-canvas2d-webaudio.md).

### Nintendo 3DS homebrew packages

Foundation now owns the shared CCI/CIA packaging stage used after Rust3DS compilation:

- `.3dsx`: produced by `cargo-3ds build`, remains independently usable.
- `.3ds`: test-target CCI/NCSD image generated through Foundation + Makerom.
- `.cia`: installable test-target Home Menu package generated through Foundation + Makerom.

```sh
cargo run -p foundation-packaging --bin foundation-3ds-packager -- --config Foundation3dsPackage.toml
```

The configuration supplies the target ELF, staged RomFS directory, optional SMDH/BNR metadata, and output directory. Foundation creates the RomFS archive with dnasdw/3dstool, generates the homebrew RSF, invokes Makerom for both formats, and validates the outputs. A test-target `.3ds` is **not** a retail-signed Nintendo game card. See [Nintendo 3DS CCI/CIA packaging](docs/nintendo-3ds-cci-cia-packaging.md) and [Nintendo 3DS first build](docs/nintendo-3ds-first-build.md).

## 🌈 Nintendo 3DS platform

The optional `foundation-platform-3ds` crate provides a Horizon host with dual-display BGR8 software rendering, normalized input, RomFS mounting and NDSP PCM playback through LINEAR wave buffers. The dual-screen smoke conditionally plays a diagnostic beep when DSP firmware is available. Physical-console testing, PICA200 acceleration and broader hardware capability detection remain separate validation tracks.

## 🌈 Documentation

- [Rust Gaming Eclipse: shared architecture and integration contract](docs/rust-gaming-eclipse.md)
- [Foundation runtime API](docs/foundation-runtime-api.md)
- [Native SDL3 host](docs/native-sdl3-host.md)
- [Multi-console foundation: architecture and scope](docs/multi-console-foundation.md)
- [Nintendo 3DS CCI/CIA packaging](docs/nintendo-3ds-cci-cia-packaging.md)
- [Nintendo 3DS backend and multi-display plan](docs/nintendo-3ds-backend.md)
- [Nintendo 3DS first build](docs/nintendo-3ds-first-build.md)
- [Multi-backend platform abstraction and target-specific SDL selection](docs/multi-backend-platform-abstraction.md)
- [Reproducible builds: architecture and implementation plan](docs/reproducible-builds-plan.md)
- [Target platform and toolchain matrix](docs/target-platform-matrix.md)
- [Asset pipeline and target capability profiles](docs/asset-and-capability-pipeline.md)
- [Legacy Windows: Rust and SDL compatibility](docs/legacy-windows-sdl-rust.md)
- [Multi-console implementation roadmap](docs/multiconsole-roadmap.md)
- [Byte-perfect ROM reconstruction and C-to-Rust research](docs/byte-perfect-rom-reconstruction.md)
- [Impossible Engine compiler architecture](docs/impossible-engine-architecture.md)
- [Built-in multiPong reference game and Rust Pong research](docs/builtin-multipong-reference.md)
- [Atari 2600 ROM backend and multiPong integration](docs/atari2600-pong-backend.md)
- [Bevy integration strategy](docs/bevy-integration-strategy.md)

## 🌈 Research status

The Foundation has one executable native desktop backend, a browser host, an initial Nintendo 3DS Horizon host and target-specific packaging adapters. Physical 3DS execution, PICA200 acceleration, and support for other console platforms remain separate validation tracks. An implemented backend or packager does not imply that every target is production-ready.
