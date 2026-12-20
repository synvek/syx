use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use ed25519_dalek::SigningKey;
use syx_pkg::{
    add_dependency, install_project, load_resolved_packages, publish_package_signed, save_lockfile,
    verifying_key_hex, DependencyAddSpec, SyxLockfile,
};

const TEST_SIGNING_SEED: [u8; 32] = [0x42; 32];

fn test_signing_key() -> SigningKey {
    SigningKey::from_bytes(&TEST_SIGNING_SEED)
}

fn pin_test_trust_root() {
    std::env::set_var(
        "SYX_REGISTRY_VERIFY_KEY",
        verifying_key_hex(&test_signing_key()),
    );
}

fn unpin_test_trust_root() {
    std::env::remove_var("SYX_REGISTRY_VERIFY_KEY");
}

fn ensure_publish_lock(root: &std::path::Path) {
    if !root.join("syx.lock").exists() {
        // Publish gate needs a loadable lock + enforce_lock_v16; empty packages OK.
        // Prefer Default over install_project so library pkgs with deps do not hit remote registries.
        save_lockfile(root, &SyxLockfile::default()).expect("seed syx.lock for publish (C-4c)");
    }
}

fn publish_signed(root: &std::path::Path, registry: &str) {
    ensure_publish_lock(root);
    publish_package_signed(root, registry, &test_signing_key()).unwrap();
}

#[test]
fn path_dependency_install_writes_lock() {
    let root = tempfile::tempdir().unwrap();
    let math_dir = root.path().join("math_pkg");
    std::fs::create_dir_all(&math_dir).unwrap();
    std::fs::write(
        math_dir.join("syx.toml"),
        "name = \"helper\"\nversion = \"1.0.0\"\nmain = \"helper.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        math_dir.join("helper.sy"),
        "public func add(a: Int, b: Int) -> Int { return a + b }",
    )
    .unwrap();

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.helper]
version = "1.0.0"
path = "../math_pkg"
"#,
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import helper\nfunc main() { print(helper.add(1, 2)) }",
    )
    .unwrap();

    let report = install_project(&app).unwrap();
    assert_eq!(report.package_count, 1);
    assert!(app.join("syx.lock").exists());

    let packages = load_resolved_packages(&app).unwrap();
    assert!(packages.contains_key("helper"));
}

#[test]
fn add_dependency_updates_manifest_and_lock() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("syx.toml"),
        "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n",
    )
    .unwrap();
    std::fs::write(root.path().join("main.sy"), "func main() {}").unwrap();

    let dep = root.path().join("dep");
    std::fs::create_dir_all(&dep).unwrap();
    std::fs::write(
        dep.join("syx.toml"),
        "name = \"dep\"\nversion = \"1.0.0\"\nmain = \"dep.sy\"\n",
    )
    .unwrap();
    std::fs::write(dep.join("dep.sy"), "public func ok() -> Int { return 1 }").unwrap();

    add_dependency(root.path(), "dep", DependencyAddSpec::path("dep")).unwrap();
    assert!(root.path().join("syx.lock").exists());
}

#[test]
fn http_publish_requires_registry_token() {
    let root = tempfile::tempdir().unwrap();
    let pkg = root.path().join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"tokentest\"\nversion = \"0.0.1\"\nmain = \"main.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("main.sy"), "func main() { return 0 }").unwrap();
    ensure_publish_lock(&pkg);
    // Satisfy signature policy so the token gate (P010) is reachable.
    let seed_hex: String = TEST_SIGNING_SEED
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    std::env::set_var("SYX_PUBLISHER_SIGNING_KEY", &seed_hex);
    std::env::remove_var("SYX_REGISTRY_TOKEN");
    let err =
        syx_pkg::publish_package_with_token(&pkg, "https://packages.sy.dev", None).unwrap_err();
    std::env::remove_var("SYX_PUBLISHER_SIGNING_KEY");
    let msg = format!("{err}");
    assert!(
        msg.contains("P010") || msg.contains("SYX_REGISTRY_TOKEN"),
        "got: {msg}"
    );
}

#[test]
fn registry_install_from_file_registry() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    assert!(registry_dir.is_dir());
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    let pkg = root.path().join("greet-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"greet\"\nversion = \"1.0.0\"\nmain = \"greet.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("greet.sy"),
        "public func hello() -> Int { return 99 }",
    )
    .unwrap();

    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[registry]
default = "{registry_url}"

[dependencies.greet]
version = "1.0.0"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import greet\nfunc main() {}").unwrap();

    install_project(&app).unwrap();
    let packages = load_resolved_packages(&app).unwrap();
    assert!(packages.contains_key("greet"));
    assert!(packages["greet"].root.join("greet.sy").exists());
    unpin_test_trust_root();
}

#[test]
fn git_dependency_install_from_in_tree_fixture() {
    if !syx_pkg::git_available() {
        eprintln!("git not available, skipping git fixture test");
        return;
    }
    use std::process::Command;

    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("demo-src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("syx.toml"),
        "name = \"demo\"\nversion = \"0.1.0\"\nmain = \"demo.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        src.join("demo.sy"),
        "public func greet() -> Int { return 7 }",
    )
    .unwrap();
    Command::new("git")
        .args(["init"])
        .current_dir(&src)
        .status()
        .expect("git init");
    Command::new("git")
        .args(["add", "."])
        .current_dir(&src)
        .status()
        .expect("git add");
    Command::new("git")
        .args([
            "-c",
            "user.email=syx@test",
            "-c",
            "user.name=syx",
            "commit",
            "-m",
            "init",
        ])
        .current_dir(&src)
        .status()
        .expect("git commit");
    let bare = root.path().join("demo.git");
    Command::new("git")
        .args([
            "clone",
            "--bare",
            src.to_str().unwrap(),
            bare.to_str().unwrap(),
        ])
        .status()
        .expect("git clone --bare");
    let git_url = format!("file://{}", bare.canonicalize().unwrap().to_string_lossy());

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.demo]
version = "0.1.0"
git = "{git_url}"
rev = "HEAD"
"#
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import demo\nfunc main() { print(demo.greet()) }",
    )
    .unwrap();
    install_project(&app).expect("git dependency install");
    assert!(app.join("syx.lock").exists());
    let packages = load_resolved_packages(&app).unwrap();
    assert!(packages.contains_key("demo"));
}

