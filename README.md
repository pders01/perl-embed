# perl-embed

Safe Rust wrapper around an embedded Perl interpreter.

`perl-embed` links libperl directly into your Rust binary so you can run Perl
code without spawning `perl(1)` as a subprocess. It uses `bindgen` against a
hand-written C shim that exposes Perl's macro-based public API as real
callable functions.

Use cases: tooling that needs to call CPAN modules in-process (formatters,
linters, parsers, REPLs), language servers for Perl, embedding Perl as a
configuration or scripting layer.

> **Status:** early. Public API may change. Tested on macOS (aarch64) and Linux
> with Perl 5.38 / 5.40 / 5.42, both with and without MULTIPLICITY.

## Quick start

```toml
[dependencies]
perl-embed = { git = "https://github.com/pders01/perl-embed", tag = "v0.1.0" }
```

```rust
use perl_embed::PerlInterp;

fn main() -> Result<(), perl_embed::PerlError> {
    let perl = PerlInterp::new()?;
    let result = perl.eval("2 + 2")?;
    assert_eq!(result, "4");

    perl.use_module("File::Basename")?;
    let name = perl.call("basename", &["/foo/bar.txt"])?;
    assert_eq!(name, "bar.txt");
    Ok(())
}
```

## Requirements

- A Perl installation (5.38+) with development headers. The build script
  finds it via `perl -MConfig`. Set `PERL_EMBED_PERL=/path/to/perl` to
  override the discovery.
- A C compiler (used by `cc` to build the shim).
- `libclang` available for `bindgen`.

The build script links `libperl.a` if present, falling back to the dynamic
library otherwise.

## The export-dynamic flag (binary consumers must read this)

When libperl is statically linked, dynamically loaded XS modules cannot
resolve Perl globals at runtime unless the binary's link line exports
those symbols (`-Wl,-export_dynamic` on macOS, `-Wl,-export-dynamic` on
Linux). Cargo does not propagate `cargo:rustc-link-arg=` from a build
script to consuming crates, so **every binary that depends on perl-embed
must re-emit this flag from its own `build.rs`**:

```rust
// In your binary crate's build.rs
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-arg=-Wl,-export_dynamic");
    } else if cfg!(target_os = "linux") {
        println!("cargo:rustc-link-arg=-Wl,-export-dynamic");
    }
}
```

Without this, loading any XS module (e.g. `Digest::MD5`, `B`, `Storable`)
will fail at runtime with `symbol not found in flat namespace '_PL_na'`.

This is a Cargo limitation, not a perl-embed bug.

## MULTIPLICITY

Perl can be built with `-Dusemultiplicity` to allow multiple independent
interpreters per process. `perl-embed` detects this at build time:

- **MULTIPLICITY enabled:** `PerlInterp` is `Send`. `PerlPool` runs N
  interpreters in parallel, one per thread.
- **MULTIPLICITY disabled (default on most distros):** one interpreter
  per process. `PerlPool` degrades to sequential execution and prints a
  warning when constructed with `n > 1`.

When testing crates that use `perl-embed` against a non-MULTIPLICITY Perl,
pass `--test-threads=1` so tests don't try to spin up multiple
interpreters concurrently:

```sh
cargo test -- --test-threads=1
```

## API surface

```rust
pub struct PerlInterp { /* ... */ }
impl PerlInterp {
    pub fn new() -> Result<Self, PerlError>;
    pub fn eval(&self, code: &str) -> Result<String, PerlError>;       // croaks on error
    pub fn eval_safe(&self, code: &str) -> Result<String, PerlError>;  // captures $@
    pub fn call(&self, sub_name: &str, args: &[&str]) -> Result<String, PerlError>;
    pub fn use_module(&self, module: &str) -> Result<(), PerlError>;
}

pub struct PerlPool { /* ... */ }
impl PerlPool {
    pub fn new(n: usize) -> Result<Self, PerlError>;
    pub fn auto() -> Result<Self, PerlError>;  // sized to CPU count
    pub fn map<T, R, E, F>(&self, items: Vec<T>, f: F) -> Vec<Result<R, E>>;
}

pub fn has_multiplicity() -> bool;
pub fn perl_version() -> &'static str;
pub fn shutdown();  // PERL_SYS_TERM, optional
```

## Local development

If you're hacking on `perl-embed` alongside a consumer (e.g. a sibling
checkout), use Cargo's `[patch]` table to override the git dep with a
local path without committing changes:

```toml
# Consumer's Cargo.toml
[dependencies]
perl-embed = { git = "https://github.com/pders01/perl-embed", tag = "v0.1.0" }

[patch."https://github.com/pders01/perl-embed"]
perl-embed = { path = "../perl-embed" }
```

## License

MIT — see [LICENSE](LICENSE).
