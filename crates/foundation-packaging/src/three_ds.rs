//! Foundation-owned Makerom packaging for Nintendo 3DS homebrew images.

use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreeDsPackageConfig {
    pub binary_name: String,
    pub elf: PathBuf,
    pub romfs_dir: PathBuf,
    pub output_dir: PathBuf,
    #[serde(default = "default_makerom")]
    pub makerom: PathBuf,
    #[serde(default = "default_3dstool")]
    pub three_ds_tool: PathBuf,
    pub smdh: Option<PathBuf>,
    pub banner: Option<PathBuf>,
    #[serde(default = "default_title")]
    pub title: String,
    #[serde(default = "default_company")]
    pub company_code: String,
    #[serde(default = "default_product")]
    pub product_code: String,
    #[serde(default = "default_id")]
    pub unique_id: String,
}

fn default_makerom() -> PathBuf { "makerom".into() }
fn default_3dstool() -> PathBuf { "3dstool".into() }
fn default_title() -> String { "Foundation 3DS Homebrew".into() }
fn default_company() -> String { "00".into() }
fn default_product() -> String { "CTR-P-FNDN".into() }
fn default_id() -> String { "0x0409".into() }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreeDsPackageOutputs {
    pub cci: PathBuf,
    pub cia: PathBuf,
}

pub fn load_3ds_config(path: impl AsRef<Path>) -> Result<ThreeDsPackageConfig> {
    let path = path.as_ref();
    let mut config: ThreeDsPackageConfig = toml::from_str(&fs::read_to_string(path)?)?;
    let base = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    config.elf = resolve(base, config.elf);
    config.romfs_dir = resolve(base, config.romfs_dir);
    config.output_dir = resolve(base, config.output_dir);
    config.smdh = config.smdh.map(|p| resolve(base, p));
    config.banner = config.banner.map(|p| resolve(base, p));
    // Environment overrides let CI and local callers inject toolchain paths
    // without rewriting the project-owned TOML configuration.
    if let Some(path) = std::env::var_os("MAKEROM") {
        config.makerom = PathBuf::from(path);
    }
    if let Some(path) = std::env::var_os("THREEDSTOOL") {
        config.three_ds_tool = PathBuf::from(path);
    }
    Ok(config)
}

fn resolve(base: &Path, path: PathBuf) -> PathBuf {
    if path.is_absolute() { path } else { base.join(path) }
}

/// Build additional test-target CCI (.3ds) and installable CIA images.
/// The cargo-3ds-produced .3dsx remains an independent output.
pub fn package_3ds_images(config: &ThreeDsPackageConfig) -> Result<ThreeDsPackageOutputs> {
    if config.binary_name.trim().is_empty() { return Err("binary_name must not be empty".into()); }
    require_file(&config.elf, "Horizon ELF")?;
    require_file(&config.romfs_dir.join("game/Dados/Recursos.ini"), "RomFS game resources")?;
    fs::create_dir_all(&config.output_dir)?;
    let output_dir = fs::canonicalize(&config.output_dir)?;
    let temp = std::env::temp_dir().join(format!(
        "foundation-3ds-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    fs::create_dir(&temp)?;
    let result = package_in_temp(config, &output_dir, &temp);
    let cleanup = fs::remove_dir_all(&temp);
    match (result, cleanup) {
        (Ok(outputs), Ok(())) => Ok(outputs),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error.into()),
    }
}

fn package_in_temp(config: &ThreeDsPackageConfig, output: &Path, temp: &Path) -> Result<ThreeDsPackageOutputs> {
    let romfs = temp.join("romfs.bin");
    run(&mut Command::new(&config.three_ds_tool)
        .arg("-cvtf").arg("romfs").arg(&romfs)
        .arg("--romfs-dir").arg(&config.romfs_dir), "3dstool RomFS creation")?;
    require_file(&romfs, "generated RomFS")?;

    let rsf = temp.join("homebrew.rsf");
    fs::write(&rsf, render_rsf(config))?;
    let mut metadata = Vec::new();
    if let Some(path) = &config.smdh { if path.is_file() { metadata.push(("-icon", path)); } }
    if let Some(path) = &config.banner { if path.is_file() { metadata.push(("-banner", path)); } }

    let cci = output.join(format!("{}.3ds", config.binary_name));
    let cia = output.join(format!("{}.cia", config.binary_name));
    for (format, destination) in [("cci", &cci), ("cia", &cia)] {
        let mut command = Command::new(&config.makerom);
        command.arg("-f").arg(format).arg("-o").arg(destination)
            .arg("-rsf").arg(&rsf).arg("-target").arg("t").arg("-exefslogo")
            .arg("-elf").arg(&config.elf).arg("-romfs").arg(&romfs).arg("-desc").arg("app:4");
        for (flag, path) in &metadata { command.arg(flag).arg(path); }
        run(&mut command, &format!("Makerom {format} packaging"))?;
        require_file(destination, &format!("Makerom {format} output"))?;
    }
    Ok(ThreeDsPackageOutputs { cci, cia })
}

fn require_file(path: &Path, description: &str) -> Result<()> {
    if !path.is_file() || fs::metadata(path)?.len() == 0 {
        return Err(format!("{description} missing or empty: {}", path.display()).into());
    }
    Ok(())
}

fn run(command: &mut Command, description: &str) -> Result<()> {
    let rendered = format!("{command:?}");
    let status = command.status().map_err(|e| format!("could not start {description} ({rendered}): {e}"))?;
    if !status.success() { return Err(format!("{description} failed with {status}: {rendered}").into()); }
    Ok(())
}

fn render_rsf(config: &ThreeDsPackageConfig) -> String {
    format!(
        "BasicInfo:\n  Title: \"{}\"\n  CompanyCode: \"{}\"\n  ProductCode: \"{}\"\n  ContentType: Application\n  Logo: Homebrew\n\nTitleInfo:\n  UniqueId: {}\n  Category: Application\n\nOption:\n  UseOnSD: true\n  FreeProductCode: true\n  MediaFootPadding: false\n  EnableCrypt: false\n  EnableCompress: true\n\nAccessControlInfo:\n  FileSystemAccess:\n    - DirectSdmc\n",
        config.title.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " "),
        config.company_code, config.product_code, config.unique_id
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_homebrew_rsf_with_sd_access() {
        let config = ThreeDsPackageConfig {
            binary_name: "demo".into(), elf: "game.elf".into(), romfs_dir: "romfs".into(),
            output_dir: "dist".into(), makerom: "makerom".into(), three_ds_tool: "3dstool".into(),
            smdh: None, banner: None, title: "Demo".into(), company_code: "00".into(),
            product_code: "CTR-P-DEMO".into(), unique_id: "0x0409".into(),
        };
        let rsf = render_rsf(&config);
        assert!(rsf.contains("UseOnSD: true"));
        assert!(rsf.contains("DirectSdmc"));
    }
}