fn start_mock_registry_http(registry_dir: &std::path::Path) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let root = registry_dir.to_path_buf();
    thread::spawn(move || {
        // Enough accepts for multi-package diamond installs (index + download × N).
        for _ in 0..64 {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first = req.lines().next().unwrap_or("");
                let body = if first.contains("/download") {
                    let parts: Vec<_> = first
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("")
                        .split('/')
                        .collect();
                    let name = parts.get(3).copied().unwrap_or("");
                    let version = parts.get(4).copied().unwrap_or("");
                    std::fs::read(
                        root.join("v1/packages")
                            .join(name)
                            .join(version)
                            .join("download"),
                    )
                    .unwrap_or_default()
                } else if first.contains("/v1/packages/") {
                    let parts: Vec<_> = first
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("")
                        .split('/')
                        .collect();
                    let name = parts.last().copied().unwrap_or("");
                    std::fs::read_to_string(root.join("v1/packages").join(name).join("index.json"))
                        .unwrap_or_else(|_| "{}".into())
                        .into_bytes()
                } else {
                    b"ok".to_vec()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.write_all(&body);
            }
        }
    });
    thread::sleep(Duration::from_millis(50));
    format!("http://{addr}")
}

#[test]
fn remote_registry_install_from_mock_http() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let file_registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    let pkg = root.path().join("remote-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"remote\"\nversion = \"1.0.0\"\nmain = \"remote.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("remote.sy"),
        "public func ping() -> Int { return 55 }",
    )
    .unwrap();
    publish_signed(&pkg, &file_registry_url);

    let http_url = start_mock_registry_http(&registry_dir);
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[registry]
default = "{http_url}"

[dependencies.remote]
version = "1.0.0"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import remote\nfunc main() {}").unwrap();
    install_project(&app).expect("remote HTTP registry install");
    let packages = load_resolved_packages(&app).unwrap();
    assert!(packages.contains_key("remote"));
    unpin_test_trust_root();
}

#[test]
fn staging_registry_env_publish_install_cycle() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("staging-registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let staging_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    std::env::set_var("SYX_REGISTRY_STAGING", &staging_url);

    let pkg = root.path().join("staging-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"stagingdemo\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 7 }").unwrap();
    publish_signed(&pkg, &staging_url);

    let app = root.path().join("consumer");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        "name = \"consumer\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.stagingdemo]\nversion = \"1.0.0\"\n",
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import stagingdemo\nfunc main() { print(stagingdemo.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("staging install via SYX_REGISTRY_STAGING default");
    std::env::remove_var("SYX_REGISTRY_STAGING");
    unpin_test_trust_root();
}

#[test]
fn r001_semver_conflict_rejects_incompatible_path_version() {
    let root = tempfile::tempdir().unwrap();
    let lib = root.path().join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(
        lib.join("syx.toml"),
        "name = \"lib\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(lib.join("lib.sy"), "public func ok() -> Int { return 1 }").unwrap();

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.lib]
version = "^2.0.0"
path = "../lib"
"#,
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import lib\nfunc main() { print(lib.ok()) }",
    )
    .unwrap();

    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("R001"),
        "expected R001 semver conflict, got: {msg}"
    );
}

/// Wave C W676 /: diamond path deps must re-check VersionReq on already-resolved packages.
#[test]
fn r001_diamond_semver_conflict_rejects_incompatible_transitive() {
    let root = tempfile::tempdir().unwrap();

    let shared = root.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    std::fs::write(
        shared.join("syx.toml"),
        "name = \"shared\"\nversion = \"1.0.0\"\nmain = \"shared.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        shared.join("shared.sy"),
        "public func ok() -> Int { return 1 }",
    )
    .unwrap();

    let pkg_a = root.path().join("pkg_a");
    std::fs::create_dir_all(&pkg_a).unwrap();
    std::fs::write(
        pkg_a.join("syx.toml"),
        r#"name = "pkg_a"
version = "1.0.0"
main = "a.sy"

[dependencies.shared]
version = "^1.0.0"
path = "../shared"
"#,
    )
    .unwrap();
    std::fs::write(pkg_a.join("a.sy"), "public func a() -> Int { return 1 }").unwrap();

    let pkg_b = root.path().join("pkg_b");
    std::fs::create_dir_all(&pkg_b).unwrap();
    std::fs::write(
        pkg_b.join("syx.toml"),
        r#"name = "pkg_b"
version = "1.0.0"
main = "b.sy"

[dependencies.shared]
version = "^2.0.0"
path = "../shared"
"#,
    )
    .unwrap();
    std::fs::write(pkg_b.join("b.sy"), "public func b() -> Int { return 2 }").unwrap();

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.pkg_a]
version = "^1.0.0"
path = "../pkg_a"

[dependencies.pkg_b]
version = "^1.0.0"
path = "../pkg_b"
"#,
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() { return 0 }").unwrap();

    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("R001"),
        "expected R001 diamond transitive conflict, got: {msg}"
    );
}

/// Compatible second requirement on an already-resolved path dep still succeeds.
#[test]
fn r001_diamond_compatible_transitive_still_ok() {
    let root = tempfile::tempdir().unwrap();

    let shared = root.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    std::fs::write(
        shared.join("syx.toml"),
        "name = \"shared\"\nversion = \"1.5.0\"\nmain = \"shared.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        shared.join("shared.sy"),
        "public func ok() -> Int { return 1 }",
    )
    .unwrap();

    let pkg_a = root.path().join("pkg_a");
    std::fs::create_dir_all(&pkg_a).unwrap();
    std::fs::write(
        pkg_a.join("syx.toml"),
        r#"name = "pkg_a"
version = "1.0.0"
main = "a.sy"

[dependencies.shared]
version = "^1.0.0"
path = "../shared"
"#,
    )
    .unwrap();
    std::fs::write(pkg_a.join("a.sy"), "public func a() -> Int { return 1 }").unwrap();

    let pkg_b = root.path().join("pkg_b");
    std::fs::create_dir_all(&pkg_b).unwrap();
    std::fs::write(
        pkg_b.join("syx.toml"),
        r#"name = "pkg_b"
version = "1.0.0"
main = "b.sy"

[dependencies.shared]
version = ">=1.5.0, <2.0.0"
path = "../shared"
"#,
    )
    .unwrap();
    std::fs::write(pkg_b.join("b.sy"), "public func b() -> Int { return 2 }").unwrap();

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.pkg_a]
version = "^1.0.0"
path = "../pkg_a"

[dependencies.pkg_b]
version = "^1.0.0"
path = "../pkg_b"
"#,
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() { return 0 }").unwrap();

    install_project(&app).expect("compatible diamond transitive must install");
}

