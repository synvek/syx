use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use clap::{Parser, Subcommand};
use miette::IntoDiagnostic;
use syx_config::{self, NativeBackendChoice, SyxRuntimeConfig};
use syx_driver::{
    add_dependency,
    aot_matrix::{print_doctor_summary, run_aot_matrix},
    build_native_executable, build_native_executable_file, build_native_file_with_options,
    build_native_with_options, build_wasm_file_with_options, build_wasm_with_options,
    capabilities::{
        print_capabilities_report, print_ir_capabilities_report, run_capabilities_report,
        run_ir_capabilities_report,
    },
    check_file_with_options, check_project_with_options, compile_file_with_options,
    compile_project_with_options, debug_dap, debug_interactive, default_emit_output,
    default_emit_stem, default_native_executable, default_native_executable_for_source,
    default_native_object, default_native_object_for_source, doc_project, emit_with_options,
    format_check_path_with_policy, format_project_with, install_project_with_mode, lint_project,
    parse_module_dirs,
    project_root_for, publish_package_with_token, repl_eval, resolve_native_backend,
    run_file_with_options, run_project_with_options, run_wasm_file, run_wasm_project_with_options,
    run_wasm_source_with_options, update_dependencies, write_emit_all, BuildProfile,
    DependencyAddSpec, DriverOptions, EmitFormat, InstallMode, NativeBackend,
};

#[derive(Parser)]
#[command(name = "syx", about = "SYX compiler and toolchain", version)]
struct Cli {
    /// Extra module search directories, separated by `;`
    #[arg(long = "module-dir", global = true, value_name = "PATHS")]
    module_dir: Option<String>,

    /// Enable embedded standard library modules (math, io, …); use `--enable-std=false` to disable
    #[arg(long = "enable-std", global = true, default_value_t = true, action = clap::ArgAction::Set)]
    enable_std: bool,

    /// Native codegen backend for `build --native` (`llvm` only; Cranelift removed in SYX 36.0)
    #[arg(long = "backend", global = true, value_name = "BACKEND")]
    backend: Option<String>,

    /// Enable Cranelift JIT tier-2 (default on; redundant unless env forced off)
    #[arg(long = "jit", global = true, action = clap::ArgAction::SetTrue)]
    jit: bool,

    /// Disable Cranelift JIT tier-2 (kill-switch; also `SYX_JIT_TIER2=0`)
    #[arg(long = "no-jit", global = true, action = clap::ArgAction::SetTrue, conflicts_with = "jit")]
    no_jit: bool,

    /// Enable JIT fastpath hot-loop compilation
    #[arg(long = "jit-fastpath", global = true, action = clap::ArgAction::SetTrue)]
    jit_fastpath: bool,

    /// Enable LLVM AOT native codegen path
    #[arg(long = "llvm-aot", global = true, action = clap::ArgAction::SetTrue)]
    llvm_aot: bool,

    /// WASM hybrid AOT emit (use with `--wasm`)
    #[arg(long = "aot", global = true, action = clap::ArgAction::SetTrue)]
    wasm_aot: bool,

    /// WASM 100% mir_exec fallback (debug; use with `--wasm`)
    #[arg(long = "mir-exec-only", global = true, action = clap::ArgAction::SetTrue)]
    wasm_mir_exec_only: bool,

    /// Deny host HTTP in embed opts (soft; not OS isolation — see macro-embed-threat-model)
    #[arg(long = "embed-sandbox", global = true, action = clap::ArgAction::SetTrue)]
    embed_sandbox: bool,

    /// Keep permission sandbox on (default); un-granted domains fail closed
    #[arg(long = "permission-sandbox", global = true, action = clap::ArgAction::SetTrue)]
    permission_sandbox: bool,

    /// Opt out of permission sandbox (; overrides default-on)
    #[arg(
        long = "no-permission-sandbox",
        global = true,
        action = clap::ArgAction::SetTrue,
        conflicts_with = "permission_sandbox"
    )]
    no_permission_sandbox: bool,

    /// Grant `net` domain under permission sandbox (TCP/HTTP HostFns)
    #[arg(long = "allow-net", global = true, action = clap::ArgAction::SetTrue)]
    allow_net: bool,

    /// Grant `fs` domain under permission sandbox (File Read/Write HostFns)
    #[arg(long = "allow-fs", global = true, action = clap::ArgAction::SetTrue)]
    allow_fs: bool,

    /// Grant `env` domain under permission sandbox (EnvGet / EnvSet)
    #[arg(long = "allow-env", global = true, action = clap::ArgAction::SetTrue)]
    allow_env: bool,

    /// Grant `process` domain under permission sandbox (ProcessExec / ProcessSpawn)
    #[arg(long = "allow-process", global = true, action = clap::ArgAction::SetTrue)]
    allow_process: bool,

    /// Grant `plugin` domain under permission sandbox (`__syx_plugin_*` Hosts)
    #[arg(long = "allow-plugin", global = true, action = clap::ArgAction::SetTrue)]
    allow_plugin: bool,

    /// Opt-in HostFn capability-table gate; unsupported calls report S026
    #[arg(long = "ir-capability-gate", global = true, action = clap::ArgAction::SetTrue)]
    ir_capability_gate: bool,

    /// Embed execution timeout in milliseconds
    #[arg(long = "embed-timeout-ms", global = true, value_name = "MS")]
    embed_timeout_ms: Option<u64>,

    /// Embed memory limit in megabytes
    #[arg(long = "embed-memory-mb", global = true, value_name = "MB")]
    embed_memory_mb: Option<u64>,

    /// Disable digest/HMAC Host functions (`import Crypto`)
    #[arg(long = "no-crypto", global = true, action = clap::ArgAction::SetTrue)]
    no_crypto: bool,

    /// Disable SIMD types and operations
    #[arg(long = "no-simd", global = true, action = clap::ArgAction::SetTrue)]
    no_simd: bool,

    /// Disable property wrapper parser/desugar
    #[arg(long = "no-property-wrapper", global = true, action = clap::ArgAction::SetTrue)]
    no_property_wrapper: bool,

    /// Disable user `#macro` param gensym hygiene
    #[arg(long = "no-macro-hygiene", global = true, action = clap::ArgAction::SetTrue)]
    no_macro_hygiene: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a SYX project or source file
    Build {
        path: Option<PathBuf>,
        #[arg(long)]
        release: bool,
        #[arg(long)]
        debug: bool,
        #[arg(long)]
        native: bool,
        #[arg(long)]
        minimal: bool,
        #[arg(long)]
        no_http: bool,
        #[arg(long)]
        no_file: bool,
        #[arg(long)]
        object: bool,
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
        #[arg(long)]
        wasm: bool,
    },
    /// Compile and run a SYX project or source file
    ///
    /// Option order: `syx run [OPTIONS] [PATH] [-- <ARGS>…]`
    /// (flags after `run`, before the file/project; program args after `--`).
    #[command(after_help = "\
