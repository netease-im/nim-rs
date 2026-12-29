use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io,
    path::Path,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIBRARIES: [&str; 6] = [
    "nim_bridge",
    "nim",
    "nim_chatroom",
    "h_available",
    "nim_quic",
    "nim_tools_http",
];
const IMPORT_LIB: &str = "lib/nim_bridge.lib";

fn files(key: &str) -> Vec<String> {
    let mut names: Vec<_> = LIBRARIES
        .iter()
        .map(|name| {
            if key.contains("-windows-msvc-") {
                format!("bin/{name}.dll")
            } else if key.ends_with("-apple-darwin") {
                format!("lib/lib{name}.dylib")
            } else {
                format!("lib/lib{name}.so")
            }
        })
        .collect();
    if key.contains("-windows-msvc-") {
        names.push(IMPORT_LIB.into());
    }
    names
}

fn copy(source: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest.parent().unwrap())?;
    fs::copy(source, dest).map_err(|err| format!("cannot stage {}: {err}", source.display()))?;
    Ok(())
}

pub fn stage_local(dir: &Path, sdk: &Path, key: &str) -> Result<()> {
    for file in files(key) {
        copy(&dir.join(&file), &sdk.join(&file))?;
    }
    Ok(())
}

pub fn bundle_macos(sdk: &Path, bundle: &Path, key: &str) -> Result<()> {
    let gzip = flate2::write::GzEncoder::new(File::create(bundle)?, flate2::Compression::fast());
    let mut tar = tar::Builder::new(gzip);
    for file in files(key) {
        tar.append_path_with_name(sdk.join(&file), &file)?;
    }
    tar.into_inner()?.finish()?;
    Ok(())
}

fn checksum(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn official_archive(version: &str, key: &str) -> Result<crate::catalog::Archive> {
    if version.is_empty()
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
    {
        return Err("invalid SDK version".into());
    }
    let endpoint = "https://admin.netease.im/public-service/free/publish/list";
    let (base, _) = crate::catalog::split_version(version);
    let query = format!(
        "{endpoint}?application=message&page=1&pageSize=50&version={}",
        base.replace('+', "%2B")
    );
    let catalog = crate::download::fetch(&query, false, 4 * 1024 * 1024, || Ok(Vec::new()))?;
    crate::catalog::select_archive(&catalog, version, key)
}

fn unpack(archive: &Path, sdk: &Path, key: &str) -> Result<()> {
    let expected = files(key);
    let mut found = std::collections::HashSet::new();
    let mut tar = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    for item in tar.entries()? {
        let mut entry = item?;
        let path = entry.path()?;
        let name = path.strip_prefix(".").unwrap_or(&path);
        // SDK archives also contain headers, wrapper sources and other native APIs.
        // Never pass a path obtained from the archive to the filesystem.
        let Some(file) = expected.iter().find(|f| {
            name == Path::new(f)
                || (name.components().count() == 3
                    && name.ends_with(f)
                    && matches!(
                        name.components().next(),
                        Some(std::path::Component::Normal(_))
                    ))
        }) else {
            continue;
        };
        if !entry.header().entry_type().is_file()
            || entry.size() == 0
            || entry.size() > 512 * 1024 * 1024
            || !found.insert(file)
        {
            return Err(format!("invalid or duplicate SDK library {file}").into());
        }
        let dest = sdk.join(file);
        fs::create_dir_all(dest.parent().unwrap())?;
        io::copy(&mut entry, &mut File::create(dest)?)?;
    }
    for file in &expected {
        if !found.contains(file) {
            return Err(format!("missing {file} in SDK for {key}").into());
        }
    }
    Ok(())
}

fn verify(archive: &Path, expected: Option<&str>) -> Result<()> {
    if let Some(digest) = expected {
        if !digest.eq_ignore_ascii_case(&checksum(archive)?) {
            return Err("SDK SHA-256 mismatch".into());
        }
    }
    Ok(())
}

pub fn install(out: &Path, sdk: &Path, key: &str) -> Result<()> {
    let version = env::var("NIM_SDK_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into());
    let direct = env::var("NIM_SDK_DOWNLOAD_URL").ok();
    let digest = env::var("NIM_SDK_SHA256").ok();
    if let Some(path) = direct.as_deref().map(Path::new).filter(|p| p.is_absolute()) {
        println!("cargo:rerun-if-changed={}", path.display());
        verify(path, digest.as_deref())?;
        return unpack(path, sdk, key);
    }

    let archive = out.join("native.tar.gz");
    let cache = out.join("native.source");
    let source = format!("{key} {}", direct.as_deref().unwrap_or(&version));
    let id = format!("{:x}", Sha256::digest(source.as_bytes()));
    let offline = matches!(env::var("NIM_SDK_OFFLINE").as_deref(), Ok("1" | "true"))
        || env::var("CARGO_NET_OFFLINE").as_deref() == Ok("true");
    let cached = fs::read_to_string(&cache).unwrap_or_default();
    let matches_request = cached.split(':').next() == Some(id.as_str());
    let valid = matches_request && archive.is_file() && verify(&archive, digest.as_deref()).is_ok();
    // Legacy cache entries for beta/rc requests do not identify the selected package.
    let prerelease_request =
        direct.is_none() && crate::catalog::split_version(&version).1.is_some();
    if valid && (offline || (cached == id && !prerelease_request)) {
        return unpack(&archive, sdk, key);
    }
    if offline {
        return Err(
            "native download disabled; set NIM_SDK_DIR or supply a local SDK archive".into(),
        );
    }
    let mut cache_id = id;
    let url = match direct {
        Some(url) => url,
        None => {
            let selected = official_archive(&version, key)?;
            // Recheck prereleases online so a newly published tag can replace them.
            if selected.prerelease || prerelease_request {
                cache_id = format!("{cache_id}:{:x}", Sha256::digest(selected.url.as_bytes()));
                if valid && cached == cache_id {
                    return unpack(&archive, sdk, key);
                }
            }
            selected.url
        }
    };
    let temp = out.join("native.part");
    crate::download::fetch(&url, digest.is_some(), 512 * 1024 * 1024, || {
        File::create(&temp)
    })?;
    verify(&temp, digest.as_deref())?;
    unpack(&temp, sdk, key)?;
    fs::rename(temp, archive)?;
    fs::write(cache, cache_id)?;
    Ok(())
}
