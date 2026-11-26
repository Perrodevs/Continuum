fn main() {
    use std::{env, path::Path, process::Command};
    let tools = Path::new("../tools/sandbox");
    let swift = tools.join("vz-preflight.swift");
    let entitlement = tools.join("runtime-entitlements.plist");
    println!("cargo:rerun-if-changed={}", swift.display());
    println!("cargo:rerun-if-changed={}", entitlement.display());
    if env::var("TARGET").as_deref() == Ok("aarch64-apple-darwin") {
        let output = Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR")).join("continuum-vz");
        assert!(Command::new("/usr/bin/xcrun")
            .args([
                "swiftc",
                "-warnings-as-errors",
                "-O",
                "-target",
                "arm64-apple-macos13.0"
            ])
            .arg(&swift)
            .arg("-o")
            .arg(&output)
            .status()
            .expect("Swift compiler")
            .success());
        assert!(Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-", "--entitlements"])
            .arg(entitlement)
            .arg(output)
            .status()
            .expect("codesign")
            .success());
    }
    tauri_build::build();
}
