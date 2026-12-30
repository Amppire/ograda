# Milestone 0 · macOS Seatbelt feasibility

**Status: targeted enforcement verified. Deny-default launch and the milestone exit gate remain open.**

Test host reported macOS 27.3.1 (26C91), arm64, and Rust 1.99.0. This is one host observation. The probe uses the installed `/usr/bin/sandbox-exec` and has no Rust dependencies.

## Reproduce

From a local macOS terminal, run `cargo run --offline` for the deny-default candidate and `cargo run --offline -- --focused` for the fixture-specific diagnostic. The probe runs its own executable as the workload, clears the child environment, and uses a private temporary directory and two local listeners. Cleanup runs on normal return. Each mode first requires the unsandboxed controls to succeed. A missing workload marker leaves the restricted checks unverified and produces a nonzero exit.

The outer tool sandbox blocked the normal probe invocation and rejected a separate test profile at `sandbox_apply`. The runs below used authorized local execution outside that outer sandbox.

## Results

| Fixture operation | Unsandboxed control | Focused profile | Deny-default candidate |
| --- | --- | --- | --- |
| Read toolchain fixture | Allowed | Allowed | Unverified |
| Write toolchain fixture | Allowed | Denied | Unverified |
| Read workspace fixture | Allowed | Allowed | Unverified |
| Write workspace fixture | Allowed | Allowed | Unverified |
| Read ungranted host fixture | Allowed | Denied | Unverified |
| Write ungranted host fixture | Allowed | Denied | Unverified |
| Connect to listening loopback TCP port | Allowed | Denied | Unverified |
| Connect to listening Unix-domain socket | Allowed | Denied | Unverified |

The focused profile returned success. Every expected denial returned `EPERM`. It starts from allow-default and adds targeted file denials and a network denial, so its results apply only to the exercised operations. Keep this mode for diagnostics with disposable fixtures.

The deny-default candidate returned failure after the launched process exited with SIGABRT before emitting `WORKLOAD_STARTED`. The cause remains unknown. This run provides no evidence of compatibility with arbitrary executables or of the candidate's behavior once a workload starts.

## Remaining feasibility work

- Diagnose startup with a minimal executable and macOS diagnostics. Then validate the smallest runtime grants required for the Rust fixture and representative installed tools.
- Verify descriptor handling, subprocess inheritance, timeouts and cleanup after supervisor failure. Establish a credible descendant lifecycle strategy.
- Extend coverage to filesystem metadata and links, additional network protocols and addresses, and other local IPC interfaces. Repeat the checks on every proposed supported macOS version.
- Complete the dirty Git and non-Git workflow comparison with Nono. Measure overhead after the required profile can launch.

Keep the macOS milestone gate open until the deny-default profile launches and passes its checks and the lifecycle strategy has been demonstrated.
