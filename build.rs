//! Build script for perl-embed.
//!
//! 1. Queries `perl -MConfig` to find include/lib paths and features
//! 2. Compiles the C shim (perl-sys/shim.c) against libperl headers
//! 3. Runs bindgen on perl-sys/wrapper.h to generate Rust FFI bindings
//! 4. Links against libperl (static if libperl.a present, else dynamic)
//! 5. Sets cfg(perl_multiplicity) when applicable

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn perl_bin() -> String {
    env::var("PERL_EMBED_PERL").unwrap_or_else(|_| "perl".to_string())
}

fn perl_config(key: &str) -> String {
    let perl = perl_bin();
    println!("cargo:rerun-if-env-changed=PERL_EMBED_PERL");
    let output = Command::new(&perl)
        .args(["-MConfig", "-e", &format!("print $Config{{{key}}}")])
        .output()
        .unwrap_or_else(|e| panic!("Failed to run `{perl} -MConfig`: {e}"));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn main() {
    let archlib = perl_config("archlibexp");
    let core_dir = format!("{archlib}/CORE");
    let ccflags = perl_config("ccflags");
    let multiplicity = perl_config("usemultiplicity");
    let perl_version = perl_config("version");

    println!("cargo:rerun-if-changed=perl-sys/shim.c");
    println!("cargo:rerun-if-changed=perl-sys/wrapper.h");
    println!("cargo:rerun-if-changed=build.rs");

    // ── Detect Perl features ─────────────────────────────────────
    println!("cargo:rustc-check-cfg=cfg(perl_multiplicity)");
    let has_multiplicity = multiplicity == "define";
    if has_multiplicity {
        println!("cargo:rustc-cfg=perl_multiplicity");
    }
    println!("cargo:rustc-env=PERL_EMBED_PERL_VERSION={perl_version}");
    println!(
        "cargo:rustc-env=PERL_EMBED_PERL_MULTIPLICITY={}",
        if has_multiplicity { "1" } else { "0" }
    );

    // Re-export to dependent crates so they can read via env! at compile time.
    println!("cargo:perl_version={perl_version}");
    println!(
        "cargo:perl_multiplicity={}",
        if has_multiplicity { "1" } else { "0" }
    );
    println!("cargo:perl_archlib={archlib}");

    // ── Compile the C shim ───────────────────────────────────────
    let mut cc = cc::Build::new();
    cc.file("perl-sys/shim.c")
        .include(&core_dir)
        .warnings(false);
    for flag in ccflags.split_whitespace() {
        cc.flag(flag);
    }
    cc.compile("perl_embed_shim");

    // ── Link against libperl ─────────────────────────────────────
    println!("cargo:rustc-link-search=native={core_dir}");
    let static_lib = std::path::Path::new(&core_dir).join("libperl.a");
    if static_lib.exists() {
        println!("cargo:rustc-link-lib=static=perl");
    } else {
        println!("cargo:rustc-link-lib=dylib=perl");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{core_dir}");
    }

    // Export libperl symbols so dynamically loaded XS modules
    // (.bundle/.so files) can resolve them at runtime.
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:rustc-link-arg=-Wl,-export_dynamic");
    } else if cfg!(target_os = "linux") {
        println!("cargo:rustc-link-arg=-Wl,-export-dynamic");
        println!("cargo:rustc-link-lib=dylib=pthread");
        println!("cargo:rustc-link-lib=dylib=dl");
        println!("cargo:rustc-link-lib=dylib=m");
        println!("cargo:rustc-link-lib=dylib=crypt");
    }

    // ── Generate Rust bindings ────────────────────────────────────
    let bindings = bindgen::Builder::default()
        .header("perl-sys/wrapper.h")
        .clang_arg(format!("-I{core_dir}"))
        .clang_args(ccflags.split_whitespace())
        .allowlist_function("pe_.*")
        .allowlist_function("perl_alloc")
        .allowlist_function("perl_construct")
        .allowlist_function("perl_destruct")
        .allowlist_function("perl_free")
        .allowlist_function("perl_parse")
        .allowlist_function("perl_run")
        .allowlist_type("PerlInterpreter")
        .allowlist_type("SV")
        .allowlist_type("AV")
        .allowlist_type("HV")
        .allowlist_type("svtype")
        .allowlist_type("STRLEN")
        .derive_debug(true)
        .derive_default(false)
        .layout_tests(false)
        .generate_comments(false)
        .generate()
        .expect("Failed to generate Perl bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("perl_bindings.rs"))
        .expect("Failed to write bindings");
}
