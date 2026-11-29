//! AirConsole static screen/controller packaging built on Foundation's existing Web export.
use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AirConsoleExportConfig {
    pub schema_version: u32,
    pub application: AirConsoleApplication,
    pub bundle_dir: PathBuf,
    pub output_dir: PathBuf,
    pub archive: Option<PathBuf>,
    pub controller: AirConsoleController,
}
#[derive(Debug, Clone, Deserialize)]
pub struct AirConsoleApplication { pub id: String, pub name: String, pub title: String }
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AirConsoleController { pub layout: String, pub actions: AirConsoleActions }
#[derive(Debug, Clone, Deserialize)]
pub struct AirConsoleActions {
    pub up: String, pub down: String, pub left: String, pub right: String, pub primary: String, pub secondary: String,
}
#[derive(Debug, Clone)]
pub struct AirConsoleExportReport { pub output_dir: PathBuf, pub archive: Option<PathBuf>, pub files: usize }

pub fn load_config(path: impl AsRef<Path>) -> Result<AirConsoleExportConfig, Box<dyn Error>> {
    let path = path.as_ref();
    let config: AirConsoleExportConfig = toml::from_str(&fs::read_to_string(path)?)?;
    validate_config(&config)?;
    Ok(config)
}
pub fn export_from_file(path: impl AsRef<Path>) -> Result<AirConsoleExportReport, Box<dyn Error>> {
    let path = path.as_ref();
    let config = load_config(path)?;
    let root = path.canonicalize()?.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "config has no parent"))?.to_path_buf();
    let bundle = resolve(&root, &config.bundle_dir).canonicalize()?;
    if !bundle.is_dir() { return Err(io::Error::new(io::ErrorKind::NotFound, "Foundation Web bundle directory is missing").into()); }
    let output = resolve(&root, &config.output_dir);
    if output == bundle || output.starts_with(&bundle) || bundle.starts_with(&output) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "output directory must not overlap bundle directory").into());
    }
    fs::create_dir_all(&output)?;
    copy_bundle(&bundle, &output)?;
    fs::write(output.join("screen.html"), main_screen_html(&config))?;
    fs::write(output.join("screen.js"), main_screen_js())?;
    fs::create_dir_all(output.join("controller"))?;
    fs::write(output.join("controller/controller.html"), controller_html(&config))?;
    fs::write(output.join("controller/controller.js"), controller_js(&config))?;
    fs::write(output.join("airconsole-export.json"), manifest(&config))?;
    let archive_path = config.archive.as_ref().map(|p| resolve(&root, p));
    if let Some(archive) = &archive_path {
        if archive == &output || archive.starts_with(&output) || output.starts_with(archive) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "archive path must not overlap export directory").into());
        }
        if let Some(parent) = archive.parent() { fs::create_dir_all(parent)?; }
        let mut zip = ZipWriter::new(fs::File::create(archive)?);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for file in collect_files(&output)? {
            let relative = file.strip_prefix(&output)?.to_string_lossy().replace('\\', "/");
            zip.start_file(relative, options)?;
            use std::io::Write;
            zip.write_all(&fs::read(file)?)?;
        }
        zip.finish()?;
    }
    let files = collect_files(&output)?.len();
    Ok(AirConsoleExportReport { output_dir: output, archive: archive_path, files })
}
fn validate_config(c: &AirConsoleExportConfig) -> Result<(), Box<dyn Error>> {
    if c.schema_version != 1 { return Err("schema-version must be 1".into()); }
    if [c.application.id.as_str(), c.application.name.as_str(), c.application.title.as_str()].iter().any(|s| s.trim().is_empty()) {
        return Err("application id/name/title must be non-empty".into());
    }
    if !matches!(c.controller.layout.as_str(), "standard" | "sling") { return Err("controller.layout must be standard or sling".into()); }
    let a = &c.controller.actions;
    if [a.up.as_str(), a.down.as_str(), a.left.as_str(), a.right.as_str(), a.primary.as_str(), a.secondary.as_str()].iter().any(|s| s.trim().is_empty()) {
        return Err("controller action IDs must be non-empty".into());
    }
    Ok(())
}
fn resolve(root: &Path, path: &Path) -> PathBuf { if path.is_absolute() { path.to_path_buf() } else { root.join(path) } }
fn collect_files(root: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    fn walk(p: &Path, out: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
        for e in fs::read_dir(p)? { let p=e?.path(); if p.is_dir() { walk(&p,out)? } else if p.is_file() { out.push(p) } }
        Ok(())
    }
    let mut files=Vec::new(); walk(root,&mut files)?; files.sort(); Ok(files)
}
fn copy_bundle(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    for file in collect_files(source)? {
        let relative=file.strip_prefix(source)?;
        if relative.components().any(|c| c==std::path::Component::ParentDir) { return Err("bundle contains unsafe relative path".into()); }
        if relative.file_name().is_some_and(|n| ["screen.html","screen.js","controller.html","controller.js","airconsole-export.json"].iter().any(|reserved| n==reserved)) {
            return Err(format!("bundle contains reserved filename: {}", relative.display()).into());
        }
        let target=destination.join(relative);
        if let Some(parent)=target.parent(){ fs::create_dir_all(parent)?; }
        fs::copy(file,target)?;
    }
    Ok(())
}
fn main_screen_html(c: &AirConsoleExportConfig) -> String {
    format!(r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{}</title><style>html,body{{margin:0;width:100%;height:100%;background:#111;color:#fff}}canvas{{display:block;width:100%;height:100%;touch-action:none}}</style></head><body><canvas id="game-canvas"></canvas><script src="https://www.airconsole.com/api/airconsole-1.8.0.js"></script><script type="module" src="./screen.js"></script></body></html>"#, html(&c.application.title))
}
fn main_screen_js() -> &'static str {
    r#"// Foundation bridge: emits logical controller actions for generated game glue.
const airconsole = new AirConsole();
airconsole.onMessage = (deviceId, data) => {
  if (data?.type === "controller-action" && typeof data.action === "string")
    window.dispatchEvent(new CustomEvent("foundation-controller-action", {detail:{deviceId,action:data.action,pressed:!!data.pressed}}));
};
airconsole.onReady = () => window.dispatchEvent(new Event("airconsole-ready"));
window.foundationAirConsole = airconsole;
"#
}
fn controller_html(c: &AirConsoleExportConfig) -> String {
    let a=&c.controller.actions;
    format!(r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no"><title>{title} Controller</title><style>
*{{box-sizing:border-box;touch-action:none;user-select:none}}html,body{{margin:0;width:100%;height:100%;background:#15171b;color:white;font-family:system-ui,sans-serif}}.controller{{height:100%;display:flex;align-items:center;justify-content:space-between;padding:4vw;gap:4vw}}.pad{{display:grid;grid-template:repeat(3,1fr)/repeat(3,1fr);width:min(46vw,46vh);aspect-ratio:1}}.actions{{display:flex;flex-direction:column;gap:3vh;align-items:center}}button{{border:1px solid #777;background:#343943;color:white;border-radius:50%;font-weight:700;min-width:18vw;min-height:18vw;font-size:clamp(14px,4vw,24px);box-shadow:0 4px 0 #111}}button:active,.pressed{{background:#697789;transform:scale(.96)}}.blank{{visibility:hidden}}.sling .pad button{{border-radius:24%;min-width:0;min-height:0;width:100%;height:100%}}.sling .actions button{{min-width:21vw;min-height:21vw}}</style></head><body><main class="controller {layout}"><div class="pad"><button class="blank">·</button><button data-action="{up}">▲</button><button class="blank">·</button><button data-action="{left}">◀</button><button class="blank">·</button><button data-action="{right}">▶</button><button class="blank">·</button><button data-action="{down}">▼</button><button class="blank">·</button></div><div class="actions"><button data-action="{primary}">A</button><button data-action="{secondary}">B</button></div></main><script src="https://www.airconsole.com/api/airconsole-1.8.0.js"></script><script src="./controller.js"></script></body></html>"#,
        title=html(&c.application.title),layout=c.controller.layout,up=html(&a.up),down=html(&a.down),left=html(&a.left),right=html(&a.right),primary=html(&a.primary),secondary=html(&a.secondary))
}
fn controller_js(c: &AirConsoleExportConfig) -> String {
    format!(r#"// Logical action IDs are independent of platform inputs.
const airconsole = new AirConsole();
function send(action, pressed) {{
  const players = airconsole.getActivePlayers(); const player = players && players[0];
  if (player !== undefined) airconsole.message(player, {{type:"controller-action",action,pressed}});
}}
document.querySelectorAll("[data-action]").forEach(button => {{
  const action=button.dataset.action;
  button.addEventListener("pointerdown",e=>{{e.preventDefault();button.classList.add("pressed");send(action,true)}});
  const release=e=>{{e.preventDefault();button.classList.remove("pressed");send(action,false)}};
  ["pointerup","pointercancel","pointerleave"].forEach(type=>button.addEventListener(type,release));
}});
airconsole.onReady=()=>console.info("AirConsole controller ready: {id}");
"#, id=js(&c.application.id))
}
fn manifest(c: &AirConsoleExportConfig) -> String {
    let a=&c.controller.actions;
    format!(r#"{{"schemaVersion":1,"application":{{"id":"{id}","name":"{name}","title":"{title}"}},"layout":"{layout}","mainScreen":"screen.html","controllerScreen":"controller/controller.html","controllerActions":{{"up":"{up}","down":"{down}","left":"{left}","right":"{right}","primary":"{primary}","secondary":"{secondary}"}}}}"#,
    id=js(&c.application.id),name=js(&c.application.name),title=js(&c.application.title),layout=c.controller.layout,up=js(&a.up),down=js(&a.down),left=js(&a.left),right=js(&a.right),primary=js(&a.primary),secondary=js(&a.secondary))
}
fn html(s:&str)->String { s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;") }
fn js(s:&str)->String { s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n") }

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn accepts_sling_config() {
  let c:AirConsoleExportConfig=toml::from_str(r#"
schema-version=1
[application]
id="demo"
name="Demo"
title="Demo"
bundle-dir="bundle"
output-dir="out"
[controller]
layout="sling"
[controller.actions]
up="UP"
down="DOWN"
left="LEFT"
right="RIGHT"
primary="A"
secondary="B"
"#).unwrap();
  assert!(validate_config(&c).is_ok());
 }
 #[test] fn rejects_bad_layout() {
  let c:AirConsoleExportConfig=toml::from_str(r#"
schema-version=1
[application]
id="demo"
name="Demo"
title="Demo"
bundle-dir="bundle"
output-dir="out"
[controller]
layout="unsupported"
[controller.actions]
up="UP"
down="DOWN"
left="LEFT"
right="RIGHT"
primary="A"
secondary="B"
"#).unwrap();
  assert!(validate_config(&c).is_err());
 }
}
