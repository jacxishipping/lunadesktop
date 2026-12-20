//! Parity matrix data (Phase 2, E2): every command group crossed
//! with macOS / Windows / Linux, with a status and a reason.
//!
//! Platform support means a working real-platform adapter, not a
//! mock fixture or platform-neutral core feature. Linux currently
//! fails closed: AT-SPI tree access is unimplemented and Wayland
//! operations are unavailable stubs. macOS tree/action/input traits
//! are empty and native capture returns PLATFORM_NOT_SUPPORTED.
//! Windows retains element tokens, but UIA dispatch always returns
//! PLATFORM_NOT_SUPPORTED and InputOps is empty. See `docs/PARITY.md`;
//! `tests/parity.rs` checks that its table matches this one.

/// One cell of the parity matrix.
#[derive(Clone, Copy, Debug)]
pub struct ParityCell {
    /// Status string, e.g. `not-supported (real adapter); mock/test only`.
    pub status: &'static str,
    /// Why this status holds.
    pub reason: &'static str,
}

/// One row: a command group across the three platforms.
#[derive(Clone, Copy, Debug)]
pub struct ParityRow {
    /// Command group name, as in the spec.
    pub group: &'static str,
    /// macOS cell.
    pub macos: ParityCell,
    /// Windows cell.
    pub windows: ParityCell,
    /// Linux cell.
    pub linux: ParityCell,
}

const MACOS_UNSUPPORTED: &str = "macOS ObservationOps, ActionOps, and InputOps are empty; native ScreenCaptureKit capture returns PLATFORM_NOT_SUPPORTED. No macOS live validation exists here.";
const WINDOWS_UNSUPPORTED: &str = "Windows has retained element tokens only; UIA dispatch always returns PLATFORM_NOT_SUPPORTED and InputOps is empty. No Windows live validation exists here.";
const LINUX_UNSUPPORTED: &str = "The real Linux adapter fails closed: AT-SPI tree access is unimplemented; Wayland input, capture, and overlay paths are unavailable. MockAdapter is a test fixture, not Linux platform support.";
const LINUX_MOCK_ONLY: &str = "The mock adapter verifies fixture behavior only; it is not evidence of Linux platform support. Real Linux operations fail closed because AT-SPI is unimplemented and Wayland paths are unavailable.";