Examples:\n  \
  syx run examples/hello.sy\n  \
  syx run --wasm examples/hello.sy\n  \
  syx run --gui-visible examples/file_tool\n  \
  syx run examples/hello.sy -- alice --verbose\n  \
    → Process.args() == [\"…/hello.sy\", \"alice\", \"--verbose\"]\n")]
    Run {
        /// `.sy` source file, or a project directory with `syx.toml` / package `.sy` files
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Run via the WASM backend (`.sy`, project dir, or `.wasm`)
        #[arg(long)]
        wasm: bool,
        /// Entry function to invoke (WASM / AOT path; default: `main`)
        #[arg(long, default_value = "main")]
        invoke: String,
        /// Show real OS windows (`SYX_GUI_VISIBLE=1`)
        #[arg(long = "gui-visible")]
        gui_visible: bool,
        /// Opt in to `target/cache/` incremental MIR/prelude disk cache (off by default)
        #[arg(long = "with-cache")]
        with_cache: bool,
        /// Forward to a local `syx daemon` (Unix; also `SYX_USE_DAEMON=1`)
        #[arg(long = "daemon")]
        use_daemon: bool,
        /// Program arguments after `--` (become `Process.args()`; argv[0] is PATH)
        #[arg(last = true, value_name = "ARGS")]
        args: Vec<String>,
    },
    /// Keep a warm prelude process for fast `syx run --daemon` (Unix)
    #[cfg(unix)]
    Daemon {
        #[command(subcommand)]
        command: DaemonCommands,
    },
    /// Type-check without emitting artifacts
    Check { path: Option<PathBuf> },
    /// Check book doctest fences (SA-5-05 MVP: en library-guide by default)
    Doctest {
        /// Book tree: `library-guide` (default) or `language-guide`
        #[arg(long, default_value = "library-guide")]
        book: String,
        /// Also scan the zh-cn tree for the same book
        #[arg(long)]
        zh: bool,
        /// Extra args forwarded to scripts/book_pass_rate.py
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Run project tests
    Test {
        path: Option<PathBuf>,
        /// Run only tests whose filename contains this substring
        #[arg(long)]
        filter: Option<String>,
        /// Report format: human (default), json, tap, or junit
        #[arg(long, default_value = "human", value_parser = ["human", "json", "tap", "junit"])]
        format: String,
    },
    /// Run allowlisted Criterion / Instant benchmarks
    #[command(hide = true)]
    Bench {
        /// Criterion / Instant bench name (allowlisted)
        name: Option<String>,
        /// Print allowlisted bench names and exit (does not invoke cargo)
        #[arg(long)]
        list: bool,
    },
    /// Collect LLVM code coverage for native tests
    #[command(hide = true)]
    Cov,
    /// Run the syx_smoke fuzz target
    #[command(hide = true)]
    Fuzz,
    /// Run property-based smoke tests
    #[command(hide = true)]
    Prop,
    /// Install project packages into the local toolchain
    Install {
        path: Option<PathBuf>,
        /// Require existing syx.lock and pin from it (fail-closed)
        #[arg(long)]
        locked: bool,
    },
    /// Format `.sy` source files
    Format {
        path: Option<PathBuf>,
        /// Check formatting only; exit non-zero if files would change
        #[arg(long)]
        check: bool,
        /// Allow CST001→AST lossy rewrite (may drop comments/trivia). Default refuses.
        #[arg(long)]
        allow_lossy: bool,
    },
    /// Lint `.sy` source files
    Lint { path: Option<PathBuf> },
    /// Start an interactive or DAP debugger session
    Debug {
        path: Option<PathBuf>,
        /// DAP JSON-lines protocol on stdin/stdout (for IDE adapters)
        #[arg(long)]
        dap: bool,
    },
    /// Start an interactive REPL
    Repl,
    /// Add a dependency to the project
    Add {
        name: String,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        git: Option<String>,
        #[arg(long, default_value = "1.0")]
        version: String,
        #[arg(long)]
        rev: Option<String>,
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Update project dependencies
    Update { path: Option<PathBuf> },
    /// Publish a package to a registry
    Publish {
        path: Option<PathBuf>,
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        token: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Initialize a new SYX project from a template
    Init {
        path: PathBuf,
        // S3-I83: default aligns with trusted VM / `syx run` path (not LLVM native).
        #[arg(long, default_value = "vm")]
        template: String,
    },
    /// Generate API documentation from a `.sy` file or directory of sources
    Doc { path: Option<PathBuf> },
    /// Emit bytecode / IR (SYXBC, MIR, WASM, WAT, LLVM, CLIF)
    Emit {
        path: Option<PathBuf>,
        /// Output format: syxbc, mir, wasm, wat, llvm, clif, or all
        #[arg(long)]
        format: String,
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
    },
    /// Language server (LSP over stdin/stdout)
    Lsp {
        /// Accepted for vscode-languageclient compatibility; LSP always uses stdio.
        #[arg(long, hide = true)]
        stdio: bool,
    },
    /// Manage host plugins
    Plugin {
        #[command(subcommand)]
        command: PluginCommands,
    },
    /// Run toolchain health checks
    Doctor {
        /// Print WASM AOT strict/full matrix tier breakdown
        #[arg(long)]
        aot_matrix: bool,
        /// Print capability matrix from packages/internal/capabilities.toml
        #[arg(long)]
        capabilities: bool,
        /// Print MirOp/HostFn IR capability summary
        #[arg(long)]
        ir_capabilities: bool,
        /// Print native SDK layout next to this `syx` (rt archive / optional sysroot)
        #[arg(long)]
        native_sdk: bool,
        /// Report which host domains a `.sy` file would link for native shake
        #[arg(long)]
        native_host_shake: Option<PathBuf>,
        /// Print native link profile / host-shake summary (alias surface for docs)
        #[arg(long)]
        native_profile_report: bool,
    },
}

#[cfg(unix)]
#[derive(Subcommand)]
enum DaemonCommands {
    /// Start the daemon (blocks; listens on `$SYX_DAEMON_SOCK` or default tmp sock)
    Start {
        #[arg(long)]
        sock: Option<PathBuf>,
    },
    /// Ask the daemon to exit
    Stop {
        #[arg(long)]
        sock: Option<PathBuf>,
    },
    /// Health check
    Ping {
        #[arg(long)]
        sock: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum PluginCommands {
    /// Verify plugin manifest or `.syxplugin` bundle signature
    Verify { path: PathBuf },
    /// Build plugin cdylib and generate SYX wrapper module
    Build {
        path: PathBuf,
        #[arg(long, default_value = "generated")]
        out: PathBuf,
    },
    /// Install plugin into `.syx/plugins/`
    Install {
        path: PathBuf,
        #[arg(long, default_value = ".")]
        project: PathBuf,
    },
}

fn main() {
    // Keep `syx_user_*` stubs linked for `syx_rt_start` (MSVC / Linux rust-lld).
    syx_driver::ensure_host_rt_link_stubs();
    let args: Vec<String> = std::env::args().collect();
    if syx_macro::is_macro_sandbox_child_argv(&args) {
        if let Err(e) = syx_macro::macro_sandbox_child_main() {
            eprintln!("{e}");
            process::exit(1);
        }
        return;
    }
    if let Err(err) = run() {
        eprintln!("{err:?}");
        process::exit(1);
    }
}

fn run() -> miette::Result<()> {
    let cli = Cli::parse();
    let native_backend = resolve_native_backend(cli.backend.as_deref()).into_diagnostic()?;
    let backend_choice = NativeBackendChoice::Llvm;
    let jit = if cli.no_jit {
        Some(false)
    } else if cli.jit {
        Some(true)
    } else {
        None
    };
    syx_config::install_runtime_config(SyxRuntimeConfig::from_cli(
        jit,
        if cli.jit_fastpath { Some(true) } else { None },
        cli.enable_std,
        if cli.no_crypto { Some(false) } else { None },
        if cli.no_simd { Some(false) } else { None },
        if cli.no_property_wrapper {
            Some(false)
        } else {
            None
        },
        if cli.no_macro_hygiene {
            Some(false)
        } else {
            None
        },
        if cli.embed_sandbox { Some(true) } else { None },
        cli.embed_timeout_ms,
        cli.embed_memory_mb,
        if cli.llvm_aot { Some(true) } else { None },
        if cli.wasm_aot { Some(true) } else { None },
        if cli.wasm_mir_exec_only {
            Some(true)
        } else {
            None
        },
        Some(backend_choice),
        // Three-state: --permission-sandbox → true; --no-permission-sandbox → false; else Default.
        if cli.permission_sandbox {
            Some(true)
        } else if cli.no_permission_sandbox {
            Some(false)
        } else {
            None
        },
        if cli.allow_net { Some(true) } else { None },
        if cli.allow_fs { Some(true) } else { None },
        if cli.allow_env { Some(true) } else { None },
        if cli.allow_process { Some(true) } else { None },
        if cli.allow_plugin { Some(true) } else { None },
        if cli.ir_capability_gate {
            Some(true)
        } else {
            None
        },
    ));
    // J0: refresh VM JIT gate cache so `--jit` / `--no-jit` match config (not stale env cache).
    syx_driver::reset_jit_env_gates();
    let options = driver_options(
        cli.module_dir.as_deref(),
        cli.enable_std,
        native_backend,
        BuildProfile::Debug,
    );
    match cli.command {
        Commands::Build {
            path,
            release,
            debug,
            native,
            minimal,
            no_http,
            no_file,
            object,
            output,
            wasm,
        } => {
            let path = resolve_path(path);
            let profile = if debug && release {
                return Err(miette::miette!(
                    "syx build: --debug and --release are mutually exclusive"
                ));
            } else if release {
                BuildProfile::Release
            } else {
                BuildProfile::Debug
            };
            let project_root = project_root_for(&path);
            let mut options = driver_options(
                cli.module_dir.as_deref(),
                cli.enable_std,
                native_backend,
                profile,
            );
            // Build is a compile workflow — enable target/cache incremental artifacts.
            options.incremental_cache = true;
            options.native_minimal = minimal;
            options.native_no_http = no_http;
            options.native_no_file = no_file;
            if native {
                let backend = options.native_backend.as_str();
                if path.is_dir() {
                    if object {
                        let out =
                            output.unwrap_or_else(|| default_native_object(&project_root, profile));
                        let bytes = build_native_with_options(&path, &options).into_diagnostic()?;
                        if let Some(parent) = out.parent() {
                            std::fs::create_dir_all(parent).into_diagnostic()?;
                        }
                        std::fs::write(&out, bytes.object).into_diagnostic()?;
                        println!("Built native object {} ({backend})", out.display());
                    } else {
                        let out = output
                            .unwrap_or_else(|| default_native_executable(&project_root, profile));
                        if let Some(parent) = out.parent() {
                            std::fs::create_dir_all(parent).into_diagnostic()?;
                        }
                        let exe =
                            build_native_executable(&path, &options, &out).into_diagnostic()?;
                        println!("Built native executable {} ({backend})", exe.display());
                    }
                } else if path.extension().and_then(|e| e.to_str()) == Some("sy") {
                    if object {
                        let out = output
                            .unwrap_or_else(|| default_native_object_for_source(&path, profile));
                        if let Some(parent) = out.parent() {
                            std::fs::create_dir_all(parent).into_diagnostic()?;
                        }
                        let bytes =
                            build_native_file_with_options(&path, &options).into_diagnostic()?;
                        std::fs::write(&out, bytes.object).into_diagnostic()?;
                        println!("Built native object {} ({backend})", out.display());
                    } else {
                        let out = output.unwrap_or_else(|| {
                            default_native_executable_for_source(&path, profile)
                        });
                        if let Some(parent) = out.parent() {
                            std::fs::create_dir_all(parent).into_diagnostic()?;
                        }
                        let exe = build_native_executable_file(&path, &options, &out)
                            .into_diagnostic()?;
                        println!("Built native executable {} ({backend})", exe.display());
                    }
                } else {
                    return Err(miette::miette!(
                        "syx build --native requires a project directory or .sy file"
                    ));
                }
            } else if cli.backend.is_some() {
                return Err(miette::miette!(
                    "syx build --backend requires --native (--backend llvm only applies to native builds)"
                ));
            } else if wasm {
                let (bytes, out) = if path.is_dir() {
                    (
                        build_wasm_with_options(&path, &options).into_diagnostic()?,
                        path.join("main.wasm"),
                    )
                } else if path.extension().and_then(|e| e.to_str()) == Some("sy") {
                    (
                        build_wasm_file_with_options(&path, &options).into_diagnostic()?,
                        path.with_extension("wasm"),
                    )
                } else {
                    return Err(miette::miette!(
                        "syx build --wasm requires a project directory or .sy file"
                    ));
                };
                std::fs::write(&out, bytes).into_diagnostic()?;
                println!("Built wasm {}", out.display());
            } else if path.is_dir() {
                let manifest = syx_pkg::load_manifest(&path).into_diagnostic()?;
                if let Some(plan) =
                    syx_driver::build_syx::load_build_plan(&path, &manifest).into_diagnostic()?
                {
                    if plan.tasks.iter().any(|t| t.target.is_some()) {
                        let mut manifest = manifest;
                        let executed = syx_driver::build_syx::execute_build_plan(
                            &plan,
                            &mut options,
                            &mut manifest,
                            &path,
                        )
                        .into_diagnostic()?;
                        println!("Built {} (tasks: {})", path.display(), executed.join(" → "));
                    } else {
                        compile_project_with_options(&path, &options).into_diagnostic()?;
                        println!("Built {}", path.display());
                    }
                } else {
                    compile_project_with_options(&path, &options).into_diagnostic()?;
                    println!("Built {}", path.display());
                }
            } else {
                compile_file_with_options(&path, &options).into_diagnostic()?;
                println!("Built {}", path.display());
            }
        }
        Commands::Run {
            path,
            wasm,
            invoke,
            gui_visible,
            with_cache,
            use_daemon,
            args: program_args,
        } => {
            if gui_visible {
                std::env::set_var("SYX_GUI_VISIBLE", "1");
                // Default HOLD unless explicitly disabled (CI sets SYX_GUI_HOLD=0).
                if std::env::var_os("SYX_GUI_HOLD").is_none() {
                    std::env::set_var("SYX_GUI_HOLD", "1");
                }
                // SynUI desktop run shares the same opt-in as --gui-visible.
                if std::env::var_os("SYX_SYNUI_RUN").is_none() {
                    std::env::set_var("SYX_SYNUI_RUN", "1");
                }
                syx_driver::require_gui_dylib_if_visible();
                let _ = syx_driver::ensure_gui_loaded();
            }
            let mut options = options;
            options.incremental_cache = with_cache;
            // Interpret-only VM-image fastpath: keep prelude snapshot bytecode.
            // `run --wasm` still needs stdlib MIR merge (Call targets like
            // Hasher_newHasher must exist as module functions for hard-zero AOT).
            // `wasm=true` → stdlib_mir=true; plain `run` → false.
            options.stdlib_mir = wasm;
            let path = resolve_path(path);
            require_syx_target(&path, "run")?;
            // `Process.args()`: [PATH, …ARGS] when `--` args are present; otherwise
            // leave host default (`std::env::args()`). Always install when ARGS given.
            if !program_args.is_empty() {
                let mut argv = Vec::with_capacity(1 + program_args.len());
                argv.push(path.display().to_string());
                argv.extend(program_args.iter().cloned());
                syx_driver::set_process_argv(Some(argv));
            }
            #[cfg(unix)]
            {
                let want_daemon = use_daemon
                    || std::env::var_os("SYX_USE_DAEMON")
                        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                        .unwrap_or(false);
                if want_daemon {
                    let sock = syx_driver::default_daemon_sock();
                    if !syx_driver::daemon_available(&sock) {
                        return Err(miette::miette!(
                            "syx daemon not running (sock {}). Start with: syx daemon start",
                            sock.display()
                        ));
                    }
                    let abs = std::fs::canonicalize(&path).unwrap_or(path.clone());
                    let req = if wasm {
                        syx_driver::DaemonRequest::RunWasm {
                            path: abs.to_string_lossy().into_owned(),
                            with_cache,
                            entry: invoke.clone(),
                            args: program_args.clone(),
                        }
                    } else {
                        syx_driver::DaemonRequest::Run {
                            path: abs.to_string_lossy().into_owned(),
                            with_cache,
                            args: program_args.clone(),
                        }
                    };
                    let resp = syx_driver::daemon_request(&sock, &req)
                        .map_err(|e| miette::miette!("{e}"))?;
                    if !resp.stdout.is_empty() {
                        print!("{}", resp.stdout);
                    }
                    if !resp.stderr.is_empty() {
                        eprint!("{}", resp.stderr);
                    }
                    process::exit(resp.exit_code);
                }
            }
            #[cfg(not(unix))]
            let _ = use_daemon;
            if wasm {
                let exit_code = if path.is_dir() {
                    run_wasm_project_with_options(&path, &invoke, &options).into_diagnostic()?
                } else if path.extension().and_then(|e| e.to_str()) == Some("wasm") {
                    run_wasm_file(&path, &invoke).into_diagnostic()?
                } else if path.extension().and_then(|e| e.to_str()) == Some("sy") {
                    run_wasm_source_with_options(&path, &invoke, &options).into_diagnostic()?
                } else {
                    return Err(miette::miette!(
                        "syx run --wasm requires a project directory, .sy file, or .wasm file"
                    ));
                };
                process::exit(exit_code as i32);
            } else if path.is_dir() {
                run_project_with_options(&path, &options).into_diagnostic()?;
            } else {
                run_file_with_options(&path, &options).into_diagnostic()?;
            }
        }
        Commands::Check { path } => {
            let path = resolve_path(path);
            require_syx_target(&path, "check")?;
            let check_result = if path.is_dir() {
                // S1-I24: project check aggregates parse multi-diag across .sy files.
                check_project_with_options(&path, &options)
            } else {
                // S1-I21/I22: single-file check surfaces capped parse (+ semantic) multi-diag.
                check_file_with_options(&path, &options).map(|_| ())
            };
            match check_result {
                Ok(()) => {}
                Err(diags) => {
                    for d in &diags {
                        eprintln!("{d}");
                    }
                    process::exit(1);
                }
            }
            println!("Check passed for {}", path.display());
        }
        Commands::Doctest { book, zh, args } => {
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let root = project_root_for(&cwd);
            let script = root.join("scripts/book_pass_rate.py");
            if !script.is_file() {
                return Err(miette::miette!(
                    "doctest runner missing: {}",
                    script.display()
                ));
            }
            let syx_bin = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("syx"));
            let mut cmd = Command::new("python3");
            cmd.arg(&script).arg("--syx").arg(&syx_bin).arg("--strict");
            match book.as_str() {
                "library-guide" => {
                    cmd.arg("--library-guide");
                }
                "language-guide" => {}
                other => {
                    return Err(miette::miette!(
                        "unknown --book {other}; expected library-guide or language-guide"
                    ));
                }
            }
            if zh {
                cmd.arg("--zh");
            }
            for a in args {
                cmd.arg(a);
            }
            let status = cmd.status().into_diagnostic()?;
            if !status.success() {
                process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Test {
            path,
            filter,
            format,
        } => {
            let path = resolve_path(path);
            let mut fmt = syx_driver::TestOutputFormat::parse(&format).unwrap_or_default();
            // Preserve Ladder 84 env: SYX_TEST_TAP=1 with default human → TAP.
            if matches!(fmt, syx_driver::TestOutputFormat::Human) {
                let tap_env = std::env::var("SYX_TEST_TAP")
                    .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                    .unwrap_or(false);
                if tap_env {
                    fmt = syx_driver::TestOutputFormat::Tap;
                }
            }
            let report =
                syx_driver::test_project_with_format(&path, &options, filter.as_deref(), fmt)
                    .into_diagnostic()?;
            match fmt {
                syx_driver::TestOutputFormat::Json => {
                    println!("{}", report.to_json_string().into_diagnostic()?);
                    if report.failed > 0 {
                        process::exit(1);
                    }
                    if report.passed == 0 && report.skipped > 0 {
                        return Err(miette::miette!("no tests matched filter"));
                    }
                }
                syx_driver::TestOutputFormat::Junit => {
                    print!("{}", report.to_junit_xml_string());
                    if report.failed > 0 {
                        process::exit(1);
                    }
                    if report.passed == 0 && report.skipped > 0 {
                        return Err(miette::miette!("no tests matched filter"));
                    }
                }
                syx_driver::TestOutputFormat::Tap => {
                    // TAP already printed by driver.
                    if report.passed == 0 && report.skipped > 0 {
                        return Err(miette::miette!("no tests matched filter"));
                    }
                }
                syx_driver::TestOutputFormat::Human => {
                    println!(
                        "ok {} passed{}",
                        report.passed,
                        if report.skipped > 0 {
                            format!(", {} skipped", report.skipped)
                        } else {
                            String::new()
                        }
                    );
                    if report.passed == 0 && report.skipped > 0 {
                        return Err(miette::miette!("no tests matched filter"));
                    }
                }
            }
        }
        Commands::Bench { name, list } => {
            const ALLOWLIST: &[&str] = &[
                "path_join_criterion",
                "http_response_criterion",
                "sql_exec_criterion",
                "tcp_connect_criterion",
                "compile_bench",
            ];
            if list {
                for b in ALLOWLIST {
                    println!("{b}");
                }
            } else {
                let Some(name) = name.as_deref() else {
                    return Err(miette::miette!(
                        "usage: syx bench <name> | syx bench --list\n\
                         allowlisted: {}",
                        ALLOWLIST.join(", ")
                    ));
                };
                if !ALLOWLIST.contains(&name) {
                    return Err(miette::miette!(
                        "unknown bench `{name}`; use `syx bench --list`\n\
                         allowlisted: {}",
                        ALLOWLIST.join(", ")
                    ));
                }
                let status = Command::new("cargo")
                    .args(["bench", "-p", "syx-driver", "--bench", name])
                    .status()
                    .into_diagnostic()?;
                if !status.success() {
                    process::exit(status.code().unwrap_or(1));
                }
            }
        }
        Commands::Cov => {
            let status = match Command::new("cargo")
                .args([
                    "llvm-cov",
                    "-p",
                    "syx-driver",
                    "--test",
                    "native",
                    "--no-report",
                ])
                .status()
            {
                Ok(s) => s,
                Err(e) => {
                    return Err(miette::miette!(
                        "failed to run `cargo llvm-cov` ({e}); install with:\n\
                         cargo install cargo-llvm-cov"
                    ));
                }
            };
            if !status.success() {
                // Common case: llvm-cov subcommand missing → cargo exits non-zero.
                eprintln!(
                    "note: `syx cov` requires cargo-llvm-cov; install with:\n\
                     cargo install cargo-llvm-cov"
                );
                process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Fuzz => {
            let status = match Command::new("cargo")
                .args(["fuzz", "run", "syx_smoke"])
                .status()
            {
                Ok(s) => s,
                Err(e) => {
                    return Err(miette::miette!(
                        "failed to run `cargo fuzz` ({e}); install with:\n\
                         cargo install cargo-fuzz\n\
                         note: fuzz/ scaffold met (W948); CI fuzz first-slice met (W950; -runs=1)"
                    ));
                }
            };
            if !status.success() {
                eprintln!(
                    "note: `syx fuzz` requires cargo-fuzz + fuzz/ scaffold with target `syx_smoke`;\n\
                     install: cargo install cargo-fuzz\n\
                     scaffold met (W948); CI fuzz first-slice met (W950; -runs=1); unbounded fuzz GA unmet"
                );
                process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Prop => {
            let status = match Command::new("cargo")
                .args(["test", "-p", "syx-driver", "--test", "property_smoke"])
                .status()
            {
                Ok(s) => s,
                Err(e) => {
                    return Err(miette::miette!(
                        "failed to run `cargo test` ({e})\n\
                         note: `syx prop` → `cargo test -p syx-driver --test property_smoke`"
                    ));
                }
            };
            if !status.success() {
                eprintln!(
                    "note: `syx prop` delegates to `cargo test -p syx-driver --test property_smoke`;\n\
                     property_smoke harness met (W947); CI property first-slice met (W949); proptestest GA still unmet"
                );
                process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Install { path, locked } => {
            let path = resolve_path(path);
            let mode = if locked {
                InstallMode::Locked
            } else {
                InstallMode::Auto
            };
            let report = install_project_with_mode(&path, mode).into_diagnostic()?;
            println!(
                "Installed {} package(s) for {}",
                report.package_count,
                path.display()
            );
        }
        Commands::Format {
            path,
            check,
            allow_lossy,
        } => {
            let path = resolve_path(path);
            if check {
                let report = format_check_path_with_policy(&path, allow_lossy).into_diagnostic()?;
                println!(
                    "format --check: {} file(s); would_change={}; failed={}",
                    report.checked, report.would_change, report.failed
                );
                for (file, msg) in &report.failures {
                    println!("  {}: {}", file.display(), msg);
                }
                if !report.ok() {
                    process::exit(1);
                }
            } else {
                format_project_with(&path, allow_lossy).into_diagnostic()?;
                println!("Formatted {}", path.display());
            }
        }
        Commands::Lint { path } => {
            let path = resolve_path(path);
            let issues = lint_project(&path).into_diagnostic()?;
            for issue in issues {
                println!("[{}] {}", issue.code, issue.message);
            }
        }
        Commands::Debug { path, dap } => {
            let path = resolve_path(path);
            if dap {
                debug_dap(&path, &options).into_diagnostic()?;
            } else {
                debug_interactive(&path, &options).into_diagnostic()?;
            }
        }
        Commands::Repl => {
            repl_loop()?;
        }
        Commands::Add {
            name,
            path,
            git,
            version,
            rev,
            registry,
            project,
        } => {
            let root = resolve_path(project);
            let spec = if let Some(git_url) = git {
                DependencyAddSpec::git(git_url, version, rev)
            } else if let Some(ref path) = path {
                DependencyAddSpec {
                    version,
                    path: Some(path.clone()),
                    git: None,
                    rev: None,
                    registry: registry.clone(),
                }
            } else if let Some(reg) = registry {
                DependencyAddSpec {
                    version,
                    path: None,
                    git: None,
                    rev: None,
                    registry: Some(reg),
                }
            } else {
                return Err(miette::miette!(
                    "syx add requires --path, --git, or --registry for dependency source"
                ));
            };
            add_dependency(&root, &name, spec).into_diagnostic()?;
            if let Some(p) = &path {
                println!("Added dependency {name} -> {p}");
            } else {
                println!("Added dependency {name} from git");
            }
        }
        Commands::Update { path } => {
            let path = resolve_path(path);
            update_dependencies(&path).into_diagnostic()?;
            println!("Updated dependencies for {}", path.display());
        }
        Commands::Publish {
            path,
            registry,
            token,
            dry_run,
        } => {
            let path = resolve_path(path);
            let registry = registry
                .or_else(|| std::env::var("SYX_REGISTRY").ok())
                .unwrap_or_else(|| "https://packages.sy.dev".into());
            if dry_run {
                syx_pkg::require_publish_lock(&path).into_diagnostic()?;
                let manifest = syx_pkg::load_manifest(&path).into_diagnostic()?;
                println!(
                    "dry-run publish {}@{} -> {}",
                    manifest.name, manifest.version, registry
                );
            } else {
                publish_package_with_token(&path, Some(registry.as_str()), token.as_deref())
                    .into_diagnostic()?;
                println!("Published {}", path.display());
            }
        }
        Commands::Init { path, template } => {
            std::fs::create_dir_all(&path).into_diagnostic()?;
            let (main, build) = match template.as_str() {
                "wasm" => (
                    r#"func main() {
    print("wasm")
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
    features {
        wasm_aot = true
    }
}
"#,
                ),
                "plugin" => (
                    r#"func main() {
    print("plugin")
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
}
"#,
                ),
                "lib" => (
                    r#"public func hello() {
    print("lib")
}

func main() {
    hello()
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
}
"#,
                ),
                // S3-I83: explicit vm arm — default trusted backend scaffold.
                "vm" => (
                    r#"func main() {
    print("vm")
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
}
"#,
                ),
                // Explicit native scaffold (opt-in; default build ≠ verified runnable).
                "native" => (
                    r#"func main() {
    print("native")
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
}
"#,
                ),
                // Unknown template names keep native-shaped scaffold (no hard fail).
                _ => (
                    r#"func main() {
    print("native")
}
"#,
                    r#"build {
    compileOptions {
        optLevel = release
    }
}
"#,
                ),
            };
            std::fs::write(path.join("main.sy"), main).into_diagnostic()?;
            std::fs::write(path.join("build.syb"), build).into_diagnostic()?;
            // `.syb` = Sy Build config (declarative DSL), not Sy source (`.sy`).
            std::fs::write(
                path.join("syx.toml"),
                r#"name = "demo"
version = "0.1.0"
main = "main.sy"
build = "build.syb"
"#,
            )
            .into_diagnostic()?;
            println!("Initialized {} template at {}", template, path.display());
        }
        Commands::Doc { path } => {
            let path = resolve_path(path);
            let markdown = doc_project(&path).into_diagnostic()?;
            let doc_root = if path.is_file() {
                path.parent()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
            } else {
                path.clone()
            };
            let out = doc_root.join("docs").join("api.md");
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).into_diagnostic()?;
            }
            std::fs::write(&out, markdown).into_diagnostic()?;
            println!("Generated {}", out.display());
        }
        Commands::Emit {
            path,
            format,
            output,
        } => {
            let path = resolve_path(path);
            let format = match EmitFormat::parse(&format) {
                Some(f) => f,
                None => {
                    return Err(miette::miette!(
                        "unknown emit format '{format}' (expected syxbc, mir, wasm, wat, llvm, clif, or all)"
                    ));
                }
            };
            let artifacts = emit_with_options(&path, format, &options).into_diagnostic()?;
            let stem = default_emit_stem(&path);
            if format == EmitFormat::All {
                let dir = output.unwrap_or_else(|| {
                    if path.is_dir() {
                        path.join("emit")
                    } else {
                        path.parent()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| PathBuf::from("."))
                            .join("emit")
                    }
                });
                write_emit_all(&dir, &stem, &artifacts).into_diagnostic()?;
                println!("Emitted all formats to {}", dir.display());
            } else {
                let out = output.unwrap_or_else(|| default_emit_output(&path, format));
                match format {
                    EmitFormat::Syxbc => {
                        std::fs::write(&out, artifacts.syxbc.as_deref().unwrap_or(""))
                            .into_diagnostic()?;
                    }
                    EmitFormat::Mir => {
                        std::fs::write(&out, artifacts.mir.as_deref().unwrap_or(""))
                            .into_diagnostic()?;
                    }
                    EmitFormat::Wasm => {
                        std::fs::write(&out, artifacts.wasm.as_deref().unwrap_or(&[]))
                            .into_diagnostic()?;
                    }
                    EmitFormat::Wat => {
                        std::fs::write(&out, artifacts.wat.as_deref().unwrap_or(""))
                            .into_diagnostic()?;
                    }
                    EmitFormat::Llvm => {
                        std::fs::write(&out, artifacts.llvm.as_deref().unwrap_or(""))
                            .into_diagnostic()?;
                    }
                    EmitFormat::Clif => {
                        std::fs::write(&out, artifacts.clif.as_deref().unwrap_or(""))
                            .into_diagnostic()?;
                    }
                    EmitFormat::All => unreachable!(),
                }
                println!("Emitted {} ({})", out.display(), format_name(format));
            }
        }
        #[cfg(unix)]
        Commands::Daemon { command } => {
            let sock = match &command {
                DaemonCommands::Start { sock }
                | DaemonCommands::Stop { sock }
                | DaemonCommands::Ping { sock } => {
                    sock.clone().unwrap_or_else(syx_driver::default_daemon_sock)
                }
            };
            match command {
                DaemonCommands::Start { .. } => {
                    syx_driver::run_daemon(&sock).into_diagnostic()?;
                }
                DaemonCommands::Stop { .. } => {
                    let resp =
                        syx_driver::daemon_request(&sock, &syx_driver::DaemonRequest::Shutdown)
                            .map_err(|e| miette::miette!("{e}"))?;
                    if !resp.ok {
                        return Err(miette::miette!("{}", resp.stderr));
                    }
                    println!("daemon stopped");
                }
                DaemonCommands::Ping { .. } => {
                    let resp = syx_driver::daemon_request(&sock, &syx_driver::DaemonRequest::Ping)
                        .map_err(|e| miette::miette!("{e}"))?;
                    if !resp.ok {
                        return Err(miette::miette!("{}", resp.stderr));
                    }
                    println!("{}", resp.stdout.trim());
                }
            }
        }
        Commands::Plugin { command } => match command {
            PluginCommands::Verify { path } => {
                use syx_host_plugin::{
                    verify_signature, verify_syxplugin_bundle, PluginManifest, SyxPluginBundle,
                };
                if path.extension().and_then(|e| e.to_str()) == Some("syxplugin") {
                    let bundle = SyxPluginBundle::from_path(&path)
                        .map_err(|e| miette::miette!("plugin verify failed: {e}"))?;
                    verify_syxplugin_bundle(&bundle).map_err(|e| miette::miette!("{e}"))?;
                } else {
                    let manifest = PluginManifest::from_path(&path)
                        .map_err(|e| miette::miette!("plugin verify failed: {e}"))?;
                    verify_signature(&manifest).map_err(|e| miette::miette!("{e}"))?;
                }
                println!("plugin verify ok: {}", path.display());
            }
            PluginCommands::Build { path, out } => {
                let manifest_path = if path.is_dir() {
                    path.join("plugin.json")
                } else {
                    path.clone()
                };
                let manifest = syx_host_plugin::PluginManifest::from_path(&manifest_path)
                    .map_err(|e| miette::miette!("plugin build failed: {e}"))?;
                let out_dir = if out.is_absolute() {
                    out
                } else {
                    manifest_path.parent().unwrap_or(&path).join(&out)
                };
                let written = syx_host_plugin::write_codegen_module(&manifest, &out_dir)
                    .map_err(|e| miette::miette!("plugin codegen failed: {e}"))?;
                println!("plugin build ok: {}", written.display());
            }
            PluginCommands::Install { path, project } => {
                let id = syx_host_plugin::install_plugin(&path, &project)
                    .map_err(|e| miette::miette!("plugin install failed: {e}"))?;
                println!(
                    "plugin install ok: {id} -> {}/.syx/plugins/{id}",
                    project.display()
                );
            }
        },
        Commands::Lsp { stdio: _ } => {
            syx_lsp::run_stdio().into_diagnostic()?;
        }
        Commands::Doctor {
            aot_matrix,
            capabilities,
            ir_capabilities,
            native_sdk,
            native_host_shake,
            native_profile_report,
        } => {
            if aot_matrix {
                let report = run_aot_matrix(true);
                print_doctor_summary(&report);
            } else if capabilities {
                let report = run_capabilities_report();
                print_capabilities_report(&report);
            } else if ir_capabilities {
                let report = run_ir_capabilities_report();
                print_ir_capabilities_report(&report);
            } else if native_sdk {
                let report = syx_driver::native_sdk_layout_report();
                println!("native-sdk triple={}", report.triple);
                match &report.rt_archive {
                    Some(p) => println!("native-sdk rt_archive={}", p.display()),
                    None => println!("native-sdk rt_archive=<missing>"),
                }
                match &report.sysroot {
                    Some(p) => println!(
                        "native-sdk sysroot={} ok={}",
                        p.display(),
                        report.sysroot_ok
                    ),
                    None => println!("native-sdk sysroot=<not shipped>"),
                }
                for note in &report.notes {
                    println!("native-sdk note: {note}");
                }
                if report.ok {
                    println!("native-sdk status=ok");
                } else {
                    println!("native-sdk status=fail");
                    process::exit(1);
                }
            } else if let Some(path) = native_host_shake {
                let report = syx_driver::host_shake_report_for_file(&path)
                    .map_err(|e| miette::miette!("{e}"))?;
                println!("{report}");
            } else if native_profile_report {
                println!("native-profile host-shake=on");
                println!("native-profile slim_rt=prebuilt only (never spawns cargo at link time)");
                println!(
                    "native-profile slim_rt_paths=SDK lib/libsyx_rt.a | target/native-host-shake/{{debug,release}}/libsyx_rt.a"
                );
                println!(
                    "native-profile domains=sql,http,tls under lib/hosts/ (linked only when CallHost references them)"
                );
                println!(
                    "native-profile prebuild=bash scripts/build_native_shake_libs.sh | powershell -File scripts/build_native_shake_libs.ps1"
                );
                println!("native-profile tip=syx doctor --native-host-shake examples/hello.sy");
            } else {
                println!(
                    "syx doctor: use --aot-matrix, --capabilities, --ir-capabilities, --native-sdk, --native-host-shake <file.sy>, or --native-profile-report"
                );
            }
        }
    }
    Ok(())
}

fn format_name(format: EmitFormat) -> &'static str {
    match format {
        EmitFormat::Syxbc => "syxbc",
        EmitFormat::Mir => "mir",
        EmitFormat::Wasm => "wasm",
        EmitFormat::Wat => "wat",
        EmitFormat::Llvm => "llvm",
        EmitFormat::Clif => "clif",
        EmitFormat::All => "all",
    }
}

