use std::io::{self, Write};
use std::time::Duration;
use ureq::http::Uri;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body, Error};

fn request(agent: &Agent, uri: &Uri) -> Result<Body, Error> {
    let mut request = agent.get(uri.clone());
    if uri.scheme_str() == Some("http") {
        // Only the original test URL may use HTTP. Follow redirects with the HTTPS-only agent.
        request = request.config().https_only(false).max_redirects(0).build();
    }
    let mut response = request.call()?;
    if response.status().is_redirection() {
        let location = response
            .headers()
            .get("location")
            .and_then(|value| value.to_str().ok())
            .ok_or(Error::RedirectFailed)?;
        response = agent.get(location).call()?;
    }
    if !response.status().is_success() {
        return Err(Error::StatusCode(response.status().as_u16()));
    }
    Ok(response.into_body())
}

fn retryable(error: &Error) -> bool {
    match error {
        Error::Timeout(_) | Error::StatusCode(408 | 429 | 500 | 502..=504) => true,
        Error::Io(err) => matches!(
            err.kind(),
            io::ErrorKind::UnexpectedEof | io::ErrorKind::TimedOut | io::ErrorKind::ConnectionReset
        ),
        _ => false,
    }
}

pub fn fetch<W: Write>(
    url: &str,
    has_digest: bool,
    max_bytes: u64,
    open: impl Fn() -> io::Result<W>,
) -> Result<W, Box<dyn std::error::Error>> {
    let uri: Uri = url
        .parse()
        .map_err(|_| "invalid SDK URL, expected an HTTPS URL")?;
    let local = matches!(uri.host(), Some("localhost" | "127.0.0.1")) && uri.port_u16().is_some();
    match uri.scheme_str() {
        Some("https") => {}
        Some("http") if has_digest || local => {}
        _ => return Err("use HTTPS or set NIM_SDK_SHA256 for an HTTP test archive".into()),
    }
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let mut config = Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(300)));
    if local {
        config = config.proxy(None);
    }
    let agent = config.build().into();
    let attempt = || -> Result<W, Error> {
        let body = request(&agent, &uri)?;
        let mut output = open()?;
        io::copy(
            &mut body.into_with_config().limit(max_bytes).reader(),
            &mut output,
        )?;
        Ok(output)
    };
    let mut retries = 0;
    loop {
        match attempt() {
            Ok(output) => return Ok(output),
            Err(error) if retries < 2 && retryable(&error) => {
                std::thread::sleep(Duration::from_secs(1 << retries));
                retries += 1;
            }
            Err(Error::StatusCode(status)) => {
                return Err(format!("SDK download failed: HTTP {status}").into())
            }
            Err(Error::RequireHttpsOnly(_)) => return Err("SDK redirects require HTTPS".into()),
            Err(error) => return Err(format!("SDK download failed: {error}").into()),
        }
    }
}
