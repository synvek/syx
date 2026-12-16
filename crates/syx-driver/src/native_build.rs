//! SYX driver native/wasm build face.
//! Extracted in S2-I223 (zero semantics).

use crate::cache_fingerprint::{cache_version_tag, driver_options_with_deps};
use crate::module_ref::ModuleRef;
use crate::native_host_shake::{
    domains_for_module, ensure_shake_archives, format_host_shake_report, workspace_root,
};
use crate::{
    build_unified_mir, compile_module_recursive, compile_native_object,
    compile_project_with_options, driver_error_at, ensure_project_lock, project_cache_dir, BuildProfile, DriverOptions, ModuleGraph,
    NativeBackend,
};
use std::path::{Path, PathBuf};
use syx_diagnostics::{Span, SyxResult};
use syx_mir::MirModule;
use syx_pkg::{load_manifest, load_resolved_packages};

pub fn build_native(root: &Path) -> SyxResult<Vec<u8>> {
    build_native_with_options(root, &DriverOptions::default()).map(|o| o.object)
}

pub struct NativeBuildOutput {
    pub object: Vec<u8>,
    pub executable: Option<PathBuf>,
}

pub fn build_native_with_options(
    root: &Path,
    options: &DriverOptions,
) -> SyxResult<NativeBuildOutput> {
    let project = compile_project_with_options(root, options)?;
    let opts = driver_options_with_deps(root, &project.manifest, options)?;
    let mir = build_unified_mir(
        &project.graph,
        &project.entry,
        root,
        &opts,
        &project.manifest,
    )?;
    let object = compile_native_object(&mir, options)?;
    Ok(NativeBuildOutput {
        object,
        executable: None,
    })
}

pub fn build_native_file(path: &Path) -> SyxResult<Vec<u8>> {
    build_native_file_with_options(path, &DriverOptions::default()).map(|o| o.object)
}

pub(crate) fn project_root_if_manifest_entry(path: &Path) -> Option<PathBuf> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let manifest = load_manifest(parent).ok()?;
    let entry = parent.join(&manifest.main);
    if entry == path {
        Some(parent.to_path_buf())
    } else {
        None
    }
}

