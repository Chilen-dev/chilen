use std::process::Command;

/// The short commit hash, or empty when git metadata is unavailable.
///
/// Source tarballs ship without a `.git` directory and tagged releases are identified by their
/// version alone, so a missing hash is expected, not an error.
fn git_commit() -> String {
    // No git binary, or not a git checkout: both are fine.
    let Ok(output) = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
    else {
        return String::new();
    };

    if !output.status.success() {
        return String::new();
    }

    String::from_utf8(output.stdout)
        .map(|commit| commit.trim().to_string())
        .unwrap_or_default()
}

fn main() {
    let commit = git_commit();
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();

    let version_line = if commit.is_empty() {
        format!("v{version}")
    } else {
        format!("v{version}, built from {commit}")
    };

    if !commit.is_empty() {
        println!("cargo:rustc-env=APP_GIT_COMMIT={commit}");
    }
    println!("cargo:rustc-env=APP_VERSION_LINE={version_line}");

    // A runtime check, not cfg(windows): build scripts compile for the host, so this must
    // key off the target being built. Only stamp resources when building on Windows itself;
    // cross-target clippy from Linux has no resource compiler and doesn't need the resource.
    let target_is_windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let host_is_windows = std::env::var("HOST").is_ok_and(|host| host.contains("windows"));
    if target_is_windows && host_is_windows {
        compile_windows_resources();
    }
}

/// Stamps the Windows VERSIONINFO resource and the app icon into the executable.
///
/// `FileDescription` is what the shell uses as the application name in media overlays and
/// taskbar tooltips, so it says "Chilen" rather than the crate name.
fn compile_windows_resources() {
    println!("cargo:rerun-if-changed=packaging/icons/chilen.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("packaging/icons/chilen.ico")
        .set("ProductName", "Chilen")
        .set("FileDescription", "Chilen")
        .set("OriginalFilename", "chilen.exe");
    res.compile()
        .expect("Could not compile the Windows resource file");
}