/// Wave C W677 /: registry diamond must re-check VersionReq (same resolver path as path deps).
#[test]
fn r001_diamond_registry_semver_conflict_rejects_incompatible_transitive() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let file_registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let shared = root.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    std::fs::write(
        shared.join("syx.toml"),
        "name = \"shared\"\nversion = \"1.0.0\"\nmain = \"shared.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        shared.join("shared.sy"),
        "public func ok() -> Int { return 1 }",
    )
    .unwrap();
    publish_signed(&shared, &file_registry_url);

    let pkg_a = root.path().join("pkg_a");
    std::fs::create_dir_all(&pkg_a).unwrap();
    std::fs::write(
        pkg_a.join("syx.toml"),
        r#"name = "pkg_a"
version = "1.0.0"
main = "a.sy"

[dependencies.shared]
version = "^1.0.0"
"#,
    )
    .unwrap();
    std::fs::write(pkg_a.join("a.sy"), "public func a() -> Int { return 1 }").unwrap();
    publish_signed(&pkg_a, &file_registry_url);

    let pkg_b = root.path().join("pkg_b");
    std::fs::create_dir_all(&pkg_b).unwrap();
    std::fs::write(
        pkg_b.join("syx.toml"),
        r#"name = "pkg_b"
version = "1.0.0"
main = "b.sy"

[dependencies.shared]
version = "^2.0.0"
"#,
    )
    .unwrap();
    std::fs::write(pkg_b.join("b.sy"), "public func b() -> Int { return 2 }").unwrap();
    publish_signed(&pkg_b, &file_registry_url);

    let http_url = start_mock_registry_http(&registry_dir);
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[registry]
default = "{http_url}"

[dependencies.pkg_a]
version = "1.0.0"

[dependencies.pkg_b]
version = "1.0.0"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() { return 0 }").unwrap();

    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("R001"),
        "expected R001 registry diamond conflict, got: {msg}"
    );
    unpin_test_trust_root();
}

#[test]
fn r001_diamond_registry_compatible_transitive_still_ok() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let file_registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let shared = root.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    std::fs::write(
        shared.join("syx.toml"),
        "name = \"shared\"\nversion = \"1.5.0\"\nmain = \"shared.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        shared.join("shared.sy"),
        "public func ok() -> Int { return 1 }",
    )
    .unwrap();
    publish_signed(&shared, &file_registry_url);

    let pkg_a = root.path().join("pkg_a");
    std::fs::create_dir_all(&pkg_a).unwrap();
    std::fs::write(
        pkg_a.join("syx.toml"),
        r#"name = "pkg_a"
version = "1.0.0"
main = "a.sy"

[dependencies.shared]
version = "^1.0.0"
"#,
    )
    .unwrap();
    std::fs::write(pkg_a.join("a.sy"), "public func a() -> Int { return 1 }").unwrap();
    publish_signed(&pkg_a, &file_registry_url);

    let pkg_b = root.path().join("pkg_b");
    std::fs::create_dir_all(&pkg_b).unwrap();
    std::fs::write(
        pkg_b.join("syx.toml"),
        r#"name = "pkg_b"
version = "1.0.0"
main = "b.sy"

[dependencies.shared]
version = ">=1.5.0, <2.0.0"
"#,
    )
    .unwrap();
    std::fs::write(pkg_b.join("b.sy"), "public func b() -> Int { return 2 }").unwrap();
    publish_signed(&pkg_b, &file_registry_url);

    let http_url = start_mock_registry_http(&registry_dir);
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[registry]
default = "{http_url}"

[dependencies.pkg_a]
version = "1.0.0"

[dependencies.pkg_b]
version = "1.0.0"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() { return 0 }").unwrap();

    install_project(&app).expect("compatible registry diamond must install");
    unpin_test_trust_root();
}

#[test]
fn syx_registry_prod_url_documented_default() {
    use syx_pkg::{default_registry_url, SyxManifest};
    let manifest = SyxManifest::default();
    let url = default_registry_url(&manifest);
    assert_eq!(url, "https://packages.sy.dev");
    std::env::set_var("SYX_REGISTRY", "https://registry.example.com");
    let url2 = default_registry_url(&manifest);
    assert_eq!(url2, "https://registry.example.com");
    std::env::remove_var("SYX_REGISTRY");
}

#[test]
fn registry_prod_url_smoke() {
    use syx_pkg::{default_registry_url, SyxManifest};
    let manifest = SyxManifest::default();
    let url = default_registry_url(&manifest);
    assert!(url.starts_with("https://"));
    std::env::set_var("SYX_REGISTRY", "https://packages.sy.dev");
    assert_eq!(default_registry_url(&manifest), "https://packages.sy.dev");
    std::env::remove_var("SYX_REGISTRY");
}

#[test]
fn registry_mirror_env_used_when_no_manifest_default() {
    use syx_pkg::{default_registry_url, SyxManifest};
    let manifest = SyxManifest::default();
    std::env::remove_var("SYX_REGISTRY");
    std::env::set_var("SYX_REGISTRY_MIRROR", "https://mirror.example.com");
    let url = default_registry_url(&manifest);
    assert_eq!(url, "https://mirror.example.com");
    std::env::remove_var("SYX_REGISTRY_MIRROR");
}

#[test]
fn registry_cdn_failover_smoke() {
    use syx_pkg::{registry_url_chain, SyxManifest};
    let mut manifest = SyxManifest::default();
    manifest.registry.default = Some("https://primary.invalid".into());
    std::env::set_var("SYX_REGISTRY_STAGING", "https://staging.invalid");
    std::env::set_var("SYX_REGISTRY_CDN", "https://cdn.invalid");
    std::env::set_var("SYX_REGISTRY_MIRROR", "https://mirror.invalid");
    let chain = registry_url_chain(&manifest);
    assert!(chain.first().map(String::as_str) == Some("https://primary.invalid"));
    assert!(chain.iter().any(|u| u.contains("staging")));
    assert!(chain.iter().any(|u| u.contains("cdn")));
    assert!(chain.iter().any(|u| u.contains("mirror")));
    std::env::remove_var("SYX_REGISTRY_STAGING");
    std::env::remove_var("SYX_REGISTRY_CDN");
    std::env::remove_var("SYX_REGISTRY_MIRROR");
}

#[test]
fn registry_promote_staging_smoke() {
    use syx_pkg::{registry_url_chain, SyxManifest};
    let manifest = SyxManifest::default();
    std::env::set_var("SYX_REGISTRY_STAGING", "https://staging.example");
    std::env::set_var("SYX_REGISTRY_PROMOTE_STAGING", "1");
    let chain = registry_url_chain(&manifest);
    assert_eq!(
        chain.first().map(String::as_str),
        Some("https://staging.example")
    );
    std::env::remove_var("SYX_REGISTRY_STAGING");
    std::env::remove_var("SYX_REGISTRY_PROMOTE_STAGING");
}

