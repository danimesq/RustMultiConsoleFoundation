# RustMultiConsoleFoundation

A reusable Rust game-development foundation for native, web, legacy desktop, and classic-console targets. The Foundation owns platform integration and packaging. Consumer projects own their game rules, data model, generated gameplay code, and presentation intent.

## 🌈 Runtime API and native SDL3 host

The `foundation-runtime` crate contains a platform-neutral consumer API, an optional **native SDL3 host**, and a browser **Canvas 2D + WebAudio host** for `wasm32-unknown-unknown`. The native host opens a window, accepts normalized input, uploads RGBA textures, executes renderer-neutral draw commands, loads WAV clips and plays audio through a Foundation-owned PCM mixer. The browser host consumes the same draw/audio requests using Canvas 2D and WebAudio; WebGL is intentionally deferred.

Run the native host proof:

```sh
cargo run -p foundation-runtime --example native_sdl3_host --features native-sdl3
```

Consumers depend on Foundation contracts, not SDL, browser or console SDK types. The consumer owns gameplay and converts its state into `FrameOutput`; Foundation polls input, presents draw commands, dispatches audio and reports platform capabilities.

- Runtime API and service boundaries: [foundation-runtime API](docs/foundation-runtime-api.md)
- Generated consumer contract: [consumer runtime integration](docs/consumer-runtime-integration.md)
- Native SDL3 host details: [native SDL3 host](docs/native-sdl3-host.md)
- Example source: `crates/foundation-runtime/examples/native_sdl3_host.rs`
- Platform-neutral tests: `cargo test -p foundation-runtime`
- Full host tests: `cargo test --workspace --features foundation-runtime/native-sdl3`
- WASM Canvas 2D + WebAudio host: `cargo check -p foundation-runtime --target wasm32-unknown-unknown --features web-canvas`

## 🌈 Packaging

The Foundation includes reusable packaging adapters for native installers, WebAssembly publishing, and Nintendo 3DS homebrew images.

### Windows NSIS installer

1. Build the consumer executable.
2. Copy `Packager.windows.example.toml` to `Packager.toml` in the consumer project.
3. Set product metadata, executable name and paths.
4. Install the required platform tools, including NSIS.
5. Run from the consumer project root:

```sh
cargo run -p foundation-packaging -- --config Packager.toml
```

Cargo Packager does not compile the consumer automatically: the game build must finish before packaging.

### WebAssembly browser build

Foundation owns a source-driven Web build. It compiles a consumer Rust crate, generates JavaScript/WASM glue and an HTML shell, stages resources, and writes a deployable directory plus an optional ZIP archive.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
cargo run -p foundation-packaging --bin foundation-web-build -- --config FoundationWebBuild.toml
```

See [Foundation WebAssembly export and browser runtime](docs/web-canvas2d-webaudio.md).

### Nintendo 3DS homebrew packages

Foundation owns the shared CCI/CIA packaging stage used after a consumer has been compiled for Horizon:

- `.3dsx`: produced by `cargo-3ds build`.
- `.3ds`: test-target CCI/NCSD image generated through Foundation + Makerom.
- `.cia`: installable test-target Home Menu package generated through Foundation + Makerom.

```sh
cargo run -p foundation-packaging --bin foundation-3ds-packager -- --config Foundation3dsPackage.toml
```

The configuration supplies the consumer ELF, staged RomFS directory, optional SMDH/BNR metadata, and output directory. A test-target `.3ds` is **not** a retail-signed Nintendo game card. See [Nintendo 3DS CCI/CIA packaging](docs/nintendo-3ds-cci-cia-packaging.md).

## 🌈 Nintendo 3DS platform

The optional `foundation-platform-3ds` crate provides a Horizon host with dual-display BGR8 software rendering, normalized input, RomFS mounting and NDSP PCM playback through LINEAR wave buffers. The dual-screen smoke example conditionally plays a diagnostic beep when DSP firmware is available. Physical-console testing, PICA200 acceleration and broader hardware capability detection remain separate validation tracks.

## 🌈 Documentation

- [Runtime API](docs/foundation-runtime-api.md)
- [Consumer runtime integration](docs/consumer-runtime-integration.md)
- [Native SDL3 host](docs/native-sdl3-host.md)
- [Multi-console architecture and scope](docs/multi-console-foundation.md)
- [Nintendo 3DS CCI/CIA packaging](docs/nintendo-3ds-cci-cia-packaging.md)
- [Nintendo 3DS backend](docs/nintendo-3ds-backend.md)
- [Target platform and toolchain matrix](docs/target-platform-matrix.md)
- [Asset pipeline and target capability profiles](docs/asset-and-capability-pipeline.md)
- [Multi-console implementation roadmap](docs/multiconsole-roadmap.md)
- [ImpossibleEngine compiler boundary](docs/impossible-engine-architecture.md)
- [Bevy integration strategy](docs/bevy-integration-strategy.md)

## 🌈 Scope

Foundation is reusable infrastructure, not a catalogue of game implementations. It must not contain per-project crates such as `foundation-multipong`, hard-code a project's object model, or translate ImpossibleEngine Event Sheets. Those responsibilities belong to the authoring/compiler project. Foundation consumes the generated Rust program through stable runtime contracts and supplies target-specific hosts, capabilities, and packaging.
