//! Embedded Perl interpreter for Rust.
//!
//! Wraps libperl behind a safe Rust API. The C-side macros (`SvIV`, `SvPV`,
//! `newSVpv`, …) are exposed as real C functions via a hand-written shim
//! (`perl-sys/shim.c`); `bindgen` generates Rust FFI bindings at build time.
//!
//! Two MULTIPLICITY modes are supported, detected by `build.rs`:
//! - **MULTIPLICITY**: each `PerlInterp` is independent, can be moved to
//!   another thread, and `PerlPool` runs them in parallel.
//! - **No MULTIPLICITY**: single global interpreter per process; `PerlPool`
//!   degrades to sequential.
//!
//! References: perlembed(1), perlguts(1), perlapi(1).

mod error;
mod ffi;
mod interpreter;
mod pool;

pub use error::PerlError;
pub use interpreter::{PerlInterp, shutdown};
pub use pool::PerlPool;

/// True if libperl was built with MULTIPLICITY.
pub fn has_multiplicity() -> bool {
    cfg!(perl_multiplicity)
}

/// The Perl version this crate was built against (e.g. "5.40.0").
pub fn perl_version() -> &'static str {
    env!("PERL_EMBED_PERL_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boots_interpreter() {
        let perl = PerlInterp::new().expect("Failed to boot Perl");
        drop(perl);
    }

    #[test]
    fn evaluates_arithmetic() {
        let perl = PerlInterp::new().unwrap();
        assert_eq!(perl.eval("2 + 2").unwrap(), "4");
    }

    #[test]
    fn captures_runtime_errors() {
        let perl = PerlInterp::new().unwrap();
        let err = perl.eval_safe("die 'boom'").unwrap_err();
        assert!(err.to_string().contains("boom"));
    }

    #[test]
    fn loads_pure_perl_module() {
        let perl = PerlInterp::new().unwrap();
        perl.use_module("File::Basename").unwrap();
        let result = perl.call("basename", &["/foo/bar/baz.txt"]).unwrap();
        assert_eq!(result, "baz.txt");
    }

    #[test]
    fn loads_xs_module() {
        let perl = PerlInterp::new().unwrap();
        let result = perl.eval_safe("use Digest::MD5; Digest::MD5::md5_hex('test')");
        assert!(result.is_ok(), "XS load failed: {:?}", result.err());
    }

    #[test]
    fn pool_creation() {
        let pool = PerlPool::new(2).unwrap();
        if cfg!(perl_multiplicity) {
            assert_eq!(pool.size(), 2);
        } else {
            assert_eq!(pool.size(), 1);
        }
    }

    #[test]
    fn pool_map_eval() {
        let pool = PerlPool::new(2).unwrap();
        let exprs = vec![
            "1 + 1".to_string(),
            "2 * 3".to_string(),
            "10 - 4".to_string(),
            "'hello'".to_string(),
        ];
        let results: Vec<String> = pool
            .map(exprs, |interp, e| interp.eval(&e))
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(results, vec!["2", "6", "6", "hello"]);
    }
}
