//! CLI for exporting AirConsole packages.
use std::error::Error;
use std::io;
use std::path::PathBuf;
fn main(){if let Err(e)=run(){eprintln!("foundation-airconsole-export: {e}");std::process::exit(1)}}
fn run()->Result<(),Box<dyn Error>>{
 let mut args=std::env::args_os().skip(1);let mut config=PathBuf::from("AirConsoleExport.toml");
 while let Some(a)=args.next(){if a=="--help"||a=="-h"{help();return Ok(())}if a=="--config"||a=="-c"{config=args.next().map(PathBuf::from).ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"--config requires path"))?;continue}return Err(io::Error::new(io::ErrorKind::InvalidInput,format!("unknown argument: {}",a.to_string_lossy())).into())}
 let r=foundation_packaging::airconsole::export_from_file(&config)?;println!("AirConsole package: {} files -> {}",r.files,r.output_dir.display());if let Some(p)=r.archive{println!("ZIP: {}",p.display())}Ok(())
}
fn help(){println!("foundation-airconsole-export\nUsage: cargo run -p foundation-packaging --bin foundation-airconsole-export -- [-c AirConsoleExport.toml]\nOptions:\n  -c, --config <PATH>  Config file\n  -h, --help           Help")}
