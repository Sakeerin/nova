//! How `nova run`'s JIT finds a C function on Linux (issue #3).
//!
//! cranelift-jit resolves an `extern "C"` function the module imports by
//! its table, then by its lookup functions, its own `dlsym(RTLD_DEFAULT,
//! name)` last. That search sees only the libraries the process has
//! loaded, and on glibc the math functions (`sqrt`, `pow`, `fmod`, `sin`,
//! ...) live in `libm.so.6`, which the `nova` executable does not load, so
//! each was `E0902` under `nova run` while `nova build`'s link, with `-lm`,
//! found it. [`lookup`](crate::jit::lookup) searches the process as the
//! default does, then libm, which it opens once. macOS's libSystem and
//! Windows' `ucrtbase.dll` hold the math functions already, so this module
//! is Linux's alone.
//!
//! Not part of the runtime's C ABI: no `nova_rt_` symbol and no `RtFunc`;
//! only `nova-codegen-cranelift`'s `compile_jit` calls it.

use std::ffi::{c_void, CString};
use std::sync::OnceLock;

/// The C math library's file name on glibc.
const LIBM: &str = "libm.so.6";

/// How the JIT finds a name on Linux, beside cranelift-jit's own lookup:
/// the process's symbols, `dlsym(RTLD_DEFAULT, name)`, as cranelift-jit's
/// lookup searches them, then the C math library's, which a process loads
/// only when something needs it (issue #3). `None` for a name neither
/// holds, and for a name with a NUL in it.
///
/// The process is searched first, so a name that resolves without libm
/// resolves to the same address as before. When `libm.so.6` cannot be
/// opened (musl keeps the math functions in its libc, which the first
/// search has searched; a system without the file), only the first search
/// is made, and a name nothing holds stays `E0902`.
pub fn lookup(name: &str) -> Option<*const u8> {
    let name = CString::new(name).ok()?;
    symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {
        0 => None,
        handle => symbol(handle as *mut c_void, &name),
    })
}

/// `name`'s address in `handle`'s library, or in the process's for
/// `RTLD_DEFAULT`; `None` when it holds no such symbol.
fn symbol(handle: *mut c_void, name: &CString) -> Option<*const u8> {
    // SAFETY: `handle` is `RTLD_DEFAULT` or a handle `dlopen` returned and
    // nothing closes (`libm`), and `name` is a NUL-terminated string that
    // outlives the call. `dlsym` only reads both; a missing symbol is a
    // null pointer, which is `None` here.
    let address = unsafe { libc::dlsym(handle, name.as_ptr()) };
    (!address.is_null()).then_some(address as *const u8)
}

/// The handle of `libm.so.6`, opened on the first call and kept for the
/// life of the process, as an address; 0 when it could not be opened.
fn libm() -> usize {
    static HANDLE: OnceLock<usize> = OnceLock::new();
    *HANDLE.get_or_init(|| {
        let Ok(file) = CString::new(LIBM) else {
            return 0;
        };
        // SAFETY: `file` is a NUL-terminated string that outlives the call.
        // `RTLD_LOCAL` keeps libm's symbols out of the process's global
        // search, so opening it changes no other lookup; the handle is
        // never closed, so the addresses `symbol` hands out stay valid.
        unsafe { libc::dlopen(file.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) as usize }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// libm's `sqrt`, which the test binary does not load, and libc's
    /// `llabs`, which it does, are both found; each call of `lookup`
    /// gives the same address, from the one handle.
    #[test]
    fn lookup_finds_libms_sqrt_and_libcs_llabs() {
        let sqrt = lookup("sqrt").expect("libm's sqrt");
        assert_eq!(lookup("sqrt"), Some(sqrt));
        // SAFETY: `sqrt` is libm's `double sqrt(double)`.
        let f: extern "C" fn(f64) -> f64 = unsafe { std::mem::transmute(sqrt) };
        assert_eq!(f(16.0), 4.0);
        assert!(lookup("llabs").is_some(), "libc's llabs");
        assert!(lookup("fmod").is_some(), "libm's fmod");
    }

    /// A name no library holds, and one with a NUL in it, give `None`.
    #[test]
    fn lookup_gives_none_for_a_name_nothing_holds() {
        assert_eq!(lookup("nova_no_such_symbol_xyz"), None);
        assert_eq!(lookup("sq\0rt"), None);
    }
}