#[test]
fn registry_cdn_publish_install_chain_e2e() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let staging_dir = root.path().join("staging-registry");
    let cdn_dir = root.path().join("cdn-registry");
    std::fs::create_dir_all(&staging_dir).unwrap();
    std::fs::create_dir_all(&cdn_dir).unwrap();
    let staging_url = format!(
        "file://{}",
        staging_dir.canonicalize().unwrap().to_string_lossy()
    );
    let cdn_url = format!(
        "file://{}",
        cdn_dir.canonicalize().unwrap().to_string_lossy()
    );
    std::env::set_var("SYX_REGISTRY_STAGING", &staging_url);
    std::env::set_var("SYX_REGISTRY_CDN", &cdn_url);

    let pkg = root.path().join("chain-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"chaindemo\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("lib.sy"),
        "public func ping() -> Int { return 15 }",
    )
    .unwrap();
    publish_signed(&pkg, &staging_url);

    let app = root.path().join("consumer");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        "name = \"consumer\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.chaindemo]\nversion = \"1.0.0\"\n",
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import chaindemo\nfunc main() { print(chaindemo.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("three-hop registry chain install");
    std::env::remove_var("SYX_REGISTRY_STAGING");
    std::env::remove_var("SYX_REGISTRY_CDN");
    unpin_test_trust_root();
}

#[test]
fn registry_signed_publish_smoke() {
    pin_test_trust_root();
    use syx_pkg::verify_package_signature;

    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("signed-registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("signed-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"signedemo\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("lib.sy"),
        "public func ping() -> Int { return 42 }",
    )
    .unwrap();
    publish_signed(&pkg, &registry_url);

    let checksum = "deadbeefcafebabe";
    std::env::set_var("SYX_REGISTRY_ALLOW_UNSIGNED", "1");
    assert!(verify_package_signature(checksum, Some("syx1:stub")));
    assert!(verify_package_signature(checksum, None));
    std::env::remove_var("SYX_REGISTRY_ALLOW_UNSIGNED");

    let app = root.path().join("consumer");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"signed-consumer\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies]\nsignedemo = {{ version = \"1.0.0\", registry = \"{registry_url}\" }}\n"
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import signedemo\nfunc main() { print(signedemo.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("signed registry install");
    unpin_test_trust_root();
}

#[test]
fn p20_registry_ed25519_staging_prod_dual_url() {
    pin_test_trust_root();
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    let root = tempfile::tempdir().unwrap();
    let staging_dir = root.path().join("staging-registry");
    let prod_dir = root.path().join("prod-registry");
    std::fs::create_dir_all(&staging_dir).unwrap();
    std::fs::create_dir_all(&prod_dir).unwrap();
    let staging_url = format!(
        "file://{}",
        staging_dir.canonicalize().unwrap().to_string_lossy()
    );
    let prod_url = format!(
        "file://{}",
        prod_dir.canonicalize().unwrap().to_string_lossy()
    );
    std::env::set_var("SYX_REGISTRY_STAGING", &staging_url);
    std::env::set_var("SYX_REGISTRY", &prod_url);
    std::env::set_var("SYX_REGISTRY_PROMOTE_STAGING", "1");

    let checksum = "cafebabedeadbeef0123456789abcdef";

    let pkg = root.path().join("ed-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"eddemo\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("lib.sy"),
        "public func ping() -> Int { return 21 }",
    )
    .unwrap();
    publish_signed(&pkg, &staging_url);

    let sig = sign_package_checksum(checksum, &test_signing_key());
    assert!(verify_package_signature(checksum, Some(&sig)));
    assert!(!verify_package_signature("wrongchecksum000", Some(&sig)));

    let app = root.path().join("consumer");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"ed-consumer\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies]\neddemo = {{ version = \"1.0.0\", registry = \"{staging_url}\" }}\n"
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import eddemo\nfunc main() { print(eddemo.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("staging→prod dual URL install");
    std::env::remove_var("SYX_REGISTRY_STAGING");
    std::env::remove_var("SYX_REGISTRY");
    std::env::remove_var("SYX_REGISTRY_PROMOTE_STAGING");
    unpin_test_trust_root();
}

#[test]
fn c02_trust_root_rejects_embedded_key_without_pin() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    unpin_test_trust_root();
    let checksum = "deadbeefcafebabe0123456789abcdef";
    let sig = sign_package_checksum(checksum, &test_signing_key());
    assert!(
        !verify_package_signature(checksum, Some(&sig)),
        "embedded self-sign must fail without VERIFY_KEY pin"
    );

    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    let pkg = root.path().join("nopin-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"nopin\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 1 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.nopin]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import nopin\nfunc main() {}").unwrap();
    unpin_test_trust_root();
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P011"), "got: {msg}");
}

#[test]
fn c02_trust_root_rejects_mismatched_pin() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    let checksum = "deadbeefcafebabe0123456789abcdef";
    let sig = sign_package_checksum(checksum, &test_signing_key());
    let other = SigningKey::from_bytes(&[0x99u8; 32]);
    std::env::set_var("SYX_REGISTRY_VERIFY_KEY", verifying_key_hex(&other));
    assert!(
        !verify_package_signature(checksum, Some(&sig)),
        "mismatched pin must reject embedded key"
    );

    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    let pkg = root.path().join("badpin-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"badpin\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 2 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.badpin]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import badpin\nfunc main() {}").unwrap();
    std::env::set_var("SYX_REGISTRY_VERIFY_KEY", verifying_key_hex(&other));
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P011"), "got: {msg}");
    unpin_test_trust_root();
}

#[test]
fn c02_trust_root_accepts_matching_pin() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    pin_test_trust_root();
    let checksum = "deadbeefcafebabe0123456789abcdef";
    let sig = sign_package_checksum(checksum, &test_signing_key());
    assert!(verify_package_signature(checksum, Some(&sig)));
    assert!(!verify_package_signature("wrongchecksum000", Some(&sig)));

    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );
    let pkg = root.path().join("okpin-pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"okpin\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 3 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.okpin]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import okpin\nfunc main() { print(okpin.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("matching trust-root pin must install");
    unpin_test_trust_root();
}

fn sig_only_from_embedded(embedded: &str) -> String {
    let rest = embedded
        .strip_prefix("syx1:ed25519:")
        .expect("ed25519 prefix");
    let (_pk, sig) = rest.split_once(':').expect("pk:sig");
    format!("syx1:ed25519:{sig}")
}

#[test]
fn c02_trust_root_sig_only_requires_pin() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    let checksum = "deadbeefcafebabe0123456789abcdef";
    let embedded = sign_package_checksum(checksum, &test_signing_key());
    let sig_only = sig_only_from_embedded(&embedded);

    unpin_test_trust_root();
    assert!(
        !verify_package_signature(checksum, Some(&sig_only)),
        "sig-only must fail without VERIFY_KEY pin"
    );

    let other = SigningKey::from_bytes(&[0x99u8; 32]);
    std::env::set_var("SYX_REGISTRY_VERIFY_KEY", verifying_key_hex(&other));
    assert!(
        !verify_package_signature(checksum, Some(&sig_only)),
        "sig-only must fail with mismatched pin"
    );
    unpin_test_trust_root();
}

#[test]
fn c02_trust_root_sig_only_accepts_matching_pin() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    pin_test_trust_root();
    let checksum = "deadbeefcafebabe0123456789abcdef";
    let embedded = sign_package_checksum(checksum, &test_signing_key());
    let sig_only = sig_only_from_embedded(&embedded);
    assert!(verify_package_signature(checksum, Some(&sig_only)));
    assert!(!verify_package_signature(
        "wrongchecksum000",
        Some(&sig_only)
    ));
    unpin_test_trust_root();
}

#[test]
fn c02_trust_root_pin_hex_case_insensitive() {
    use syx_pkg::{sign_package_checksum, verify_package_signature};

    let checksum = "deadbeefcafebabe0123456789abcdef";
    let sig = sign_package_checksum(checksum, &test_signing_key());
    let upper = verifying_key_hex(&test_signing_key()).to_ascii_uppercase();
    std::env::set_var("SYX_REGISTRY_VERIFY_KEY", &upper);
    assert!(
        verify_package_signature(checksum, Some(&sig)),
        "uppercase pin must accept lowercase embedded pk"
    );
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_rejects_missing_lock() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.lockdemo]
version = "1.0.0"
registry = "file:///tmp/syx-missing-registry-unused"
"#,
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() {}").unwrap();
    assert!(!app.join("syx.lock").exists());
    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    std::env::remove_var("SYX_INSTALL_LOCKED");
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_rejects_checksum_mismatch() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("lockpkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"lockpkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 4 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.lockpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import lockpkg\nfunc main() {}").unwrap();
    install_project(&app).expect("seed install");

    let lock_path = app.join("syx.lock");
    let lock_text = std::fs::read_to_string(&lock_path).unwrap();
    let old_checksum = lock_text
        .lines()
        .find_map(|l| {
            let t = l.trim();
            if t.starts_with("checksum") {
                t.split('=')
                    .nth(1)
                    .map(|v| v.trim().trim_matches('"').to_string())
            } else {
                None
            }
        })
        .expect("checksum field in syx.lock");
    let mutated = lock_text.replace(
        &old_checksum,
        "sha256:0000000000000000000000000000000000000000000000000000000000000000",
    );
    std::fs::write(&lock_path, &mutated).unwrap();

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P003"), "got: {msg}");
    std::env::remove_var("SYX_INSTALL_LOCKED");
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_reuses_pin() {
    use syx_pkg::{load_lockfile, PackageSource};

    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("reusepkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"reusepkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 5 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.reusepkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import reusepkg\nfunc main() { print(reusepkg.ping()) }",
    )
    .unwrap();
    install_project(&app).expect("seed install");
    let before = load_lockfile(&app).unwrap();
    let (ver_before, sum_before) = match &before.packages["reusepkg"].source {
        PackageSource::Registry {
            version, checksum, ..
        } => (version.clone(), checksum.clone()),
        other => panic!("expected registry pin, got {other:?}"),
    };

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    install_project(&app).expect("locked reinstall");
    std::env::remove_var("SYX_INSTALL_LOCKED");

    let after = load_lockfile(&app).unwrap();
    match &after.packages["reusepkg"].source {
        PackageSource::Registry {
            version, checksum, ..
        } => {
            assert_eq!(version, &ver_before);
            assert_eq!(checksum, &sum_before);
        }
        other => panic!("expected registry pin, got {other:?}"),
    }
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_does_not_rewrite_lock() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("stablepkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"stablepkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 6 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.stablepkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import stablepkg\nfunc main() {}").unwrap();
    install_project(&app).expect("seed install");

    let lock_path = app.join("syx.lock");
    let before_bytes = std::fs::read(&lock_path).unwrap();

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    install_project(&app).expect("locked reinstall must keep lock bytes");
    std::env::remove_var("SYX_INSTALL_LOCKED");

    let after_bytes = std::fs::read(&lock_path).unwrap();
    assert_eq!(
        before_bytes, after_bytes,
        "SYX_INSTALL_LOCKED must not rewrite syx.lock"
    );
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_rejects_missing_package() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("onlypkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"onlypkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 7 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.onlypkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import onlypkg\nfunc main() {}").unwrap();
    install_project(&app).expect("seed install");

    // Manifest now asks for a registry dep that is absent from syx.lock.
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.missingpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() {}").unwrap();

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    std::env::remove_var("SYX_INSTALL_LOCKED");
    unpin_test_trust_root();
}

#[test]
fn c04_locked_install_rejects_non_registry_pin() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("mixpkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"mixpkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 8 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.mixpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import mixpkg\nfunc main() {}").unwrap();
    install_project(&app).expect("seed install");

    // Corrupt the lock pin into a path source for the same package name.
    let lock_path = app.join("syx.lock");
    let lock_text = std::fs::read_to_string(&lock_path).unwrap();
    let path_pin = r#"source = "path"
version = "1.0.0"
path = "../mixpkg"
"#;
    // Replace the registry source block under [packages.mixpkg] with a path pin.
    let mutated = {
        let marker = "[packages.mixpkg]";
        let Some(start) = lock_text.find(marker) else {
            panic!("packages.mixpkg missing");
        };
        let after = &lock_text[start + marker.len()..];
        let next = after.find("\n[").map(|i| start + marker.len() + i);
        let end = next.unwrap_or(lock_text.len());
        format!(
            "{}{}\n{}{}",
            &lock_text[..start + marker.len()],
            "\n",
            path_pin,
            &lock_text[end..]
        )
    };
    std::fs::write(&lock_path, &mutated).unwrap();

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    std::env::remove_var("SYX_INSTALL_LOCKED");
    unpin_test_trust_root();
}

/// Build an in-tree bare git repo fixture; returns (temp root, file:// bare URL, tip OID).
fn c4a_make_git_fixture() -> (tempfile::TempDir, String, String) {
    use std::process::{Command, Stdio};

    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("demo-src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("syx.toml"),
        "name = \"demo\"\nversion = \"0.1.0\"\nmain = \"demo.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        src.join("demo.sy"),
        "public func greet() -> Int { return 7 }",
    )
    .unwrap();
    let quiet_git = |args: &[&str]| {
        let status = Command::new("git")
            .args(args)
            .current_dir(&src)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("git");
        assert!(status.success(), "git {:?} failed", args);
    };
    quiet_git(&["init", "-q"]);
    quiet_git(&["add", "."]);
    quiet_git(&[
        "-c",
        "user.email=syx@test",
        "-c",
        "user.name=syx",
        "commit",
        "-q",
        "-m",
        "init",
    ]);
    let tip = String::from_utf8(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&src)
            .output()
            .expect("rev-parse")
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();
    let bare = root.path().join("demo.git");
    let bare_status = Command::new("git")
        .args([
            "clone",
            "-q",
            "--bare",
            src.to_str().unwrap(),
            bare.to_str().unwrap(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("git clone --bare");
    assert!(bare_status.success(), "git clone --bare failed");
    let git_url = format!("file://{}", bare.canonicalize().unwrap().to_string_lossy());
    (root, git_url, tip)
}

#[test]
fn c4a_git_manifest_missing_rev_rejected() {
    if !syx_pkg::git_available() {
        eprintln!("git not available, skipping");
        return;
    }
    let (root, git_url, _tip) = c4a_make_git_fixture();
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.demo]
version = "0.1.0"
git = "{git_url}"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import demo\nfunc main() {}").unwrap();
    let err = install_project(&app).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P043"), "got: {msg}");
    assert!(msg.contains("git rev required"), "got: {msg}");
    assert!(msg.contains("C-4a"), "got: {msg}");
}

#[test]
fn c4a_locked_git_reuses_pin() {
    if !syx_pkg::git_available() {
        eprintln!("git not available, skipping");
        return;
    }
    use std::process::Command;
    use syx_pkg::{load_lockfile, PackageSource};

    let (root, git_url, tip) = c4a_make_git_fixture();
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.demo]
version = "0.1.0"
git = "{git_url}"
rev = "{tip}"
"#
        ),
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import demo\nfunc main() { print(demo.greet()) }",
    )
    .unwrap();
    install_project(&app).expect("seed git install");

    let lock_path = app.join("syx.lock");
    let before_bytes = std::fs::read(&lock_path).unwrap();
    let before = load_lockfile(&app).unwrap();
    let lock_rev = match &before.packages["demo"].source {
        PackageSource::Git { rev, .. } => rev.clone(),
        other => panic!("expected git pin, got {other:?}"),
    };

    std::env::set_var("SYX_INSTALL_LOCKED", "1");
    install_project(&app).expect("locked git reinstall");
    std::env::remove_var("SYX_INSTALL_LOCKED");

    let after_bytes = std::fs::read(&lock_path).unwrap();
    assert_eq!(
        before_bytes, after_bytes,
        "SYX_INSTALL_LOCKED must not rewrite syx.lock"
    );

    let after = load_lockfile(&app).unwrap();
    let vendor_rel = match &after.packages["demo"].source {
        PackageSource::Git { dir, .. } => dir.clone(),
        other => panic!("expected git pin, got {other:?}"),
    };
    let vendor_path = app.join(&vendor_rel);
    let vendor_out = Command::new("git")
        .args(["-C", vendor_path.to_str().unwrap(), "rev-parse", "HEAD"])
        .output()
        .expect("vendor rev-parse");
    assert!(
        vendor_out.status.success(),
        "rev-parse failed in {}: {}",
        vendor_path.display(),
        String::from_utf8_lossy(&vendor_out.stderr)
    );
    let vendor_head = String::from_utf8(vendor_out.stdout)
        .unwrap()
        .trim()
        .to_string();
    assert_eq!(
        vendor_head, lock_rev,
        "vendor HEAD must equal lock rev under locked install"
    );
}

#[test]
fn c4a_locked_git_rejects_missing_or_wrong_pin() {
    if !syx_pkg::git_available() {
        eprintln!("git not available, skipping");
        return;
    }
    use syx_pkg::PackageSource;

    let (root, git_url, tip) = c4a_make_git_fixture();
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.demo]
version = "0.1.0"
git = "{git_url}"
rev = "{tip}"
"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import demo\nfunc main() {}").unwrap();
    install_project(&app).expect("seed git install");

    // Case 1: missing package in lock → P014
    {
        let lock_path = app.join("syx.lock");
        let lock_text = std::fs::read_to_string(&lock_path).unwrap();
        let marker = "[packages.demo]";
        let Some(start) = lock_text.find(marker) else {
            panic!("packages.demo missing");
        };
        let after = &lock_text[start..];
        let next = after[marker.len()..]
            .find("\n[")
            .map(|i| start + marker.len() + i);
        let end = next.unwrap_or(lock_text.len());
        let mutated = format!("{}{}", &lock_text[..start], &lock_text[end..]);
        std::fs::write(&lock_path, mutated).unwrap();

        std::env::set_var("SYX_INSTALL_LOCKED", "1");
        let err = install_project(&app).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("P014"), "missing pin got: {msg}");
        std::env::remove_var("SYX_INSTALL_LOCKED");
    }

    // Restore via unlocked reinstall (: Auto would stay locked while lock exists).
    syx_pkg::update_dependencies(&app).expect("restore lock");

    // Case 2: wrong OID in lock → P014 (checkout fail or HEAD mismatch)
    {
        let lock = syx_pkg::load_lockfile(&app).unwrap();
        let (git, dir) = match &lock.packages["demo"].source {
            PackageSource::Git { git, dir, .. } => (git.clone(), dir.clone()),
            other => panic!("expected git pin, got {other:?}"),
        };
        let lock_path = app.join("syx.lock");
        let lock_text = std::fs::read_to_string(&lock_path).unwrap();
        let bad_rev = "0000000000000000000000000000000000000000";
        let mutated = lock_text
            .lines()
            .map(|l| {
                let t = l.trim();
                if t.starts_with("rev") && t.contains('=') {
                    format!("rev = \"{bad_rev}\"")
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            mutated.contains(&git) && mutated.contains(&dir),
            "mutated lock must retain git url/dir"
        );
        std::fs::write(&lock_path, mutated).unwrap();

        std::env::set_var("SYX_INSTALL_LOCKED", "1");
        let err = install_project(&app).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("P014"), "wrong pin got: {msg}");
        std::env::remove_var("SYX_INSTALL_LOCKED");
    }
}

#[test]
fn c4b_install_defaults_locked_when_lock_exists() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("defpkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"defpkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 9 }").unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.defpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import defpkg\nfunc main() {}").unwrap();
    // Ensure env cannot force unlock/lock for this default-path pin.
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    install_project(&app).expect("seed install writes lock");
    let lock_path = app.join("syx.lock");
    let before = std::fs::read(&lock_path).unwrap();

    install_project(&app).expect("second install Auto must lock when syx.lock exists");
    let after = std::fs::read(&lock_path).unwrap();
    assert_eq!(
        before, after,
        "C-4b: Auto install with existing lock must not rewrite syx.lock"
    );
    unpin_test_trust_root();
}

