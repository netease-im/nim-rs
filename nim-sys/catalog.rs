use serde_json::Value;
use std::error::Error;

fn is_number(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}

pub fn split_version(version: &str) -> (&str, Option<&str>) {
    // The catalog groups release branch builds under the base SDK version.
    match version
        .split_once("-beta.")
        .or_else(|| version.split_once("-rc."))
    {
        Some((base, iid)) if is_number(iid) => (base, Some(iid)),
        _ => (version, None),
    }
}

fn archive_iid(filename: &str, prefix: &str) -> Option<u64> {
    let suffix = filename.strip_prefix(prefix)?;
    let (iid, id) = suffix.strip_suffix(".tar.gz")?.split_once("-build-")?;
    if !is_number(iid) || !is_number(id) {
        return None;
    }
    iid.parse().ok()
}

fn download_url(row: &Value) -> Result<String, Box<dyn Error>> {
    let url = row["cdnlink"].as_str().ok_or("missing SDK cdnlink")?;
    let host = url
        .strip_prefix("https://")
        .and_then(|s| s.split_once('/'))
        .map(|(host, _)| host)
        .ok_or("expected an HTTPS SDK download URL")?;
    if host.is_empty()
        || host.contains(['@', '?', '#'])
        || url.contains('\\')
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("invalid SDK download URL".into());
    }
    Ok(url.to_owned())
}

pub struct Archive {
    pub url: String,
    pub prerelease: bool,
}

pub fn select_archive(payload: &[u8], version: &str, key: &str) -> Result<Archive, Box<dyn Error>> {
    let jobs: &[&str] = match key {
        "x86_64-apple-darwin" => &["darwin-x64", "darwin-universal"],
        "aarch64-apple-darwin" => &["darwin-arm64", "darwin-universal"],
        "x86_64-unknown-linux-gnu" => &["linux-x64"],
        "aarch64-unknown-linux-gnu" => &["linux-arm64"],
        "aarch64-unknown-linux-ohos" => &["ohos-arm64"],
        "x86_64-pc-windows-msvc-md" => &["win32-x64"],
        "i686-pc-windows-msvc-md" => &["win32-ia32"],
        "x86_64-pc-windows-msvc-mt" => &["win32-x64-multi-threaded"],
        "i686-pc-windows-msvc-mt" => &["win32-ia32-multi-threaded"],
        _ => return Err(format!("unsupported SDK target {key}").into()),
    };
    let catalog: Value = serde_json::from_slice(payload)?;
    let (base, iid) = split_version(version);
    let minimum = iid.map(str::parse::<u64>).transpose()?;
    let rows = catalog["data"]["message"][base]
        .as_array()
        .ok_or_else(|| format!("missing SDK release {version}"))?;
    let slug = base
        .to_ascii_lowercase()
        .replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    // Check all compatible tagged packages before considering release branch builds.
    for (marker, prerelease) in [("", false), ("release-", true)] {
        let mut candidates = Vec::new();
        for &job in jobs {
            let prefix = format!("nim-{job}-{marker}{slug}-");
            candidates.extend(rows.iter().filter_map(|row| {
                let iid = archive_iid(row["filename"].as_str()?, &prefix)?;
                (iid >= minimum.unwrap_or(0)).then_some((iid, job, row))
            }));
        }
        // Preserve architecture order for ties between macOS and Universal.
        if prerelease {
            let newest = candidates.iter().map(|&(iid, ..)| iid).max();
            candidates.retain(|&(iid, ..)| Some(iid) == newest);
        }
        let Some(&(_, job, row)) = candidates.first() else {
            continue;
        };
        if candidates.get(1).is_some_and(|&(_, other, _)| other == job) {
            return Err(format!("ambiguous SDK archives for {version} ({job})").into());
        }
        return Ok(Archive {
            url: download_url(row)?,
            prerelease,
        });
    }
    Err(format!("no SDK archive for {version} ({key})").into())
}
