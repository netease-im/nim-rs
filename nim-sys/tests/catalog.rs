#[path = "../catalog.rs"]
mod catalog;

use serde_json::{json, Value};

const VERSION: &str = "10.11.15";
const LINUX: &str = "x86_64-unknown-linux-gnu";
const MAC: &str = "aarch64-apple-darwin";

fn select_url(
    payload: &[u8],
    version: &str,
    key: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    catalog::select_archive(payload, version, key).map(|archive| archive.url)
}

fn package(job: &str) -> Value {
    json!({
        "filename": format!("nim-{job}-10-11-15-5302-build-4008334.tar.gz"),
        "cdnlink": format!("https://cdn.example.org/sdk/{job}.tar.gz"),
    })
}

fn response(rows: &[Value]) -> Vec<u8> {
    json!({"data": {"message": {(VERSION): rows, "11.0.1": [package("linux-x64")]}}})
        .to_string()
        .into_bytes()
}

#[test]
fn selects_exact_architecture_and_windows_runtime() {
    let targets = [
        ("x86_64-pc-windows-msvc-mt", "win32-x64-multi-threaded"),
        ("i686-pc-windows-msvc-mt", "win32-ia32-multi-threaded"),
        ("i686-pc-windows-msvc-md", "win32-ia32"),
        ("x86_64-pc-windows-msvc-md", "win32-x64"),
        (LINUX, "linux-x64"),
        ("aarch64-unknown-linux-gnu", "linux-arm64"),
        ("aarch64-unknown-linux-ohos", "ohos-arm64"),
        (MAC, "darwin-arm64"),
        ("x86_64-apple-darwin", "darwin-x64"),
    ];
    let payload = response(&targets.map(|(_, job)| package(job)));
    for (key, job) in targets {
        let url = select_url(&payload, VERSION, key).unwrap();
        assert_eq!(url, package(job)["cdnlink"]);
    }
    assert!(select_url(&payload, VERSION, "x86_64-unknown-linux-musl").is_err());
}

#[test]
fn prefers_specific_macos_architecture_before_universal() {
    let universal = package("darwin-universal");
    let arm = package("darwin-arm64");
    let url = select_url(&response(&[universal.clone(), arm.clone()]), VERSION, MAC).unwrap();
    assert_eq!(url, arm["cdnlink"]);
    let fallback = select_url(
        &response(&[universal.clone(), package("darwin-x64")]),
        VERSION,
        MAC,
    )
    .unwrap();
    assert_eq!(fallback, universal["cdnlink"]);
}

#[test]
fn rejects_missing_ambiguous_or_wrong_versions() {
    let row = package("linux-x64");
    assert!(select_url(&response(&[row.clone(), row]), VERSION, LINUX).is_err());
    assert!(select_url(&response(&[]), VERSION, LINUX).is_err());
    assert!(select_url(&response(&[]), "11.0.0", LINUX).is_err());
    assert!(select_url(b"{}", VERSION, LINUX).is_err());
    assert!(select_url(b"invalid", VERSION, LINUX).is_err());
}

#[test]
fn rejects_partial_names_symbols_and_unrelated_archives() {
    for filename in [
        "nim-linux-x64-10-11-16-5302-build-4008334.tar.gz",
        "nim-linux-x64-10-11-15-5302-build-4008334-with-symbol.tar.gz",
        "nim-linux-x64-10-11-15-5302-build-4008334.tar.gz.bak",
        "nim-linux-x64-10-11-15-build-4008334.tar.gz",
        "nim-linux-x64-10-11-15-5302-build-bad.tar.gz",
        "nim-linux-x64-10-11-15-beta-5302-build-4008334.tar.gz",
    ] {
        let row = json!({"filename": filename, "cdnlink": "https://cdn.example.org/sdk.tar.gz"});
        assert!(
            select_url(&response(&[row]), VERSION, LINUX).is_err(),
            "{filename}"
        );
    }
}

#[test]
fn rejects_missing_and_non_https_urls() {
    for url in [
        Value::Null,
        json!("http://cdn.example.org/file"),
        json!("https:///missing"),
        json!("https://user@cdn.example.org/sdk"),
        json!("https://invalid host/sdk"),
    ] {
        let row = json!({"filename": package("linux-x64")["filename"], "cdnlink": url});
        assert!(select_url(
            &response(&[row, release("linux-x64", "6000")]),
            VERSION,
            LINUX
        )
        .is_err());
    }
}

