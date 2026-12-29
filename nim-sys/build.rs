mod catalog;
mod download;
mod native;

use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(nim_embedded_sdk)");
    for name in [
        "DOCS_RS",
        "NIM_SDK_DIR",
        "NIM_SDK_VERSION",
        "NIM_SDK_DOWNLOAD_URL",
        "NIM_SDK_SHA256",
        "NIM_SDK_OFFLINE",
        "CARGO_NET_OFFLINE",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=native.rs");
    println!("cargo:rerun-if-changed=download.rs");
    println!("cargo:rerun-if-changed=catalog.rs");
    if env::var_os("DOCS_RS").is_some() {
        return;
    }
    if let Err(error) = link() {
        panic!("nim_sys: {error}");
    }
}

fn link() -> native::Result<()> {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = env::var("TARGET")?;
    let windows = target.ends_with("-windows-msvc");
    let key = if windows {
        let features = env::var("CARGO_CFG_TARGET_FEATURE")?;
        let crt = if features.split(',').any(|f| f == "crt-static") {
            "mt"
        } else {
            "md"
        };
        format!("{target}-{crt}")
    } else {
        target.clone()
    };

    let sdk = out.join("sdk");
    // OUT_DIR survives rebuilds, including switches between local and release SDKs.
    if sdk.exists() {
        std::fs::remove_dir_all(&sdk)?;
    }
    if let Some(dir) = env::var_os("NIM_SDK_DIR") {
        let dir = PathBuf::from(dir).canonicalize()?;
        println!("cargo:rerun-if-changed={}", dir.display());
        native::stage_local(&dir, &sdk, &key)?;
    } else {
        native::install(&out, &sdk, &key)?;
    }
    if target.ends_with("-apple-darwin") {
        native::bundle_macos(&sdk, &out.join("nim-sdk.tar.gz"), &key)?;
        println!("cargo:rustc-cfg=nim_embedded_sdk");
        println!("cargo:runtime_dir={}", sdk.join("lib").display());
        return Ok(());
    }
    if windows {
        println!(
            "cargo:rustc-link-search=native={}",
            sdk.join("lib").display()
        );
    }
    println!(
        "cargo:rustc-link-search=native={}",
        sdk.join(if windows { "bin" } else { "lib" }).display()
    );
    println!("cargo:rustc-link-lib=dylib=nim_bridge");
    println!(
        "cargo:runtime_dir={}",
        sdk.join(if windows { "bin" } else { "lib" }).display()
    );
    Ok(())
}
