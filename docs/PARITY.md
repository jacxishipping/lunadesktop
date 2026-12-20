# Luna Desktop — parity matrix (Phases 2–6, E2)

This matrix describes real platform-adapter capability, not just code or mock behavior. `not-supported` means the real adapter does not currently provide that capability. A mock is a test fixture, not evidence of platform support; platform-neutral core behavior is labelled `core-only` where applicable.

The source of the command-group table is `crates/core/src/parity.rs`; `tests/parity.rs` checks that each command-group row contains its three source status strings. It does not compare cell positions or reason text. Current implementation facts: the real Linux adapter fails closed, AT-SPI tree access is unimplemented, and Wayland operations are unavailable stubs. macOS `ObservationOps`, `ActionOps`, and `InputOps` are empty, and its ScreenCaptureKit capture entry point returns `PLATFORM_NOT_SUPPORTED`. Windows retains element tokens, but UIA dispatch always returns `PLATFORM_NOT_SUPPORTED` and `InputOps` is empty. None of those mock/core mechanisms establish native desktop support.

| Group | macOS | Windows | Linux |
|---|---|---|---|
| Observe (snapshot, find, get, is, screenshot, list-surfaces) | not-supported | not-supported | not-supported (real adapter); mock/test only |
| Act on a ref (click, type, set-value, check, toggle, focus, ...) | not-supported | not-supported | not-supported (real adapter); mock/test only |
| Keyboard & mouse (press, hover, drag, mouse-move, mouse-click, mouse-wheel) | not-supported | not-supported | not-supported (real adapter); mock fixture only |
| Held input (key-down, key-up, mouse-down, mouse-up) | not-supported | not-supported | not-supported (real adapter); mock/core tests only |
| Apps & windows (launch, list-apps, list-windows, focus, resize, ...) | not-supported | not-supported | not-supported (real adapter); mock/test only |
| Notifications (list, dismiss, action) | not-supported | not-supported | not-supported (real adapter); mock/test only |
| Clipboard (get, set, clear) | not-supported | not-supported | not-supported (real adapter); mock fixture only |
| Wait (wait-for, wait-for-gone) | not-supported | not-supported | not-supported (real adapter); mock polling only |
| Sessions (session start/list/end/show, daemon activation) | core-only; native daemon transport unavailable | core-only; native daemon transport unavailable | core/daemon supported (not desktop-adapter support) |
| Trace & cursor overlay | core trace only; cursor overlay unsupported | core trace only; cursor overlay unsupported | core trace only; Wayland overlay unavailable |
| Sandboxes (create, list, start, stop, exec, destroy, show, status) | not-supported | not-supported | supported (namespace tier; verified here) |
| System (status, permissions, version, batch, skills) | core reporting only; OS operations unsupported | core reporting only; OS operations unsupported | core reporting; desktop operations unsupported |

## Reasons and scope

- **Observe, actions, input, apps/windows, notifications, clipboard, and wait:** macOS tree/action/input traits are empty, and native capture returns `PLATFORM_NOT_SUPPORTED`. Windows has retained-token bookkeeping, but UIA dispatch is unavailable and input methods are not implemented. Linux observation and system operations fail closed; AT-SPI tree access is unimplemented. A missing D-Bus session bus produces a permission-denied result, while a bus without an AT-SPI client produces `PLATFORM_NOT_SUPPORTED`. The mock adapter exercises fixture behavior only; it does not establish Linux platform capability.
- **Wayland:** status reports Wayland input, portal capture, and cursor overlay as unavailable. A Wayland session is not enough to claim these operations work; no compositor/portal session implementation has been verified here.
- **Sessions and trace:** session-file bookkeeping and trace formats are core features. The macOS Unix-socket and Windows named-pipe daemon transports are stubs. Linux daemon/core tests do not establish support for desktop observation or control.
- **Sandboxes:** the Linux namespace tier was exercised here; it runs `unshare` with fresh tmpfs mounts over `$HOME` and `/tmp`, but the host filesystem outside those mounts remains visible (no chroot in this tier). Windows Sandbox is a `.wsb` configuration generator plus capability reporting, and the macOS VM provider is capability reporting only; neither is a runnable sandbox implementation here.
- **System:** status and permission guidance can report platform availability without implementing the corresponding OS operations. Batch, skills, session bookkeeping, and other core features must not be read as native-adapter parity.