#[test]
fn preserves_the_published_download_query() {
    let name = "nim-linux-x64-10-11-15-5302-build-4008334.tar.gz";
    let url =
        format!("https://yx-web-nosdn.netease.im/package/1796120141798/{name}?download={name}");
    let payload = response(&[json!({"filename": name, "cdnlink": url})]);
    assert_eq!(select_url(&payload, VERSION, LINUX).unwrap(), url);
}

fn release(job: &str, iid: &str) -> Value {
    json!({
        "filename": format!("nim-{job}-release-10-11-15-{iid}-build-4081800.tar.gz"),
        "cdnlink": format!("https://cdn.example.org/{job}/{iid}.tar.gz")
    })
}

#[test]
fn prereleases_select_the_highest_numeric_iid_even_when_the_exact_build_exists() {
    let tag = package("linux-x64");
    let latest = release("linux-x64", "10000");
    let payload = response(&[
        tag.clone(),
        release("linux-x64", "9999"),
        latest.clone(),
        release("linux-x64", "9999"),
        release("linux-arm64", "10001"),
    ]);
    for version in [
        "10.11.15-beta.9999",
        "10.11.15-rc.9999",
        "10.11.15-beta.9997",
    ] {
        assert_eq!(
            select_url(&payload, version, LINUX).unwrap(),
            latest["cdnlink"]
        );
    }
    assert_eq!(
        select_url(&payload, VERSION, LINUX).unwrap(),
        tag["cdnlink"]
    );
}

#[test]
fn stable_version_uses_the_latest_matching_prerelease_when_no_tag_matches() {
    let latest = release("linux-x64", "10000");
    let payload = response(&[
        package("linux-arm64"),
        release("linux-x64", "9999"),
        latest.clone(),
    ]);
    let archive = catalog::select_archive(&payload, VERSION, LINUX).unwrap();
    assert!(archive.prerelease);
    assert_eq!(archive.url, latest["cdnlink"]);
    assert!(select_url(&payload, "10.11.16", LINUX).is_err());
}

#[test]
fn compatible_tag_wins_over_a_newer_prerelease() {
    let tag = package("darwin-universal");
    let payload = response(&[release("darwin-arm64", "6000"), tag.clone()]);
    for version in [VERSION, "10.11.15-rc.5302"] {
        assert_eq!(select_url(&payload, version, MAC).unwrap(), tag["cdnlink"]);
    }
}

#[test]
fn prereleases_can_use_a_newer_tag_of_the_same_version() {
    let tag = package("linux-x64");
    let payload = response(&[tag.clone(), release("linux-x64", "5301")]);
    assert_eq!(
        select_url(&payload, "10.11.15-beta.5301", LINUX).unwrap(),
        tag["cdnlink"]
    );
}

#[test]
fn rejects_missing_or_ambiguous_prerelease_builds() {
    let row = release("linux-x64", "5515");
    let payload = response(&[row.clone(), package("linux-x64")]);
    for version in [
        "10.11.15-beta.5516",
        "10.11.15-rc.",
        "10.11.15-beta.bad",
        "10.11.15-alpha.5515",
    ] {
        assert!(select_url(&payload, version, LINUX).is_err());
    }
    let duplicates = response(&[row.clone(), row]);
    assert!(select_url(&duplicates, VERSION, LINUX)
        .unwrap_err()
        .to_string()
        .contains("ambiguous"));
    assert!(select_url(&duplicates, "10.11.15-rc.5515", LINUX)
        .unwrap_err()
        .to_string()
        .contains("ambiguous"));
}

#[test]
fn prerelease_does_not_mix_windows_runtimes() {
    let mt = release("win32-x64-multi-threaded", "5515");
    let payload = response(std::slice::from_ref(&mt));
    let version = "10.11.15-rc.5515";
    assert!(select_url(&payload, version, "x86_64-pc-windows-msvc-md").is_err());
    assert_eq!(
        select_url(&payload, version, "x86_64-pc-windows-msvc-mt").unwrap(),
        mt["cdnlink"]
    );
}

#[test]
fn macos_prefers_the_newest_iid_then_the_specific_architecture() {
    let universal = release("darwin-universal", "5516");
    let payload = response(&[release("darwin-arm64", "5515"), universal.clone()]);
    assert_eq!(
        select_url(&payload, "10.11.15-beta.5515", MAC).unwrap(),
        universal["cdnlink"]
    );
    let arm = release("darwin-arm64", "5516");
    let payload = response(&[universal, arm.clone()]);
    assert_eq!(
        select_url(&payload, "10.11.15-beta.5515", MAC).unwrap(),
        arm["cdnlink"]
    );
}
