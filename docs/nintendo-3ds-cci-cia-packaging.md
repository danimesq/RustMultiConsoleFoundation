# 🌈 Nintendo 3DS CCI/CIA packaging

Foundation owns the packaging stage shared by consumers such as StreetChavesRust and ImpossibleEngine. Rust compilation remains a separate cargo-3ds step; the packaging adapter consumes its Horizon ELF and the same staged RomFS directory used by the .3dsx build.

## 🌈 Output formats

| Artifact | Producer | Purpose |
|---|---|---|
| .3dsx | Rust3DS cargo-3ds build | Homebrew Launcher executable. |
| .3ds | Foundation + Makerom (-f cci -target t) | Test-target CCI/NCSD container, not a retail-signed game card. |
| .cia | Foundation + Makerom (-f cia -target t) | Installable test-target Home Menu package for a compatible homebrew environment. |

The .3dsx remains independently usable if Makerom packaging fails. CCI/CIA are additional outputs, not replacements. A test-target .3ds is not a retail-signed cartridge image.

## 🌈 Configuration

Create Foundation3dsPackage.toml in the consumer project:

~~~toml
binary_name = "my-game"
elf = "target/armv6k-nintendo-3ds/release/my-game"
romfs_dir = "romfs"
output_dir = "dist/3ds-images"
makerom = "makerom"
three_ds_tool = "3dstool"
smdh = "target/armv6k-nintendo-3ds/release/my-game.smdh"
banner = "assets/3ds/banner.bnr"
title = "My 3DS Homebrew"
company_code = "00"
product_code = "CTR-P-MYGM"
unique_id = "0x0409"
~~~

Paths are resolved relative to the configuration file. The RomFS directory must contain the consumer's staged resources, including romfs/game/Dados/Recursos.ini for the StreetChavesRust consumer.

## 🌈 Build and package

First build the consumer with Rust3DS:

~~~sh
cargo +nightly 3ds build --bin my-game --features nintendo-3ds --release
~~~

Then create both additional formats through Foundation:

~~~sh
cargo run -p foundation-packaging --bin foundation-3ds-packager -- --config Foundation3dsPackage.toml
~~~

Foundation creates the RomFS binary with dnasdw/3dstool, generates a homebrew RSF, invokes Makerom for CCI and CIA, and validates that both outputs are non-empty.

## 🌈 Prerequisites

- Rust3DS cargo-3ds, nightly Rust and devkitARM for the .3dsx/ELF build.
- devkitPro 3ds-dev and 3dsxtool for the normal .3dsx flow.
- dnasdw/3dstool for the RomFS archive.
- 3DSGuy/Project_CTR Makerom for CCI/CIA containers.

3dsxtool and dnasdw/3dstool are different tools and are not interchangeable.

## 🌈 Ownership boundary

The game/editor owns its project model, source assets, resource selection and target metadata. Foundation owns shared packaging orchestration, RomFS archive creation, RSF generation, Makerom invocation, output validation and diagnostics. Consumers should not maintain duplicate CCI/CIA packaging scripts.

Physical-console boot/install validation remains a separate acceptance gate. CI packaging success proves artifact creation, not hardware compatibility.
