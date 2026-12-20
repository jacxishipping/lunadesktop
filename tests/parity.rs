//! Parity tests: docs must match the source matrix, and platform
//! adapters must not overstate real capabilities. The Linux mock is
//! exercised as a fixture only; it does not establish Linux support.

use std::process::Command;

use luna_desktop_core::adapter::{ActionOps, InputOps, ObservationOps, SystemOps};
use luna_desktop_core::error::ErrorCode;
use luna_desktop_core::refs::{CaptureProof, SavedRef};
use luna_desktop_core::snapshot::{Element, Window};
use serde_json::Value;

fn parity_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join("PARITY.md")
}

fn luna_home(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("luna-parity-{}-{tag}", std::process::id()))
}

fn run(home: &std::path::Path, args: &[&str], mock: bool) -> (Value, i32) {
    let mut cmd = Command::new(
        std::env::var("CARGO_BIN_EXE_luna-desktop")
            .expect("Cargo exposes the binary path at integration-test runtime"),
    );
    cmd.env("LUNA_DESKTOP_HOME", home);
    if mock {
        cmd.env("LUNA_DESKTOP_MOCK", "1");
    }
    cmd.env_remove("DBUS_SESSION_BUS_ADDRESS");
    cmd.args(args);
    let output = cmd.output().expect("run luna-desktop");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let value: Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|_| panic!("CLI output was not a JSON envelope: {stdout}"));
    (value, output.status.code().unwrap_or(-1))
}

fn saved_ref() -> SavedRef {
    let element = Element::default();
    let window = Window::default();
    SavedRef::from_element("s1", 1, &element, &window, CaptureProof::Unique)
}

#[test]
fn matrix_file_matches_code_table() {
    let text = std::fs::read_to_string(parity_path()).expect("read PARITY.md");
    let rows = luna_desktop_core::parity::parity_rows();
    assert_eq!(rows.len(), 12, "matrix must cover 12 command groups");
    for row in &rows {
        let line = text
            .lines()
            .find(|l| l.contains(row.group))
            .unwrap_or_else(|| panic!("PARITY.md has no row for group '{}'", row.group));
        assert!(
            line.contains(row.macos.status),
            "row '{}' macOS cell must say '{}': {line}",
            row.group,
            row.macos.status
        );
        assert!(
            line.contains(row.windows.status),
            "row '{}' Windows cell must say '{}': {line}",
            row.group,
            row.windows.status
        );
        assert!(
            line.contains(row.linux.status),
            "row '{}' Linux cell must say '{}': {line}",
            row.group,
            row.linux.status
        );
    }
    assert!(text.contains("mock is a test fixture"));
    assert!(text.contains("D-Bus session bus"));
    assert!(text.contains("AT-SPI tree access is unimplemented"));
    assert!(text.contains("UIA dispatch always returns `PLATFORM_NOT_SUPPORTED`"));
}

#[test]
fn linux_real_adapter_fails_closed_while_mock_remains_a_fixture() {
    let home = luna_home("caps");
    let _ = std::fs::remove_dir_all(&home);

    let (mock_status, code) = run(&home, &["status"], true);
    assert_eq!(code, 0, "mock status failed: {mock_status}");
    assert_eq!(
        mock_status
            .get("data")
            .and_then(|d| d.get("mock"))
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    let (snap, code) = run(&home, &["snapshot", "--app", "FixtureApp"], true);
    assert_eq!(code, 0, "mock fixture snapshot failed: {snap}");

    let (real_status, code) = run(&home, &["status"], false);
    assert_eq!(code, 0, "real status report failed: {real_status}");
    assert_eq!(
        real_status
            .get("data")
            .and_then(|d| d.get("accessibility"))
            .and_then(|v| v.as_str()),
        Some("denied")
    );
    assert_eq!(
        real_status
            .get("data")
            .and_then(|d| d.get("supported_surfaces"))
            .and_then(|v| v.as_array())
            .map(Vec::len),
        Some(0)
    );
    let (real_snap, code) = run(&home, &["snapshot", "--app", "FixtureApp"], false);
    assert_eq!(code, 1, "real snapshot must fail closed: {real_snap}");
    assert_eq!(
        real_snap
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("PERM_DENIED")
    );

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn macos_and_windows_capability_reports_match_unsupported_implementations() {
    let mac = luna_desktop_macos::MacosAdapter::new();
    assert_eq!(
        mac.observe_tree(None)
            .expect_err("macOS tree access is empty")
            .code,
        ErrorCode::PlatformNotSupported
    );
    assert_eq!(
        mac.click_element(&saved_ref())
            .expect_err("macOS actions are empty")
            .code,
        ErrorCode::PlatformNotSupported
    );
    assert_eq!(
        mac.press_key("A").expect_err("macOS input is empty").code,
        ErrorCode::PlatformNotSupported
    );
    assert_eq!(
        mac.screenshot()
            .expect_err("native ScreenCaptureKit path fails closed")
            .code,
        ErrorCode::PlatformNotSupported
    );
    let mac_status = luna_desktop_macos::MacosAdapter::status();
    assert_eq!(
        mac_status.get("available").and_then(|v| v.as_bool()),
        Some(false)
    );
    assert_eq!(
        mac_status
            .get("capture")
            .and_then(|v| v.get("available"))
            .and_then(|v| v.as_bool()),
        Some(false)
    );

    let windows = luna_desktop_windows::WindowsAdapter::new();
    assert_eq!(
        windows
            .press_key("A")
            .expect_err("Windows InputOps is empty")
            .code,
        ErrorCode::PlatformNotSupported
    );
    let win_status = luna_desktop_windows::WindowsAdapter::status();
    assert_eq!(
        win_status
            .get("action_ops_coverage")
            .and_then(|v| v.as_str()),
        Some("0/7 (all UIA dispatch returns PLATFORM_NOT_SUPPORTED)")
    );
    assert_eq!(
        win_status
            .get("input_ops_coverage")
            .and_then(|v| v.as_str()),
        Some("0/8")
    );
    assert_eq!(
        win_status.get("retained_tokens").and_then(|v| v.as_bool()),
        Some(true),
        "retained token bookkeeping is preserved without implying UIA support"
    );
    assert!(
        win_status
            .get("relay_capture")
            .and_then(|v| v.as_str())
            .is_some_and(|text| text.contains("unverified/untested") || text.contains("unverified"))
    );
}

#[test]
fn wayland_capabilities_are_unavailable_stubs() {
    let wayland = luna_desktop_linux::wayland::wayland_capabilities();
    assert!(wayland.iter().all(|capability| !capability.available));
    assert!(wayland.iter().all(|capability| !capability.tested_here));
}