/// The full parity table: 12 command groups x 3 platforms.
pub fn parity_rows() -> Vec<ParityRow> {
    vec![
        ParityRow {
            group: "Observe (snapshot, find, get, is, screenshot, list-surfaces)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock/test only",
                reason: LINUX_UNSUPPORTED,
            },
        },
        ParityRow {
            group: "Act on a ref (click, type, set-value, check, toggle, focus, ...)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock/test only",
                reason: LINUX_UNSUPPORTED,
            },
        },
        ParityRow {
            group: "Keyboard & mouse (press, hover, drag, mouse-move, mouse-click, mouse-wheel)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock fixture only",
                reason: LINUX_MOCK_ONLY,
            },
        },
        ParityRow {
            group: "Held input (key-down, key-up, mouse-down, mouse-up)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock/core tests only",
                reason: LINUX_MOCK_ONLY,
            },
        },
        ParityRow {
            group: "Apps & windows (launch, list-apps, list-windows, focus, resize, ...)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock/test only",
                reason: LINUX_UNSUPPORTED,
            },
        },
        ParityRow {
            group: "Notifications (list, dismiss, action)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock/test only",
                reason: LINUX_UNSUPPORTED,
            },
        },
        ParityRow {
            group: "Clipboard (get, set, clear)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock fixture only",
                reason: LINUX_MOCK_ONLY,
            },
        },
        ParityRow {
            group: "Wait (wait-for, wait-for-gone)",
            macos: ParityCell {
                status: "not-supported",
                reason: MACOS_UNSUPPORTED,
            },
            windows: ParityCell {
                status: "not-supported",
                reason: WINDOWS_UNSUPPORTED,
            },
            linux: ParityCell {
                status: "not-supported (real adapter); mock polling only",
                reason: LINUX_MOCK_ONLY,
            },
        },
        ParityRow {
            group: "Sessions (session start/list/end/show, daemon activation)",
            macos: ParityCell {
                status: "core-only; native daemon transport unavailable",
                reason: "Session-file bookkeeping is platform-neutral; the macOS daemon transport is a stub and is not platform support.",
            },
            windows: ParityCell {
                status: "core-only; native daemon transport unavailable",
                reason: "Session-file bookkeeping is platform-neutral; the Windows named-pipe daemon transport is a stub and is not platform support.",
            },
            linux: ParityCell {
                status: "core/daemon supported (not desktop-adapter support)",
                reason: "Session/daemon behavior is verified in core tests; this does not establish Linux desktop observation or control support.",
            },
        },
        ParityRow {
            group: "Trace & cursor overlay",
            macos: ParityCell {
                status: "core trace only; cursor overlay unsupported",
                reason: "Trace bookkeeping is core functionality; the macOS cursor overlay is unsupported by this adapter.",
            },
            windows: ParityCell {
                status: "core trace only; cursor overlay unsupported",
                reason: "Trace bookkeeping is core functionality; the Windows cursor overlay returns PLATFORM_NOT_SUPPORTED.",
            },
            linux: ParityCell {
                status: "core trace only; Wayland overlay unavailable",
                reason: "Trace bookkeeping is core functionality; Wayland cursor overlay paths are unavailable stubs, not verified Linux support.",
            },
        },
        ParityRow {
            group: "Sandboxes (create, list, start, stop, exec, destroy, show, status)",
            macos: ParityCell {
                status: "not-supported",
                reason: "macOS VM provider is capability reporting only (Phase 5); this is not a runnable sandbox implementation.",
            },
            windows: ParityCell {
                status: "not-supported",
                reason: "Windows Sandbox provider is a .wsb config generator plus capability reporting (Phase 5); this is not a runnable sandbox implementation.",
            },
            linux: ParityCell {
                status: "supported (namespace tier; verified here)",
                reason: "Linux namespace tier runs unshare with a fresh tmpfs over $HOME and /tmp (Phase 5); the host filesystem outside those mounts remains visible — no chroot in this tier.",
            },
        },
        ParityRow {
            group: "System (status, permissions, version, batch, skills)",
            macos: ParityCell {
                status: "core reporting only; OS operations unsupported",
                reason: "Status/permission guidance is informational; native tree, capture, and input operations are unavailable.",
            },
            windows: ParityCell {
                status: "core reporting only; OS operations unsupported",
                reason: "Status/permission guidance is informational; UIA dispatch and input operations are unavailable.",
            },
            linux: ParityCell {
                status: "core reporting; desktop operations unsupported",
                reason: "Status/permissions report the headless host; batch and skills are core features, while real desktop operations fail closed.",
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_covers_twelve_groups_and_has_reasons() {
        let rows = parity_rows();
        assert_eq!(rows.len(), 12);
        for row in &rows {
            assert!(!row.group.is_empty());
            assert!(!row.macos.status.is_empty() && !row.macos.reason.is_empty());
            assert!(!row.windows.status.is_empty() && !row.windows.reason.is_empty());
            assert!(!row.linux.status.is_empty() && !row.linux.reason.is_empty());
        }
    }

    #[test]
    fn real_desktop_capabilities_are_not_overstated() {
        let rows = parity_rows();
        for row in &rows[..8] {
            assert_eq!(row.macos.status, "not-supported", "{}", row.group);
            assert_eq!(row.windows.status, "not-supported", "{}", row.group);
            assert!(
                row.linux.status.starts_with("not-supported"),
                "{}",
                row.group
            );
        }
        assert!(
            rows[0]
                .linux
                .reason
                .contains("test fixture, not Linux platform support")
        );
        assert!(rows[8].linux.status.contains("core/daemon supported"));
        assert!(rows[10].linux.status.contains("namespace tier"));
    }
}