fn repl_loop() -> miette::Result<()> {
    println!("SYX REPL (Ctrl-D to exit)");
    loop {
        print!("syx> ");
        io::stdout().flush().into_diagnostic()?;
        let mut line = String::new();
        let n = io::stdin().read_line(&mut line).into_diagnostic()?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Err(err) = repl_eval(trimmed) {
            eprintln!("{err:?}");
        }
    }
    Ok(())
}

fn resolve_path(path: Option<PathBuf>) -> PathBuf {
    let path = path.unwrap_or_else(|| PathBuf::from("."));
    // Canonicalize so stdlib discovery (walk-up to monorepo `packages/`) and
    // module graph keys stay consistent. Relative `.` cannot walk up, which
    // made `import Logging` resolve as Embedded during graph build but as an
    // on-disk `packages/log` path during semantic analysis → S002.
    path.canonicalize().unwrap_or(path)
}

/// Directory runs need a recognizable SYX project. Bare `syx run` in the
/// monorepo root used to walk the tree (including intentional syntax-error
/// fixtures) and surface a confusing P001 instead of usage guidance.
fn looks_like_syx_project(dir: &Path) -> bool {
    if dir.join("syx.toml").is_file() {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(|e| e.ok()).any(|e| {
        let p = e.path();
        p.is_file() && p.extension().and_then(|x| x.to_str()) == Some("sy")
    })
}

fn require_syx_target(path: &Path, cmd: &str) -> miette::Result<()> {
    if path.is_file() {
        return Ok(());
    }
    if path.is_dir() && looks_like_syx_project(path) {
        return Ok(());
    }
    let hint = match cmd {
        "run" => format!(
            "no SYX project in {} (need syx.toml or a .sy file in that directory).\n\
             \n\
             Usage: syx run [OPTIONS] <file.sy|project-dir> [-- <ARGS>…]\n\
             (toolchain flags go after `run`, before PATH; program args go after `--`)\n\
             \n\
             Examples:\n\
             - syx run examples/hello.sy\n\
             - syx run --wasm examples/hello.sy\n\
             - syx run --gui-visible examples/file_tool\n\
             - syx run --with-cache examples/hello.sy\n\
             - syx run --daemon examples/hello.sy   # Unix; start with: syx daemon start\n\
             - syx run app.sy -- alice --verbose    # Process.args() = [app.sy, alice, --verbose]\n\
             \n\
             Common options:\n\
             - --wasm                 Run via WASM backend\n\
             - --invoke <NAME>        Entry function (default: main)\n\
             - --gui-visible          Show real OS windows\n\
             - --with-cache           Incremental MIR/prelude disk cache\n\
             - --daemon               Forward to local syx daemon (Unix)\n\
             - --jit / --no-jit       JIT tier-2 (default on; --no-jit kill-switch)\n\
             - --llvm-aot             Opt-in LLVM AOT backend\n\
 - Permission sandbox is **default on**: ungranted File/Http/Env/… → S024\n\
             - --allow-net/--allow-fs/--allow-env/--allow-process/--allow-plugin\n\
             - --no-permission-sandbox   Opt out (or SYX_PERMISSION_SANDBOX=0)\n\
             \n\
             Program args: read with `import System` → `Process.args()`\n\
             See also: syx run --help",
            path.display()
        ),
        "check" => format!(
            "no SYX project in {} (need syx.toml or a .sy file in that directory).\n\
             \n\
             Usage: syx check <file.sy|project-dir>\n\
             \n\
             Examples:\n\
             - syx check examples/hello.sy\n\
             - syx check examples/file_tool\n\
             \n\
             See also: syx check --help",
            path.display()
        ),
        _ => format!(
            "no SYX project in {} (need syx.toml or a .sy file in that directory).\n\
             Usage: syx {cmd} <file.sy|project-dir>\n\
             See also: syx {cmd} --help",
            path.display()
        ),
    };
    Err(miette::miette!("{hint}"))
}

fn driver_options(
    module_dir: Option<&str>,
    enable_std: bool,
    native_backend: NativeBackend,
    build_profile: BuildProfile,
) -> DriverOptions {
    DriverOptions {
        module_dirs: module_dir.map(parse_module_dirs).unwrap_or_default(),
        enable_std,
        native_backend,
        build_profile,
        wasm_aot: (build_profile == BuildProfile::Release || syx_config::wasm_aot_enabled())
            && !syx_config::wasm_mir_exec_only(),
        ..DriverOptions::default()
    }
}