pub fn build_native_file_with_options(
    path: &Path,
    options: &DriverOptions,
) -> SyxResult<NativeBuildOutput> {
    if let Some(root) = project_root_if_manifest_entry(path) {
        return build_native_with_options(&root, options);
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    // Same as `syx run` / `compile_project`: discover bin/ + bin/plugins/ hosts
    // before semantic analysis (otherwise `__syx_plugin_*` → S002).
    syx_host_plugin::register_compile_plugin_manifests(parent);
    let manifest = load_manifest(parent).unwrap_or_default();
    let mut opts = options.clone();
    opts.strict_concurrency = manifest.concurrency.strict;
    opts.default_isolation = manifest.concurrency.default_isolation.clone();
    {
        let mut cfg = syx_config::runtime_config();
        cfg.permission.merge_flags(
            manifest.permissions.sandbox,
            manifest.permissions.allow_net,
            manifest.permissions.allow_fs,
            manifest.permissions.allow_env,
            manifest.permissions.allow_process,
            manifest.permissions.allow_plugin,
        );
        syx_config::install_runtime_config(cfg);
    }
    if !manifest.dependencies.is_empty() {
        ensure_project_lock(parent, options)?;
        opts.resolved_packages = Some(load_resolved_packages(parent)?);
    }
    let mut graph = ModuleGraph::default();
    let unit = compile_module_recursive(
        ModuleRef::from_file(path.to_path_buf()),
        parent,
        &mut graph,
        &manifest,
        &opts,
    )?;
    let mir = build_unified_mir(&graph, &unit, parent, &opts, &manifest)?;
    let object = compile_native_object(&mir, options)?;
    Ok(NativeBuildOutput {
        object,
        executable: None,
    })
}

fn native_link_options(root: &Path) -> syx_rt::LinkOptions {
    let manifest = syx_pkg::load_manifest(root).unwrap_or_default();
    let mut opts = syx_rt::LinkOptions::default();
    for p in &manifest.native.lib_paths {
        opts.lib_paths.push(root.join(p));
    }
    for obj in &manifest.native.objects {
        opts.objects.push(root.join(obj));
    }
    opts.libs = manifest.native.libs.clone();
    opts.link_flags = manifest.native.link_flags.clone();
    opts
}

fn link_native_object(
    object: &[u8],
    obj_path: &Path,
    output: &Path,
    options: &DriverOptions,
    link_opts: &syx_rt::LinkOptions,
    mir: &MirModule,
) -> SyxResult<()> {
    let domains = domains_for_module(mir);
    if std::env::var("SYX_NATIVE_HOST_SHAKE_REPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        eprintln!("{}", format_host_shake_report(mir));
    }
    let workspace = workspace_root();
    let artifacts = ensure_shake_archives(&workspace, &domains, options)?;
    // Host-shake `*_install` is emitted inside the AOT object (`syx_host_shake_autoload`
    // via LLVM/inkwell). Do **not** spawn host `cc` / MSVC `cl.exe` — full-native SDKs
    // embed LLD but do not ship a C compiler.

    if let Err(msg) = syx_rt::audit_user_object_undefs(object) {
        return Err(driver_error_at(msg, None, Span::DUMMY, "N002"));
    }
    std::fs::write(obj_path, object).map_err(|e| {
        driver_error_at(
            format!("Failed to write {}: {e}", obj_path.display()),
            None,
            Span::DUMMY,
            "D001",
        )
    })?;
    let mut merged = link_opts.clone();
    merged.rt_profile = options.build_profile.rt_profile_name().to_string();
    merged.rt_archive_override = Some(artifacts.rt_archive.clone());
    merged.extra_archives = artifacts.host_archives.clone();
    for flag in options.build_profile.link_profile_args() {
        merged.link_flags.push(flag.to_string());
    }

    // Prefer in-process / prefix LLD when full-native wired syx-lld into the CLI.
    // LLD must NOT be linked into libsyx_rt.a (that made every native app link pull LLVM).
    // R-39: on Linux, default to host `cc` (via `link_executable_with` below); only try
    // bare/in-process LLD first when SYX_FORCE_LLD=1.
    #[cfg(feature = "full-native")]
    {
        let force_cc = std::env::var("SYX_FORCE_CC_LINK")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let disable_lld = std::env::var("SYX_DISABLE_LLD")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let force_lld = std::env::var("SYX_FORCE_LLD")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        #[cfg(target_os = "linux")]
        let try_lld_first = force_lld && !force_cc && !disable_lld;
        #[cfg(not(target_os = "linux"))]
        let try_lld_first = !force_cc && !disable_lld;
        if try_lld_first && syx_lld::available() {
            let rt = artifacts.rt_archive.clone();
            match syx_rt::native_lld_argv(obj_path, output, &merged, &rt)
                .and_then(|args| syx_lld::run_lld(&args))
            {
                Ok(()) => return Ok(()),
                Err(lld_err) => {
                    if force_lld {
                        return Err(driver_error_at(
                            format!("Failed to link native executable with LLD: {lld_err}"),
                            None,
                            Span::DUMMY,
                            "N003",
                        ));
                    }
                    // Fall through to host cc / link.exe.
                }
            }
        }
    }

    syx_rt::link_executable_with(obj_path, output, &merged).map_err(|e| {
        driver_error_at(
            format!("Failed to link native executable: {e}"),
            None,
            Span::DUMMY,
            "N003",
        )
    })?;
    Ok(())
}

pub fn build_native_executable(
    root: &Path,
    options: &DriverOptions,
    output: &Path,
) -> SyxResult<PathBuf> {
    let entry = load_manifest(root)
        .map(|m| root.join(m.main))
        .unwrap_or_else(|_| root.join("main.sy"));
    if native_build_up_to_date(root, &entry, output, options) {
        return Ok(output.to_path_buf());
    }
    let project = compile_project_with_options(root, options)?;
    let opts = driver_options_with_deps(root, &project.manifest, options)?;
    let mir = build_unified_mir(
        &project.graph,
        &project.entry,
        root,
        &opts,
        &project.manifest,
    )?;
    let object = compile_native_object(&mir, options)?;
    let obj_path = output.with_extension("o");
    let link_opts = native_link_options(root);
    link_native_object(&object, &obj_path, output, options, &link_opts, &mir)?;
    write_native_build_stamp(root, &entry, output, options)?;
    Ok(output.to_path_buf())
}

fn native_build_stamp_path(root: &Path, output: &Path) -> PathBuf {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(output.as_os_str().as_encoded_bytes());
    project_cache_dir(root).join(format!("native_{:x}.stamp", hasher.finalize()))
}

/// Collect package `.sy` (+ `syx.toml`) paths for native stamp fingerprinting.
/// Previously only `main.sy` was hashed, so sibling suite edits were silently ignored.
fn native_stamp_inputs(root: &Path, entry: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| {
                    n == "tests"
                        || n == "target"
                        || n == ".sy-cache"
                        || n == "node_modules"
                        || n == ".git"
                }) {
                    continue;
                }
                // Nested packages have their own stamp when built separately.
                if p.join("syx.toml").is_file() {
                    continue;
                }
                walk(&p, out);
                continue;
            }
            let is_sy = p.extension().and_then(|e| e.to_str()) == Some("sy");
            let is_toml = p.file_name().and_then(|n| n.to_str()) == Some("syx.toml");
            if is_sy || is_toml {
                out.push(p);
            }
        }
    }
    if root.is_dir() {
        walk(root, &mut paths);
    }
    if paths.is_empty() {
        paths.push(entry.to_path_buf());
    }
    paths.sort();
    paths.dedup();
    paths
}