#[test]
fn c4b_first_install_without_lock_writes_lock() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("newpkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"newpkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("lib.sy"),
        "public func ping() -> Int { return 10 }",
    )
    .unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.newpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import newpkg\nfunc main() {}").unwrap();
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");
    assert!(!app.join("syx.lock").exists());

    install_project(&app).expect("first install");
    assert!(
        app.join("syx.lock").exists(),
        "first Auto install must write syx.lock"
    );
    unpin_test_trust_root();
}

#[test]
fn c4b_update_rewrites_lock() {
    use syx_pkg::update_dependencies;

    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("updpkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"updpkg\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("lib.sy"),
        "public func ping() -> Int { return 11 }",
    )
    .unwrap();
    publish_signed(&pkg, &registry_url);

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        format!(
            "name = \"app\"\nversion = \"0.1.0\"\nmain = \"main.sy\"\n\n[dependencies.updpkg]\nversion = \"1.0.0\"\nregistry = \"{registry_url}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "import updpkg\nfunc main() {}").unwrap();
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    install_project(&app).expect("seed");
    let lock_path = app.join("syx.lock");
    let before = std::fs::read(&lock_path).unwrap();

    // resolved_at changes on Unlocked rewrite even with same pins.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    update_dependencies(&app).expect("update must unlock and rewrite");
    let after = std::fs::read(&lock_path).unwrap();
    assert_ne!(
        before, after,
        "C-4b: update_dependencies must rewrite syx.lock"
    );
    unpin_test_trust_root();
}

#[test]
fn c4b_locked_mode_requires_lock() {
    use syx_pkg::{install_project_with_mode, InstallMode};

    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"
"#,
    )
    .unwrap();
    std::fs::write(app.join("main.sy"), "func main() {}").unwrap();
    assert!(!app.join("syx.lock").exists());
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    let err = install_project_with_mode(&app, InstallMode::Locked).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    assert!(msg.contains("C-4b"), "got: {msg}");
}

