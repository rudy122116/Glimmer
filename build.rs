use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/Glimmer.ico");
    println!("cargo:rerun-if-changed=glimmer.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(if msvc {
        "glimmer.res"
    } else {
        "glimmer.o"
    });
    let status = if msvc {
        Command::new("rc.exe")
            .arg("/fo")
            .arg(&out)
            .arg("glimmer.rc")
            .status()
    } else {
        Command::new(if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        })
        .args(["glimmer.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
    };
    if status.is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg={}", out.display())
    } else {
        println!("cargo:warning=Resource compiler unavailable. Using default Windows file icon.")
    }
}
