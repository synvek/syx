use std::path::PathBuf;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os == "linux" {
        println!("cargo:rustc-link-arg=-Wl,--export-dynamic");
    }
    // Phase 124: libsyx_gui dlopen / copy side-car retired. SynUI is linked via syx-vm path dep.

    // `full-native` statically links both wasmtime (whose `helpers.c` defines
    // `__jit_debug_register_code` / `__jit_debug_descriptor` as non-weak
    // `__declspec(dllexport)` on Windows) and the LLVM static archives
    // (`JITLoaderGDB.cpp.obj` defines the same two symbols). On ELF/Mach-O both
    // definitions are weak and merge; MSVC link.exe reports LNK2005/LNK1169
    // instead. Neither JIT registration is reachable from this binary (wasmtime
    // runs Cranelift, syx-llvm only emits objects), so letting the first
    // definition win is safe. Same remedy as `native_lld_argv` in syx-rt.
    if target_os == "windows" && std::env::var_os("CARGO_FEATURE_FULL_NATIVE").is_some() {
        println!("cargo:rustc-link-arg-bins=/FORCE:MULTIPLE");
        // Final-bin link: static libxml2 (xml2s/libxml2s) needs zlib gz* symbols.
        // Emitting from the root crate keeps the archive late on MSVC's link line
        // (order-sensitive). CI copies a canonical zlib.lib into SYX_LLVM_PREFIX/lib.
        link_windows_libxml2_zlib();
    }
}

fn link_windows_libxml2_zlib() {
    println!("cargo:rerun-if-env-changed=SYX_LLVM_PREFIX");
    println!("cargo:rerun-if-env-changed=LLVM_SYS_211_PREFIX");
    let prefix = std::env::var_os("SYX_LLVM_PREFIX")
        .or_else(|| std::env::var_os("LLVM_SYS_211_PREFIX"))
        .map(PathBuf::from);
    let Some(prefix) = prefix else {
        return;
    };
    let lib = prefix.join("lib");
    if !lib.is_dir() {
        return;
    }
    println!("cargo:rustc-link-search=native={}", lib.display());
    for name in ["zlib", "libzs", "zs", "z", "zlibstatic", "zlibstat"] {
        let path = lib.join(format!("{name}.lib"));
        if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            println!("cargo:rustc-link-lib=static={name}");
            return;
        }
    }
    println!(
        "cargo:warning=syx-cli: full-native Windows build did not find zlib.lib \
         (or libzs/zs/z/zlibstatic) under {}; static libxml2 may fail with unresolved gz*",
        lib.display()
    );
}
