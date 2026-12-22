#[path = "../download.rs"]
mod download;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;

fn serve(responses: &'static [&'static str]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/sdk", listener.local_addr().unwrap());
    thread::spawn(move || {
        for response in responses {
            let (mut stream, _) = listener.accept().unwrap();
            for line in BufReader::new(&stream).lines() {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            write!(stream, "HTTP/1.1 {response}").unwrap();
        }
    });
    url
}

#[test]
fn retries_transient_status_and_accepts_the_exact_limit() {
    let url = serve(&[
        "503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        "200 OK\r\nContent-Length: 3\r\n\r\nsdk",
    ]);
    let body = download::fetch(&url, false, 3, || Ok(Vec::new())).unwrap();
    assert_eq!(body, b"sdk");
}

#[test]
fn rejects_oversized_bodies_even_without_content_length() {
    let url = serve(&["200 OK\r\nConnection: close\r\n\r\noversized"]);
    let error = download::fetch(&url, false, 3, || Ok(Vec::new())).unwrap_err();
    assert!(error.to_string().contains("limit"));
}

#[test]
fn rejects_unverified_http_and_non_http_sources() {
    for url in [
        "http://example.org/sdk",
        "http://localhost:80@example.org/sdk",
        "file:///sdk",
    ] {
        let error = download::fetch(url, false, 3, || Ok(Vec::new())).unwrap_err();
        assert!(
            error.to_string().contains("HTTPS"),
            "{url} produced {error}"
        );
    }
}

#[test]
fn refuses_plain_http_redirects_even_for_local_test_archives() {
    let url =
        serve(&["302 Found\r\nLocation: http://127.0.0.1:1/sdk\r\nContent-Length: 0\r\n\r\n"]);
    let error = download::fetch(&url, false, 3, || Ok(Vec::new())).unwrap_err();
    assert!(
        error.to_string().contains("HTTPS"),
        "{url} produced {error}"
    );
}

#[test]
fn preserves_http_status_without_exposing_the_download_url() {
    let url = serve(&["404 Not Found\r\nContent-Length: 0\r\n\r\n"]);
    let error =
        download::fetch(&format!("{url}?private"), false, 3, || Ok(Vec::new())).unwrap_err();
    assert!(error.to_string().contains("404"));
    assert!(!error.to_string().contains("private"));
}

#[test]
fn discards_partial_bytes_when_retrying_an_interrupted_body() {
    let url = serve(&[
        "200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\npart",
        "200 OK\r\nContent-Length: 3\r\n\r\nsdk",
    ]);
    let body = download::fetch(&url, false, 9, || Ok(Vec::new())).unwrap();
    assert_eq!(body, b"sdk");
}
