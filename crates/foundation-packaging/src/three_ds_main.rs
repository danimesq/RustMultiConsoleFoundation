//! CLI for Foundation-owned Nintendo 3DS CCI/CIA packaging.
use std::error::Error;
use std::io;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("foundation-3ds-packager: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let mut config = PathBuf::from("Foundation3dsPackage.toml");
    while let Some(argument) = args.next() {
        if argument == "--help" || argument == "-h" {
            println!("foundation-3ds-packager --config <Foundation3dsPackage.toml>");
            return Ok(());
        }
        if argument == "--config" || argument == "-c" {
            config = args.next().map(PathBuf::from).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "--config requires a path")
            })?;
            continue;
        }
        return Err(io::Error::new(io::ErrorKind::InvalidInput,
            format!("unknown argument: {}", argument.to_string_lossy())).into());
    }
    let config = foundation_packaging::three_ds::load_3ds_config(config)?;
    let outputs = foundation_packaging::three_ds::package_3ds_images(&config)?;
    println!("Created test-target CCI: {}", outputs.cci.display());
    println!("Created test-target CIA: {}", outputs.cia.display());
    Ok(())
}
