use std::env;
use std::path::Path;
use std::process::{Command, exit};

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let props_dir = Path::new(&manifest_dir).join("../style/properties");
    let script = props_dir.join("build.py");

    println!("cargo:rerun-if-changed=build.rs");
    for name in [
        "build.py",
        "data.py",
        "helpers.mako.rs",
        "domain_props.mako.rs",
        "longhands.toml",
        "shorthands.toml",
    ] {
        println!("cargo:rerun-if-changed={}", props_dir.join(name).display());
    }

    let python = env::var("PYTHON3").unwrap_or_else(|_| "python3".to_string());
    let status = Command::new(&python)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg(&script)
        .arg("servo")
        .arg("--mode=domain")
        .arg("--domain=position")
        .status()
        .expect("failed to run properties/build.py --mode=domain");
    if !status.success() {
        exit(1);
    }
}
