macro_rules! bridge_api {
    ($($(#[preload($library:literal)])? pub fn $name:ident(
        $($arg:ident: $ty:ty),* $(,)?
    ) $(-> $ret:ty)?;)*) => {
        #[cfg(not(nim_embedded_sdk))]
        extern "C" {
            $(pub fn $name($($arg: $ty),*) $(-> $ret)?;)*
        }

        $(
            #[cfg(nim_embedded_sdk)]
            #[doc = "# Safety\nThe pointer, ownership and callback contracts of the corresponding C API apply."]
            #[allow(clippy::too_many_arguments)]
            pub unsafe extern "C" fn $name($($arg: $ty),*) $(-> $ret)? {
                type Function = unsafe extern "C" fn($($ty),*) $(-> $ret)?;
                static FUNCTION: std::sync::OnceLock<Result<Function, String>> =
                    std::sync::OnceLock::new();
                let function = FUNCTION.get_or_init(|| {
                    $($crate::runtime::preload($library)?;)?
                    // SAFETY: This declaration supplies the native symbol's exact C ABI.
                    unsafe { $crate::runtime::symbol(concat!(stringify!($name), "\0").as_bytes()) }
                });
                match function {
                    // SAFETY: The caller of this raw binding upholds the native API contract.
                    Ok(function) => unsafe { function($($arg),*) },
                    Err(message) => bridge_load_error!(message; ($($ret)?); $($arg),*),
                }
            }
        )*
    };
}

#[cfg(nim_embedded_sdk)]
macro_rules! bridge_load_error {
    ($message:ident; ($ret:ty); $($arg:ident),*) => {
        $crate::runtime::load_error($message)
    };
    ($message:ident; (); $($arg:ident),*) => {
        bridge_load_error!(@find_failure $message; $($arg $arg, )*)
    };
    (@find_failure $message:ident; failure $callback:ident, $($rest:tt)*) => {
        bridge_load_error!(@find_context $message, $callback; $($rest)*)
    };
    (@find_failure $message:ident; $name:ident $arg:ident, $($rest:tt)*) => {
        bridge_load_error!(@find_failure $message; $($rest)*)
    };
    (@find_failure $message:ident;) => {
        $crate::runtime::report_load_error($message)
    };
    (@find_context $message:ident, $callback:ident; user_data $context:ident, $($rest:tt)*) => {
        // SAFETY: The raw API caller supplies the failure callback and its context.
        unsafe { $crate::runtime::complete_with_load_error($message, $callback, $context) }
    };
    (@find_context $message:ident, $callback:ident; $name:ident $arg:ident, $($rest:tt)*) => {
        bridge_load_error!(@find_context $message, $callback; $($rest)*)
    };
}

#[cfg(all(test, nim_embedded_sdk))]
mod tests {
    use std::ffi::c_void;

    bridge_api! {
        pub fn nim_test_missing_async_symbol(
            failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
            user_data: *mut c_void,
        );
    }

    #[test]
    fn missing_async_symbol_calls_failure() {
        unsafe extern "C" fn record(error: *const crate::Error, context: *mut c_void) {
            unsafe { *context.cast::<u32>() = (*error).code };
        }

        let mut code = 0_u32;
        unsafe { nim_test_missing_async_symbol(Some(record), (&mut code as *mut u32).cast()) };
        assert_eq!(code, 190_001);
    }
}
