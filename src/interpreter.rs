//! Safe wrapper around an embedded Perl interpreter.

use crate::error::PerlError;
use crate::ffi;
use std::ffi::CString;
use std::os::raw::c_char;
use std::ptr;
use std::sync::Once;

type Result<T> = std::result::Result<T, PerlError>;

/// One-time Perl runtime initialization.
/// PERL_SYS_INIT3 must be called exactly once per process before any perl_alloc.
static PERL_INIT: Once = Once::new();

fn ensure_perl_initialized() {
    PERL_INIT.call_once(|| unsafe {
        let mut argc: i32 = 0;
        let mut argv: *mut *mut c_char = ptr::null_mut();
        let mut env: *mut *mut c_char = ptr::null_mut();
        ffi::pe_sys_init3(&mut argc, &mut argv, &mut env);
    });
}

/// Embedded Perl interpreter.
///
/// With MULTIPLICITY: each instance is independent and can be moved to
/// another thread (one thread at a time).
///
/// Without MULTIPLICITY: only one instance per process; not thread-safe.
pub struct PerlInterp {
    ptr: *mut ffi::PerlInterpreter,
}

#[cfg(perl_multiplicity)]
unsafe impl Send for PerlInterp {}

impl PerlInterp {
    /// Boot a new embedded Perl interpreter.
    ///
    /// On first call: PERL_SYS_INIT3.
    /// Then: perl_alloc → PERL_SET_CONTEXT → perl_construct → perl_parse → perl_run.
    pub fn new() -> Result<Self> {
        ensure_perl_initialized();

        unsafe {
            let ptr = ffi::perl_alloc();
            if ptr.is_null() {
                return Err(PerlError::AllocFailed);
            }

            ffi::pe_set_context(ptr);
            ffi::perl_construct(ptr);

            let prog = CString::new("perl-embed").unwrap();
            let dash_e = CString::new("-e").unwrap();
            let zero = CString::new("0").unwrap();
            let mut argv: Vec<*mut c_char> = vec![
                prog.as_ptr() as *mut c_char,
                dash_e.as_ptr() as *mut c_char,
                zero.as_ptr() as *mut c_char,
            ];

            ffi::pe_set_context(ptr);
            let rc = ffi::perl_parse(
                ptr,
                Some(ffi::pe_xs_init),
                argv.len() as i32,
                argv.as_mut_ptr(),
                ptr::null_mut(),
            );
            if rc != 0 {
                ffi::pe_set_context(ptr);
                ffi::perl_destruct(ptr);
                ffi::perl_free(ptr);
                return Err(PerlError::ParseFailed(rc));
            }

            ffi::pe_set_context(ptr);
            let rc = ffi::perl_run(ptr);
            if rc != 0 {
                ffi::pe_set_context(ptr);
                ffi::perl_destruct(ptr);
                ffi::perl_free(ptr);
                return Err(PerlError::RunFailed(rc));
            }

            Ok(Self { ptr })
        }
    }

    fn set_context(&self) {
        unsafe { ffi::pe_set_context(self.ptr) }
    }

    /// Evaluate a Perl expression. Croaks (aborts) on error.
    /// Use `eval_safe` to capture errors.
    pub fn eval(&self, code: &str) -> Result<String> {
        let c_code = CString::new(code).map_err(|_| PerlError::NulByte)?;
        self.set_context();
        unsafe {
            let sv = self.raw_eval_pv(c_code.as_ptr(), 1);
            if sv.is_null() {
                return Err(PerlError::EvalNull);
            }
            self.sv_to_string(sv)
        }
    }

    /// Evaluate Perl code without croaking; capture errors from $@.
    pub fn eval_safe(&self, code: &str) -> Result<String> {
        let c_code = CString::new(code).map_err(|_| PerlError::NulByte)?;
        self.set_context();
        unsafe {
            let sv = self.raw_eval_pv(c_code.as_ptr(), 0);
            if sv.is_null() {
                return Err(PerlError::EvalNull);
            }

            let err_sv = self.raw_get_sv(c"@".as_ptr(), 0);
            if !err_sv.is_null() && self.raw_sv_true(err_sv) {
                let msg = self.sv_to_string(err_sv)?;
                return Err(PerlError::RuntimeError(msg));
            }

            self.sv_to_string(sv)
        }
    }