#[test]
fn c4c_publish_without_lock_rejected() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let pkg = root.path().join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"nolockpub\"\nversion = \"1.0.0\"\nmain = \"main.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("main.sy"), "func main() {}").unwrap();
    assert!(!pkg.join("syx.lock").exists());

    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let err = publish_package_signed(&pkg, &registry_url, &test_signing_key()).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    assert!(msg.contains("C-4c"), "got: {msg}");
    unpin_test_trust_root();
}

#[test]
fn c4c_publish_after_install_ok() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let pkg = root.path().join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"lockpub\"\nversion = \"1.0.0\"\nmain = \"lib.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("lib.sy"), "public func ping() -> Int { return 1 }").unwrap();

    install_project(&pkg).expect("seed lock");
    assert!(pkg.join("syx.lock").exists());
    publish_package_signed(&pkg, &registry_url, &test_signing_key()).expect("publish with lock");
    unpin_test_trust_root();
}

#[test]
fn c4c_publish_rejects_corrupt_lock() {
    pin_test_trust_root();
    let root = tempfile::tempdir().unwrap();
    let pkg = root.path().join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"badlock\"\nversion = \"1.0.0\"\nmain = \"main.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("main.sy"), "func main() {}").unwrap();
    std::fs::write(pkg.join("syx.lock"), "not = [[[valid toml").unwrap();

    let registry_dir = root.path().join("registry");
    std::fs::create_dir_all(&registry_dir).unwrap();
    let registry_url = format!(
        "file://{}",
        registry_dir.canonicalize().unwrap().to_string_lossy()
    );

    let err = publish_package_signed(&pkg, &registry_url, &test_signing_key()).unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("P001") || msg.contains("P014") || msg.contains("P039"),
        "corrupt lock must fail-closed, got: {msg}"
    );
    unpin_test_trust_root();
}

