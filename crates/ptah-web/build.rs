use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use nine_dev_site_build::{
    catalog::{self, Registration},
    tailwind,
};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src/style");
    println!("cargo::rerun-if-changed=src/templates");

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let public_dir = out_dir.join("public");
    fs::create_dir_all(&public_dir)?;
    tailwind::compile(
        Path::new("src/style/app.css"),
        &public_dir.join("app.css"),
        &out_dir.join("tailwind.tmp.css"),
    )
    .map_err(|error| format!("could not compile src/style/app.css with `tailwindcss`: {error}"))?;
    catalog::write(
        &public_dir,
        &out_dir.join("assets.rs"),
        &[Registration::Revalidate("app.css", "/app.css")],
    )?;
    Ok(())
}
