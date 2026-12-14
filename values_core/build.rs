use std::env;
use std::path::Path;
use std::process::{Command, exit};
use walkdir::WalkDir;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let props_dir = Path::new(&manifest_dir).join("../style/properties");
    let script = props_dir.join("build.py");

    println!("cargo:rerun-if-changed=build.rs");
    for entry in WalkDir::new(&props_dir) {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "py" || e == "rs") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }

    let python = env::var("PYTHON3").unwrap_or_else(|_| "python3".to_string());
    let status = Command::new(&python)
        .arg(&script)
        .arg("servo")
        .arg("--mode=ids")
        .status()
        .expect("failed to run properties/build.py --mode=ids");
    if !status.success() {
        exit(1);
    }
}