## Luna Relay — per-platform capabilities (R5)

The relay capability report in `crates/core/src/relay_caps.rs` is the source for the relay rows. The Windows status below is a source-level report, not evidence of a working Windows capture implementation. There is no Windows build/runtime validation or verified Windows frame capture in this environment.

| Platform | Capture | Encoder | Status |
|---|---|---|---|
| Linux | ffmpeg x11grab (X11) | ffmpeg + libx264 (H.264 fMP4) | working — live-tested on the R0 test desktop (R1–R5) |
| Windows | Source describes WinRT GraphicsCapture / D3D11, with DXGI `ddagrab` and GDI `gdigrab` fallbacks; not Windows-verified | Source reports ffmpeg + libx264 (H.264 fMP4); not Windows-verified | reported as implemented — untested-live; Windows build, runtime, and capture remain unverified (R4) |
| macOS | not implemented | ffmpeg + libx264 (would apply) | not-done |

Windows relay-serving and capture integration is not verified here. Although platform-neutral relay code and Windows-specific source paths exist in the repository, no Windows host build, relay startup, indicator, or frame capture has been tested here. The cross-machine live test — Luna driving a Windows desktop on a real task while the user watches, pauses, and stops it, with the run in the audit log — is NOT DONE. No Windows live rig exists in this environment, and no Windows frame has been captured through the source-described path.

LAN reach (`--public`, R4) binds `0.0.0.0`, uses LAN IPv4 URLs, audits and displays the bind, and still requires pairing plus a live token; no public tunnel is created and the default remains loopback-only. **R5 certificate change:** the relay certificate includes the LAN IPv4 as an IP SAN (`ensure_cert_with_sans`, marker in `remote/cert-sans.json`). A rustls handshake test and `openssl x509` on a live `--public` session verified the certificate change. A same-VM TCP connection to the LAN IP is intercepted by this environment's egress gateway, so a live LAN watch from another machine is NOT DONE.

Recording (`relay start --record <name>`) stores session fMP4 video, a redacted timestamped event timeline, and a manifest under `<root>/relay/recordings/<name>/`; replay verifies video decoding and replays the linked action script through the policy choke point. Recording is host-enabled per session and off by default. Masks are viewer overlays, not burned into the video. These source/core-level features do not verify Windows capture or native desktop control.

## Core-feature verification boundaries (Phases 3–6)

The following are core or fixture results, not evidence of macOS, Windows, or real Linux desktop-adapter parity. No macOS or Windows live run exists here. The real Linux adapter was exercised only for status/fail-closed behavior; mock-based tests use a fixture adapter.

- **Policy, approvals, redaction, audit, dry-run (Phase 3):** exercised in core and against mock fixtures; behavior against real desktop applications is unverified.
- **Vision and smart snapshots (Phase 4):** vision refs, confidence thresholds, diffs, grouping, and tree-health logic were exercised with fixtures. Real OCR was not run here and no real desktop snapshot was captured.
- **MCP v2, SDKs, remote, leases (Phase 5):** core/in-process MCP, SDK, WSS, policy, and lease tests used mock/core paths. No live screen relay or Windows desktop was driven remotely.
- **Recorder/replay, app skills, doctor (Phase 6):** fixture-based record/replay and skills tests do not establish native platform support. Doctor reports the headless Linux environment honestly (accessibility denied, no D-Bus bus, no display); this is not a successful desktop-adapter test. No recorded flow has been replayed on macOS or Windows.

## What these environment limits mean

This is a headless Linux environment without a D-Bus session bus, AT-SPI implementation, Wayland session, or tesseract. macOS and Windows live rigs do not exist here. The Linux mock is a test fixture only; Linux real-adapter calls fail closed. macOS and Windows adapter paths are not live-verified, and the known empty traits/unsupported dispatch described above must not be represented as implemented platform capability. Native parity requires implementing and validating these paths on the corresponding operating systems.