#[test]
fn c4c_require_publish_lock_api() {
    let root = tempfile::tempdir().unwrap();
    let pkg = root.path().join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("syx.toml"),
        "name = \"apilock\"\nversion = \"1.0.0\"\nmain = \"main.sy\"\n",
    )
    .unwrap();
    std::fs::write(pkg.join("main.sy"), "func main() {}").unwrap();

    let err = syx_pkg::require_publish_lock(&pkg).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014") && msg.contains("C-4c"), "got: {msg}");

    install_project(&pkg).expect("seed");
    syx_pkg::require_publish_lock(&pkg).expect("usable lock after install");
}

#[test]
fn c4d_graph_to_lockfile_omits_infra_env() {
    use syx_pkg::{graph_to_lockfile, ResolvedGraph, SyxManifest};

    std::env::set_var("SYX_REGISTRY_CDN", "https://cdn.example/v1");
    std::env::set_var("SYX_BUILD_FARM_QUEUE", "https://farm.example/q");
    std::env::set_var("SYX_MARKETPLACE_CDN", "https://mp.example");
    std::env::set_var("SYX_CACHE_REMOTE", "https://cache.example");
    std::env::set_var("SYX_BILLING_METER_ID", "meter-1");
    std::env::set_var("SYX_BILLING_SETTLEMENT_ID", "settle-1");
    std::env::set_var("SYX_HSM_KEY_REF", "hsm://k1");
    std::env::set_var("SYX_PLUGIN_UNLOAD_EPOCH", "9");
    std::env::set_var("SYX_MARKETPLACE_PUBLISH_EPOCH", "3");
    std::env::set_var("SYX_FARM_WORKER_ID", "worker-a");

    let lock = graph_to_lockfile(&ResolvedGraph::default(), &SyxManifest::default());

    assert!(
        lock.artifact_cdn_base.is_none(),
        "must not stamp SYX_REGISTRY_CDN"
    );
    assert!(
        lock.artifact_cdn_regions.is_empty(),
        "must not stamp phase8 CDN regions"
    );
    assert!(lock.resolved_region.is_empty());
    assert!(lock.cache_remote_nodes.is_empty());
    assert!(lock.farm_queue_url.is_none());
    assert!(lock.marketplace_cdn_base.is_none());
    assert_eq!(lock.plugin_unload_epoch, 0);
    assert!(lock.farm_worker_id.is_none());
    assert!(lock.hsm_key_ref.is_none());
    assert!(lock.billing_meter_id.is_none());
    assert!(lock.billing_settlement_id.is_none());
    assert_eq!(lock.marketplace_publish_epoch, 0);
    assert_eq!(lock.marketplace_plugin_epoch, 0);

    let text = toml::to_string(&lock).unwrap();
    assert!(
        !text.contains("artifact_cdn_regions"),
        "serialized lock must omit CDN regions noise"
    );
    assert!(
        !text.contains("farm_queue_url"),
        "serialized lock must omit farm_queue_url"
    );
    assert!(
        !text.contains("billing_meter_id"),
        "serialized lock must omit billing_meter_id"
    );

    for key in [
        "SYX_REGISTRY_CDN",
        "SYX_BUILD_FARM_QUEUE",
        "SYX_MARKETPLACE_CDN",
        "SYX_CACHE_REMOTE",
        "SYX_BILLING_METER_ID",
        "SYX_BILLING_SETTLEMENT_ID",
        "SYX_HSM_KEY_REF",
        "SYX_PLUGIN_UNLOAD_EPOCH",
        "SYX_MARKETPLACE_PUBLISH_EPOCH",
        "SYX_FARM_WORKER_ID",
    ] {
        std::env::remove_var(key);
    }
}

