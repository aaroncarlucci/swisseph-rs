use std::env;
use std::path::PathBuf;

fn main() {
    let swisseph_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("swisseph");

    // Compile the Swiss Ephemeris C library
    cc::Build::new()
        .file(swisseph_dir.join("swedate.c"))
        .file(swisseph_dir.join("swehouse.c"))
        .file(swisseph_dir.join("swejpl.c"))
        .file(swisseph_dir.join("swemmoon.c"))
        .file(swisseph_dir.join("swemplan.c"))
        .file(swisseph_dir.join("sweph.c"))
        .file(swisseph_dir.join("swephlib.c"))
        .file(swisseph_dir.join("swecl.c"))
        .file(swisseph_dir.join("swehel.c"))
        .include(&swisseph_dir)
        .warnings(false)
        .compile("swe");

    // Generate bindings using bindgen
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{}", swisseph_dir.display()))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Only generate bindings for swe_* functions and SE_* constants
        .allowlist_function("swe_.*")
        .allowlist_var("SE_.*")
        .allowlist_var("SEFLG_.*")
        .allowlist_var("SEMOD_.*")
        .allowlist_type("centisec")
        // Block system types we don't need
        .blocklist_type("FILE")
        .blocklist_type("_IO_.*")
        .generate()
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");

    // Tell cargo to invalidate the built crate whenever any source file changes
    println!("cargo:rerun-if-changed=wrapper.h");
    for entry in std::fs::read_dir(&swisseph_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().map_or(false, |e| e == "c" || e == "h") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}
