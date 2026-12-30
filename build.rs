//! Builds the phone remote in `web/` (React + Rust WASM) into one HTML file
//! that `src/server.rs` embeds. Needs Node.js. Also sets `RUSTOKE_VERSION` (see `version`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let root = PathBuf::from(env("CARGO_MANIFEST_DIR"));
    let version = version(&root);
    println!("cargo:rustc-env=RUSTOKE_VERSION={version}");
    if env("CARGO_CFG_TARGET_OS") == "windows" {
        embed_windows_version(&version);
    }
    let web = root.join("web");
    let out = PathBuf::from(env("OUT_DIR")).join("web");

    for input in [
        "index.html",
        "package.json",
        "package-lock.json",
        "tsconfig.json",
        "vite.config.ts",
        "src",
        "wasm/Cargo.toml",
        "wasm/Cargo.lock",
        "wasm/src",
    ] {
        // `src/wasm-pkg` is rewritten by every build, so list `src` without it.
        watch(&web.join(input));
    }

    // Kept inside the project, so a broken per-user npm cache cannot stop the build.
    let cache = root.join("target").join("npm-cache");
    let installed = web.join("node_modules/.package-lock.json");
    if modified(&installed) < modified(&web.join("package-lock.json")) {
        let mut install = npm(&web);
        install.args(["ci", "--no-audit", "--no-fund", "--cache"]);
        run(install.arg(&cache), "npm ci");
    }
    let mut build = npm(&web);
    build.args(["run", "build"]).env("RUSTOKE_WEB_OUT", &out);
    run(&mut build, "npm run build");
}

/// The version shown in the app. Releases are versioned by git tag, not by Cargo.toml: CI passes
/// the tag in `VERSION`, and other builds show the latest tag with a `-dev` suffix.
fn version(root: &Path) -> String {
    println!("cargo:rerun-if-env-changed=VERSION");
    // Cargo reruns the script on every build if a watched file is missing.
    for path in [".git/HEAD", ".git/packed-refs", ".git/refs/tags"] {
        if root.join(path).exists() {
            watch(&root.join(path));
        }
    }
    let release = std::env::var("VERSION").unwrap_or_default();
    if !release.trim().is_empty() {
        return release.trim().trim_start_matches('v').to_string();
    }
    let latest = Command::new("git")
        .args(["describe", "--tags", "--abbrev=0", "--match", "v*"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .unwrap_or_else(|| env("CARGO_PKG_VERSION"));
    format!("{}-dev", latest.trim().trim_start_matches('v'))
}

/// Fills in the details Windows shows for the .exe (Properties > Details).
fn embed_windows_version(version: &str) {
    // The numeric fields hold four 16-bit parts and cannot carry a suffix such as `-dev`.
    let mut parts = version
        .split('-')
        .next()
        .unwrap_or_default()
        .split('.')
        .map(|part| part.parse::<u16>().unwrap_or(0));
    let number = (0..4).fold(0, |number, _| {
        (number << 16) | u64::from(parts.next().unwrap_or(0))
    });

    let mut resource = winresource::WindowsResource::new();
    resource
        .set("ProductName", "Rustoke")
        .set("FileDescription", "Rustoke")
        .set("ProductVersion", version)
        .set("FileVersion", version)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, number)
        .set_version_info(winresource::VersionInfo::FILEVERSION, number);
    if let Err(e) = resource.compile() {
        // Checking the Windows target from another system may lack a resource compiler.
        if cfg!(windows) {
            panic!("cannot embed the version in the .exe: {e}");
        }
        println!("cargo:warning=the .exe has no version details: {e}");
    }
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is set by Cargo"))
}

fn watch(path: &Path) {
    if path.file_name().is_some_and(|name| name == "wasm-pkg") {
        return;
    }
    match path.read_dir() {
        Ok(entries) if path.ends_with("web/src") => {
            entries.flatten().for_each(|entry| watch(&entry.path()));
        }
        _ => println!("cargo:rerun-if-changed={}", path.display()),
    }
}

fn modified(path: &Path) -> Option<std::time::SystemTime> {
    path.metadata().and_then(|m| m.modified()).ok()
}

fn npm(web: &Path) -> Command {
    // On Windows npm is a batch file, which only `cmd` can start.
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "npm"]);
        command
    } else {
        Command::new("npm")
    };
    command.current_dir(web);
    // The nested wasm build must not inherit the flags of the app's build.
    for name in [
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTFLAGS",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
    ] {
        command.env_remove(name);
    }
    command
}

fn run(command: &mut Command, what: &str) {
    match command.status() {
        Ok(status) if status.success() => {}
        Ok(status) => panic!("{what} in web/ failed: {status}"),
        Err(e) => panic!("cannot run {what}: {e}. Building Rustoke needs Node.js 22 or newer."),
    }
}