fn hash_file_meta(hasher: &mut sha2::Sha256, path: &Path) {
    use sha2::Digest;
    hasher.update(path.as_os_str().as_encoded_bytes());
    if let Ok(meta) = std::fs::metadata(path) {
        hasher.update(meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified() {
            if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                hasher.update(dur.as_nanos().to_le_bytes());
            }
        }
    }
    if let Ok(bytes) = std::fs::read(path) {
        hasher.update(&bytes);
    }
}

fn native_input_digest(root: &Path, entry: &Path, options: &DriverOptions) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(b"native-stamp-v3\0");
    for path in native_stamp_inputs(root, entry) {
        hash_file_meta(&mut hasher, &path);
    }
    // Relink when bake-in HostFn permission mask changes (CLI / syx.toml / env at build).
    hasher.update([syx_config::runtime_config().permission.to_aot_mask()]);
    // Relink when prebuilt slim RT / host archives change (TaskSpawn, ActorRegister, …).
    let release = options.build_profile == BuildProfile::Release;
    if let Some(rt) = crate::native_host_shake::resolve_rt_archive_for_stamp(release) {
        hash_file_meta(&mut hasher, &rt);
        for name in [
            "libsyx_host_http.a",
            "syx_host_http.lib",
            "libsyx_host_sql.a",
            "syx_host_sql.lib",
            "libsyx_host_tls.a",
            "syx_host_tls.lib",
        ] {
            if let Some(parent) = rt.parent() {
                let host = parent.join(name);
                if host.is_file() {
                    hash_file_meta(&mut hasher, &host);
                }
            }
        }
    }
    hasher.update(cache_version_tag().as_bytes());
    hasher.update(options.native_backend.as_str().as_bytes());
    hasher.update(if options.native_minimal { b"1" } else { b"0" });
    hasher.update(if options.native_no_http { b"1" } else { b"0" });
    hasher.update(if options.native_no_file { b"1" } else { b"0" });
    hasher.update(options.build_profile.cache_tag().as_bytes());
    format!("{:x}", hasher.finalize())
}

fn native_build_stamp_payload(root: &Path, source: &Path, options: &DriverOptions) -> String {
    let source_key = source
        .canonicalize()
        .unwrap_or_else(|_| source.to_path_buf())
        .display()
        .to_string();
    format!(
        "{}\n{}\n{}",
        native_input_digest(root, source, options),
        source_key,
        options.build_profile.cache_tag()
    )
}

