use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=icons/icon.ico");

    let rc_exe = find_rc()
        .expect("Windows SDK rc.exe not found (install Windows SDK or put rc.exe on PATH)");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let icon = manifest_dir.join("icons").join("icon.ico");
    let icon_escaped = icon.to_string_lossy().replace('\\', "/");

    let rc_file = out_dir.join("app.rc");
    let res_file = out_dir.join("app.res");
    fs::write(&rc_file, format!("1 ICON \"{icon_escaped}\"\n")).expect("failed to write app.rc");

    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status()
        .expect("failed to run rc.exe");
    assert!(status.success(), "rc.exe failed with {status}");

    println!("cargo:rustc-link-arg-bin=bolttorrent={}", res_file.display());
}

fn find_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = fs::read_dir(kits)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    for ver in versions.into_iter().rev() {
        for arch in ["x64", "arm64", "x86"] {
            let candidate = ver.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