fn c4e_path_fixture() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let math_dir = root.path().join("math_pkg");
    std::fs::create_dir_all(&math_dir).unwrap();
    std::fs::write(
        math_dir.join("syx.toml"),
        "name = \"helper\"\nversion = \"1.0.0\"\nmain = \"helper.sy\"\n",
    )
    .unwrap();
    std::fs::write(
        math_dir.join("helper.sy"),
        "public func add(a: Int, b: Int) -> Int { return a + b }",
    )
    .unwrap();

    let app = root.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("syx.toml"),
        r#"name = "app"
version = "0.1.0"
main = "main.sy"

[dependencies.helper]
version = "1.0.0"
path = "../math_pkg"
"#,
    )
    .unwrap();
    std::fs::write(
        app.join("main.sy"),
        "import helper\nfunc main() { print(helper.add(1, 2)) }",
    )
    .unwrap();
    (root, app, math_dir)
}

#[test]
fn c4e_path_lock_writes_checksum() {
    use syx_pkg::{install_project_with_mode, load_lockfile, InstallMode, PackageSource};

    let (_root, app, _math) = c4e_path_fixture();
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    install_project_with_mode(&app, InstallMode::Unlocked).expect("unlocked path install");
    let lock = load_lockfile(&app).expect("load lock");
    let pkg = lock.packages.get("helper").expect("helper pin");
    match &pkg.source {
        PackageSource::Path { checksum, .. } => {
            assert!(
                checksum.starts_with("sha256:") && checksum.len() > "sha256:".len(),
                "C-4e: path lock must write sha256 checksum, got {checksum:?}"
            );
        }
        other => panic!("expected Path source, got {other:?}"),
    }
}

#[test]
fn c4e_locked_path_rejects_content_drift() {
    use syx_pkg::{install_project_with_mode, InstallMode};

    let (_root, app, math_dir) = c4e_path_fixture();
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    install_project_with_mode(&app, InstallMode::Unlocked).expect("seed lock");
    std::fs::write(
        math_dir.join("helper.sy"),
        "public func add(a: Int, b: Int) -> Int { return a + b + 1 }",
    )
    .unwrap();

    let err = install_project_with_mode(&app, InstallMode::Locked).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    assert!(msg.contains("C-4e"), "got: {msg}");
}

#[test]
fn c4e_locked_path_rejects_missing_checksum() {
    use syx_pkg::{install_project_with_mode, InstallMode};

    let (_root, app, _math) = c4e_path_fixture();
    std::env::remove_var("SYX_INSTALL_LOCKED");
    std::env::remove_var("SYX_INSTALL_UNLOCKED");

    install_project_with_mode(&app, InstallMode::Unlocked).expect("seed lock");

    let lock_path = app.join("syx.lock");
    let text = std::fs::read_to_string(&lock_path).unwrap();
    // Drop the checksum line so the pin looks like a pre- path lock.
    let stripped: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("checksum"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&lock_path, stripped).unwrap();

    let err = install_project_with_mode(&app, InstallMode::Locked).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("P014"), "got: {msg}");
    assert!(
        msg.contains("C-4e") && msg.contains("missing checksum"),
        "got: {msg}"
    );
}

/// Manifest↔lock thick residual park-prep inventory (≠ full reconcile / ≠ delete infra).
#[test]
fn c4f_manifest_lock_thick_residual_park_prep_ok() {
    use syx_pkg::{graph_to_lockfile, ResolvedGraph, SyxManifest};

    // Prior boundary: graph_to_lockfile still omits infra stamps.
    let lock = graph_to_lockfile(&ResolvedGraph::default(), &SyxManifest::default());
    assert!(
        lock.artifact_cdn_base.is_none() && lock.farm_queue_url.is_none(),
        "C-4d write-stop must remain"
    );

    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo = manifest_dir
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let adr =
        std::fs::read_to_string(repo.join("docs/adr/manifest-lock-thick-residual-park-prep.md"))
            .expect("read C-4f ADR");
    for needle in [
        "Full manifest↔lock reconcile GA",
        "Delete SyxLockfile infra fields GA",
        "Cross-source pin honesty",
        "Locked install drift detection beyond P014 subset",
        "Unlock checklist",
        "park C-0e",
        "C-4 remains `[x]`",
        "no `resolver` / `installer` default behavior change",
        "C-4e",
    ] {
        assert!(adr.contains(needle), "C-4f ADR must contain: {needle}");
    }

    let census = std::fs::read_to_string(
        repo.join("plan/harness/census-docs/c-4f-manifest-lock-thick-residual-park-prep-census.md"),
    )
    .expect("read C-4f census");
    for needle in [
        "C-4f",
        "Full manifest",
        "infra fields",
        "Cross-source",
        "P014",
        "park C-0e",
        "C-4",
        "[x]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-4f census must contain: {needle}"
        );
    }

    // Matrix ≠ keywords + cross-link must remain.
    let matrix =
        std::fs::read_to_string(repo.join("docs/gates/backend-ci-matrix.md")).expect("read matrix");
    for needle in [
        "manifest↔lock full reconcile",
        "delete SyxLockfile infra fields",
        "c-4f-manifest-lock-thick-residual-park-prep",
    ] {
        assert!(
            matrix.contains(needle),
            "matrix must retain C-4e ≠ / C-4f link: {needle}"
        );
    }

    // Schema still carries infra fields (delete GA parked).
    let lf = std::fs::read_to_string(repo.join("crates/syx-pkg/src/lockfile.rs"))
        .expect("read lockfile.rs");
    for needle in [
        "artifact_cdn_base",
        "farm_queue_url",
        "billing_meter_id",
        "marketplace_cdn_base",
    ] {
        assert!(
            lf.contains(needle),
            "SyxLockfile infra field must remain until delete-GA: {needle}"
        );
    }
}