    /// Call a named Perl subroutine with string arguments. Returns scalar context.
    pub fn call(&self, sub_name: &str, args: &[&str]) -> Result<String> {
        let escaped_args: Vec<String> = args
            .iter()
            .map(|a| {
                let escaped = a.replace('\\', "\\\\").replace('\'', "\\'");
                format!("'{escaped}'")
            })
            .collect();
        let code = format!("{}({})", sub_name, escaped_args.join(", "));
        self.eval(&code)
    }

    /// Load a Perl module (equivalent to `use Module;`)
    pub fn use_module(&self, module: &str) -> Result<()> {
        self.eval_safe(&format!("use {module}; 1"))?;
        Ok(())
    }

    // ── Private helpers that abstract over MULTIPLICITY ──────────

    #[cfg(perl_multiplicity)]
    unsafe fn raw_eval_pv(&self, code: *const c_char, croak: i32) -> *mut ffi::SV {
        unsafe { ffi::pe_eval_pv(self.ptr, code, croak) }
    }
    #[cfg(not(perl_multiplicity))]
    unsafe fn raw_eval_pv(&self, code: *const c_char, croak: i32) -> *mut ffi::SV {
        unsafe { ffi::pe_eval_pv(code, croak) }
    }

    #[cfg(perl_multiplicity)]
    unsafe fn raw_get_sv(&self, name: *const c_char, flags: i32) -> *mut ffi::SV {
        unsafe { ffi::pe_get_sv(self.ptr, name, flags) }
    }
    #[cfg(not(perl_multiplicity))]
    unsafe fn raw_get_sv(&self, name: *const c_char, flags: i32) -> *mut ffi::SV {
        unsafe { ffi::pe_get_sv(name, flags) }
    }

    #[cfg(perl_multiplicity)]
    unsafe fn raw_sv_true(&self, sv: *mut ffi::SV) -> bool {
        unsafe { ffi::pe_SvTRUE(self.ptr, sv) != 0 }
    }
    #[cfg(not(perl_multiplicity))]
    unsafe fn raw_sv_true(&self, sv: *mut ffi::SV) -> bool {
        unsafe { ffi::pe_SvTRUE(sv) != 0 }
    }

    #[cfg(perl_multiplicity)]
    unsafe fn raw_sv_pv(&self, sv: *mut ffi::SV, len: &mut ffi::STRLEN) -> *mut c_char {
        unsafe { ffi::pe_SvPV(self.ptr, sv, len) }
    }
    #[cfg(not(perl_multiplicity))]
    unsafe fn raw_sv_pv(&self, sv: *mut ffi::SV, len: &mut ffi::STRLEN) -> *mut c_char {
        unsafe { ffi::pe_SvPV(sv, len) }
    }

    unsafe fn sv_to_string(&self, sv: *mut ffi::SV) -> Result<String> {
        unsafe {
            let mut len: ffi::STRLEN = 0;
            let ptr = self.raw_sv_pv(sv, &mut len);
            if ptr.is_null() {
                return Ok(String::new());
            }
            let bytes = std::slice::from_raw_parts(ptr as *const u8, len as usize);
            Ok(String::from_utf8_lossy(bytes).into_owned())
        }
    }
}

impl Drop for PerlInterp {
    fn drop(&mut self) {
        unsafe {
            ffi::pe_set_context(self.ptr);
            ffi::perl_destruct(self.ptr);
            ffi::perl_free(self.ptr);
        }
    }
}

/// Explicitly shut down the Perl runtime (PERL_SYS_TERM).
///
/// For a CLI tool the OS reclaims everything on exit; this is mainly
/// for long-running processes that want clean global teardown.
pub fn shutdown() {
    unsafe { ffi::pe_sys_term() }
}