fn native_build_up_to_date(
    root: &Path,
    source: &Path,
    output: &Path,
    options: &DriverOptions,
) -> bool {
    if std::env::var("SYX_NATIVE_FORCE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
    {
        return false;
    }
    let stamp = native_build_stamp_path(root, output);
    if !output.is_file() || !stamp.is_file() {
        return false;
    }
    let source_key = source
        .canonicalize()
        .unwrap_or_else(|_| source.to_path_buf())
        .display()
        .to_string();
    let payload = std::fs::read_to_string(&stamp).ok();
    payload.is_some_and(|s| {
        let mut lines = s.lines();
        let fp = lines.next().unwrap_or("");
        let stamped_source = lines.next().unwrap_or("");
        let stamped_profile = lines.next().unwrap_or("");
        fp == native_input_digest(root, source, options)
            && stamped_source == source_key
            && stamped_profile == options.build_profile.cache_tag()
    })
}

fn write_native_build_stamp(
    root: &Path,
    source: &Path,
    output: &Path,
    options: &DriverOptions,
) -> SyxResult<()> {
    let stamp = native_build_stamp_path(root, output);
    if let Some(parent) = stamp.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(stamp, native_build_stamp_payload(root, source, options)).map_err(|e| {
        driver_error_at(
            format!("Failed to write native build stamp: {e}"),
            None,
            Span::DUMMY,
            "D001",
        )
    })?;
    Ok(())
}

pub fn build_native_executable_file(
    path: &Path,
    options: &DriverOptions,
    output: &Path,
) -> SyxResult<PathBuf> {
    let root = path.parent().unwrap_or_else(|| Path::new("."));
    if native_build_up_to_date(root, path, output, options) {
        return Ok(output.to_path_buf());
    }
    if let Some(proj_root) = project_root_if_manifest_entry(path) {
        return build_native_executable(&proj_root, options, output);
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    syx_host_plugin::register_compile_plugin_manifests(parent);
    let manifest = load_manifest(parent).unwrap_or_default();
    let mut opts = options.clone();
    opts.strict_concurrency = manifest.concurrency.strict;
    opts.default_isolation = manifest.concurrency.default_isolation.clone();
    if !manifest.dependencies.is_empty() {
        ensure_project_lock(parent, options)?;
        opts.resolved_packages = Some(load_resolved_packages(parent)?);
    }
    let mut graph = ModuleGraph::default();
    let unit = compile_module_recursive(
        ModuleRef::from_file(path.to_path_buf()),
        parent,
        &mut graph,
        &manifest,
        &opts,
    )?;
    let mir = build_unified_mir(&graph, &unit, parent, &opts, &manifest)?;
    let object = compile_native_object(&mir, options)?;
    let obj_path = output.with_extension("o");
    let link_opts = native_link_options(root);
    link_native_object(&object, &obj_path, output, options, &link_opts, &mir)?;
    write_native_build_stamp(root, path, output, options)?;
    Ok(output.to_path_buf())
}

pub fn run_native_project_with_options(root: &Path, options: &DriverOptions) -> SyxResult<i32> {
    let exe = crate::default_native_executable(root, options.build_profile);
    build_native_executable(root, options, &exe)?;
    let status = std::process::Command::new(&exe).status().map_err(|e| {
        driver_error_at(
            format!("Failed to run {}: {e}", exe.display()),
            None,
            Span::DUMMY,
            "D001",
        )
    })?;
    Ok(status.code().unwrap_or(1))
}

pub fn build_native_llvm(root: &Path) -> SyxResult<Vec<u8>> {
    let mut options = DriverOptions::default();
    options.native_backend = NativeBackend::Llvm;
    build_native_with_options(root, &options).map(|o| o.object)
}

pub fn build_wasm(root: &Path) -> SyxResult<Vec<u8>> {
    build_wasm_with_options(root, &DriverOptions::default())
}

pub fn build_wasm_with_options(root: &Path, options: &DriverOptions) -> SyxResult<Vec<u8>> {
    let project = compile_project_with_options(root, options)?;
    let opts = driver_options_with_deps(root, &project.manifest, options)?;
    let mir = build_unified_mir(
        &project.graph,
        &project.entry,
        root,
        &opts,
        &project.manifest,
    )?;
    syx_wasm_emit::emit_wasm(&mir)
}

pub fn build_wasm_file(path: &Path) -> SyxResult<Vec<u8>> {
    build_wasm_file_with_options(path, &DriverOptions::default())
}

pub fn build_wasm_file_with_options(path: &Path, options: &DriverOptions) -> SyxResult<Vec<u8>> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    syx_host_plugin::register_compile_plugin_manifests(parent);
    let manifest = load_manifest(parent).unwrap_or_default();
    let mut opts = options.clone();
    if !manifest.dependencies.is_empty() {
        ensure_project_lock(parent, options)?;
        opts.resolved_packages = Some(load_resolved_packages(parent)?);
    }
    let mut graph = ModuleGraph::default();
    let unit = compile_module_recursive(
        ModuleRef::from_file(path.to_path_buf()),
        parent,
        &mut graph,
        &manifest,
        &opts,
    )?;
    let mir = build_unified_mir(&graph, &unit, parent, &opts, &manifest)?;
    syx_wasm_emit::emit_wasm(&mir)
}
