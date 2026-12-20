//! Windows adapter (Phase 2, E2 parity; R4 relay capture).
//!
//! Fail-closed Windows adapter scaffold. Refs can be associated with
//! retained tokens (see `tokens.rs`), but that token bookkeeping is
//! not a working observation or action backend: UIA dispatch always
//! returns `PLATFORM_NOT_SUPPORTED`, and `InputOps` is empty.
//!
//! R4: Windows relay-capture source is present, but it has not been
//! verified by a Windows build or runtime capture in this environment.
//! Windows behavior is not live-verified here. Token bookkeeping and
//! some source-level capture helpers have Linux-side tests; those do
//! not prove Windows capture works.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![allow(clippy::result_large_err)]

pub mod capture;
pub mod tokens;

use std::sync::Mutex;

use luna_desktop_core::adapter::{ActionOps, InputOps, ObservationOps, SystemOps};
use luna_desktop_core::error::LunaError;
use luna_desktop_core::refs::SavedRef;

use tokens::TokenStore;

/// Windows adapter.
pub struct WindowsAdapter {
    /// Retained element tokens (strict ref resolution).
    tokens: Mutex<TokenStore>,
}

impl WindowsAdapter {
    /// Create the adapter.
    pub fn new() -> Self {
        Self {
            tokens: Mutex::new(TokenStore::new()),
        }
    }

    /// Status: Windows operations are unavailable in this build, with
    /// the current evidence-based capability report.
    pub fn status() -> serde_json::Value {
        serde_json::json!({
            "platform": "windows",
            "available": false,
            "detail": "Windows adapter is a fail-closed scaffold in this build; no Windows live rig exists in this environment.",
            "observation": "retained-token resolution only; no UIA tree implementation",
            "input": "unsupported (InputOps is empty)",
            "capture": "relay capture source is present but unverified/untested on Windows",
            "relay_capture": "source present; Windows build, runtime, and live capture unverified (R4)",
            "relay_serving": "platform-neutral relay-serving source is present; Windows host startup/integration is unverified here; cross-machine live test NOT DONE",
            "action_ops_coverage": "0/7 (all UIA dispatch returns PLATFORM_NOT_SUPPORTED)",
            "input_ops_coverage": "0/8",
            "retained_tokens": true,
            "permission_guide": permission_guide(),
        })
    }

    /// Resolve a saved ref strictly through its retained token.
    fn resolve_token(&self, saved: &SavedRef) -> Result<tokens::RetainedToken, LunaError> {
        let mut store = self
            .tokens
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        store.resolve(saved)
    }

    /// UIA dispatch for one semantic action. The backend is not linked
    /// in this build, including on Windows, so dispatch always fails closed.
    fn uia_dispatch(&self, _token: &tokens::RetainedToken, _action: &str) -> Result<(), LunaError> {
        Err(uia_unavailable())
    }
}

/// UIA dispatch is unavailable in this build: the `windows` crate
/// bindings are not vendored, so the backend is not linked.
#[cfg(target_os = "windows")]
fn uia_unavailable() -> LunaError {
    LunaError::platform_not_supported(
        "UIA action dispatch is not linked in this build (windows crate bindings pending)",
    )
}

/// UIA dispatch is unavailable on non-Windows hosts.
#[cfg(not(target_os = "windows"))]
fn uia_unavailable() -> LunaError {
    LunaError::platform_not_supported(
        "UIA action dispatch is not available on this host (not Windows)",
    )
}

impl Default for WindowsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// Permission guide flow: text guidance + status reporting. No fake
/// OS calls — on this host the status is honestly `unknown`.
pub fn permission_guide() -> serde_json::Value {
    serde_json::json!({
        "platform": "windows",
        "status": "unknown (not a Windows host)",
        "steps": [
            "Open Settings > Privacy & security > App permissions.",
            "Grant the app access where Luna Desktop asks for it (no separate Accessibility toggle exists on Windows; UIA works for apps running at the same integrity level).",
            "If an app runs elevated (Run as administrator), Luna Desktop must run elevated too, or UIA will refuse to see it.",
            "For screen capture, allow the app in Settings > Privacy & security > Screen capture / GraphicsCapture when prompted.",
            "Re-run `luna-desktop permissions` after granting access; the status above should change from unknown."
        ],
        "note": "This guide is text only; Luna Desktop does not change Windows settings itself."
    })
}

impl ObservationOps for WindowsAdapter {
    /// Strict resolution through the retained token store.
    fn resolve_element_strict(
        &self,
        saved: &SavedRef,
    ) -> Result<luna_desktop_core::snapshot::Element, LunaError> {
        self.resolve_token(saved)?;
        let mut element = saved.identity.clone();
        element.id = format!("e{}", saved.number);
        Ok(element)
    }
}

impl ActionOps for WindowsAdapter {
    fn click_element(&self, saved: &SavedRef) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "click")
    }

    fn double_click_element(&self, saved: &SavedRef) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "double-click")
    }

    fn triple_click_element(&self, saved: &SavedRef) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "triple-click")
    }

    fn right_click_element(&self, saved: &SavedRef) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "right-click")
    }

    fn type_text(&self, saved: &SavedRef, _text: &str) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "type")
    }

    fn set_value(&self, saved: &SavedRef, _value: &str) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "set-value")
    }

    fn clear_value(&self, saved: &SavedRef) -> Result<(), LunaError> {
        let token = self.resolve_token(saved)?;
        self.uia_dispatch(&token, "clear")
    }
}

impl InputOps for WindowsAdapter {}

impl SystemOps for WindowsAdapter {
    fn get_status(&self) -> Result<serde_json::Value, LunaError> {
        Ok(Self::status())
    }

    fn get_permissions(&self) -> Result<serde_json::Value, LunaError> {
        Ok(permission_guide())
    }

    fn cursor_overlay_start(&self, _label: &str) -> Result<serde_json::Value, LunaError> {
        Err(LunaError::platform_not_supported(
            "cursor overlay is not available on this host (not Windows)",
        ))
    }

    fn cursor_overlay_stop(&self) -> Result<serde_json::Value, LunaError> {
        Err(LunaError::platform_not_supported(
            "cursor overlay is not available on this host (not Windows)",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uia_dispatch_fails_closed_even_with_a_retained_token() {
        let adapter = WindowsAdapter::new();
        let token = tokens::RetainedToken {
            token: "uia:test".to_string(),
            native_id: "native:test".to_string(),
            pid: 1,
            process_token: "pid-1".to_string(),
            role: "button".to_string(),
            name: "Submit".to_string(),
            description: String::new(),
            created_at_ms: 0,
            last_used_ms: 0,
        };
        let error = adapter
            .uia_dispatch(&token, "click")
            .expect_err("dispatch is unavailable");
        assert_eq!(
            error.code,
            luna_desktop_core::error::ErrorCode::PlatformNotSupported
        );
    }

    #[test]
    fn status_does_not_claim_working_actions_or_input() {
        let status = WindowsAdapter::status();
        assert_eq!(
            status.get("action_ops_coverage").and_then(|v| v.as_str()),
            Some("0/7 (all UIA dispatch returns PLATFORM_NOT_SUPPORTED)")
        );
        assert_eq!(
            status.get("input_ops_coverage").and_then(|v| v.as_str()),
            Some("0/8")
        );
        assert_eq!(
            status.get("retained_tokens").and_then(|v| v.as_bool()),
            Some(true)
        );
    }
}
