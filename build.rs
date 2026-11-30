use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=native/cmsdesk.rc");
    println!("cargo:rerun-if-changed=native/cmsdesk.ico");

    let resource =
        PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("cmsdesk.res");
    let status = Command::new("rc.exe")
        .current_dir("native")
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg("cmsdesk.rc")
        .status()
        .expect("Run rc.exe from the Windows SDK");
    assert!(status.success(), "rc.exe failed: {status}");
    println!("cargo:rustc-link-arg={}", resource.display());
}
