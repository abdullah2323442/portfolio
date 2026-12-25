//! `cargo run -p site`           build dist/ and check it
//! `cargo run -p site -- serve`  build, then serve it at /portfolio/ like GitHub Pages

mod check;
mod pages;
mod serve;

use std::error::Error;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let dist = root.join("dist");
    build(&root, &dist)?;
    match env::args().nth(1).as_deref() {
        None => Ok(()),
        Some("serve") => serve::run(&dist),
        Some(other) => Err(format!("unknown command {other:?}; try `serve`").into()),
    }
}

fn build(root: &Path, dist: &Path) -> Result<()> {
    let wasm = compile_engine(root)?;
    if dist.exists() {
        fs::remove_dir_all(dist)?;
    }
    let assets = dist.join("assets");
    fs::create_dir_all(&assets)?;

    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(wasm)
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(&assets)?;
    copy_dir(&root.join("static"), dist)?;
    fs::copy(root.join("crates/site/src/style.css"), assets.join("style.css"))?;

    // Browsers may cache each file separately; one version per build keeps
    // the script, module and styles in step.
    let mut hasher = DefaultHasher::new();
    for file in ["engine.js", "engine_bg.wasm", "style.css"] {
        fs::read(assets.join(file))?.hash(&mut hasher);
    }
    let version = format!("{:08x}", hasher.finish() as u32);

    for (name, html) in pages::all(&version) {
        fs::write(dist.join(name), html)?;
    }
    fs::write(dist.join("sitemap.xml"), pages::sitemap())?;
    // Tells GitHub Pages to publish the files exactly as they are.
    fs::write(dist.join(".nojekyll"), "")?;

    let problems = check::run(dist)?;
    if !problems.is_empty() {
        return Err(format!("the site has broken references:\n  {}", problems.join("\n  ")).into());
    }
    let size = fs::metadata(assets.join("engine_bg.wasm"))?.len() / 1024;
    println!("Built dist/ (engine {size} KB). All links and files check out.");
    Ok(())
}

fn compile_engine(root: &Path) -> Result<PathBuf> {
    let target = env::var_os("CARGO_TARGET_DIR").map_or(root.join("target"), PathBuf::from);
    let status = Command::new(env::var_os("CARGO").unwrap_or("cargo".into()))
        .current_dir(root)
        .args(["build", "--locked", "-p", "engine", "--release", "--target", "wasm32-unknown-unknown"])
        .status()?;
    if !status.success() {
        return Err("the engine did not compile".into());
    }
    Ok(target.join("wasm32-unknown-unknown/release/engine.wasm"))
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
