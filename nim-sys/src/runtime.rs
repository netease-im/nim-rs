use crate::{Error, StringMap};
use flate2::read::GzDecoder;
use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
use std::ffi::c_void;
use std::io::{self, Write};
use std::path::Path;
use std::sync::OnceLock;

const BUNDLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/nim-sdk.tar.gz"));
const INTERNAL_ERROR: u32 = 190_001;
type FailureCallback = unsafe extern "C" fn(*const Error, *mut c_void);

static RUNTIME: OnceLock<Result<Runtime, String>> = OnceLock::new();

struct Runtime {
    bridge: Library,
    _dependencies: [Library; 3],
    directory: tempfile::TempDir,
}

impl Runtime {
    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = tempfile::Builder::new().prefix("nim-sdk-").tempdir()?;
        // The bundle is generated from the staged SDK by build.rs, from six regular files.
        tar::Archive::new(GzDecoder::new(BUNDLE)).unpack(directory.path())?;
        let lib = directory.path().join("lib");
        let dependencies = [
            open(&lib, "libh_available.dylib")?,
            open(&lib, "libnim_quic.dylib")?,
            open(&lib, "libnim_tools_http.dylib")?,
        ];
        let bridge = open(&lib, "libnim_bridge.dylib")?;
        // SAFETY: The process-exit callback refers to static state and never unwinds.
        if unsafe { libc::atexit(cleanup) } != 0 {
            return Err("cannot register temporary SDK cleanup".into());
        }
        Ok(Self {
            bridge,
            _dependencies: dependencies,
            directory,
        })
    }
}

fn open(directory: &Path, name: &str) -> Result<Library, libloading::Error> {
    // SAFETY: Only the libraries staged at build time are extracted to this
    // private directory. The SDK controls their native initializers and destructors.
    unsafe { Library::open(Some(directory.join(name)), RTLD_NOW | RTLD_LOCAL) }
}

fn runtime() -> Result<&'static Runtime, &'static String> {
    RUNTIME
        .get_or_init(|| Runtime::load().map_err(|error| format!("cannot load NIM SDK: {error}")))
        .as_ref()
}

pub(crate) fn preload(name: &str) -> Result<(), String> {
    let runtime = runtime().map_err(Clone::clone)?;
    // The native bridge opens its SDK by basename. Keep the exact bundled library
    // loaded across uninit and reinit. Each init binding preloads at most once.
    open(&runtime.directory.path().join("lib"), name)
        .map(std::mem::forget)
        .map_err(|error| format!("cannot load NIM SDK library {name}: {error}"))
}

pub(crate) unsafe fn symbol<T: Copy>(name: &[u8]) -> Result<T, String> {
    let runtime = runtime().map_err(Clone::clone)?;
    // SAFETY: The caller supplies the exact function type. The bridge is kept loaded
    // for the process lifetime, so the resolved function can outlive this lookup.
    unsafe { runtime.bridge.get::<T>(name) }
        .map(|symbol| *symbol)
        .map_err(|error| format!("cannot resolve NIM SDK function: {error}"))
}

extern "C" fn cleanup() {
    if let Some(Ok(runtime)) = RUNTIME.get() {
        if let Err(error) = std::fs::remove_dir_all(runtime.directory.path()) {
            let _ = writeln!(
                io::stderr(),
                "nim_sys: cannot clean up temporary SDK: {error}"
            );
        }
    }
}

pub(crate) fn load_error(message: &'static str) -> Error {
    Error {
        code: INTERNAL_ERROR,
        desc: message.into(),
        detail: StringMap {
            data: std::ptr::null(),
            len: 0,
        },
    }
}

pub(crate) fn report_load_error(message: &str) {
    let _ = writeln!(io::stderr(), "nim_sys: {message}");
}

pub(crate) unsafe fn complete_with_load_error(
    message: &'static str,
    callback: Option<FailureCallback>,
    user_data: *mut c_void,
) {
    if let Some(callback) = callback {
        // SAFETY: The raw API caller supplies this callback and context. The error
        // and its borrowed description live through the synchronous callback.
        unsafe { callback(&load_error(message), user_data) };
    } else {
        report_load_error(message);
    }
}
