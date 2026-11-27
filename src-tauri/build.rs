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
    let audio = Path::new("../tools/voice/audio-worker.swift");
    let audio_entitlements = Path::new("../tools/voice/macos-audio.entitlements");
    println!("cargo:rerun-if-changed={}", audio.display());
    println!("cargo:rerun-if-changed={}", audio_entitlements.display());
    let target = env::var("TARGET").expect("Cargo target");
    if let Some(arch) = target.strip_suffix("-apple-darwin") {
        let folder = Path::new("binaries");
        std::fs::create_dir_all(folder).expect("Audio helper directory");
        let worker = folder.join(format!("continuum-audio-{target}"));
        assert!(Command::new("/usr/bin/xcrun")
            .args([
                "swiftc",
                "-parse-as-library",
                "-warnings-as-errors",
                "-O",
                "-target"
            ])
            .arg(format!("{arch}-apple-macos13.0"))
            .arg(audio)
            .arg("-o")
            .arg(&worker)
            .status()
            .expect("Swift audio compiler")
            .success());
        assert!(Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-", "--entitlements"])
            .arg(audio_entitlements)
            .arg(&worker)
            .status()
            .expect("Audio helper signature")
            .success());
    }
    tauri_build::build();
}
