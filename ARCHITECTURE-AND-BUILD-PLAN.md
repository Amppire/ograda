# Ograda architecture review and build plan

Start with a macOS feasibility spike, then build an offline Rust CLI and an isolated workspace preview. Make the first public alpha contingent on a usable online workflow for one coding agent and a precise, tested description of its isolation. Use Ograda as the working name.

## Product goals and acceptance criteria

| Goal | Acceptance criteria |
| --- | --- |
| Agent autonomy within granted capabilities | On each supported host, complete a scripted offline edit, build, and test workflow that spawns subprocesses. For online alpha, also complete an authenticated edit and test task with one pinned agent and provider. Run each workflow three times after session setup with zero Ograda approval prompts, manual interventions, or policy changes. Use a fresh session each time. Record agent-originated approval prompts separately and require zero manual approvals in the reference workflow. |
| Host containment | Pass every required allow and deny control on every supported host. Use disposable fixtures to confirm that ungranted host files cannot be read or written, unrelated sessions and host services cannot be accessed, and direct egress is blocked in offline and gateway-only profiles. Verify that the source tree remains unchanged through staged execution, preview, and discard. Confirm required policy or backend setup failures prevent workload launch. Verify no fixture descendants remain five seconds after normal exit, timeout, interrupt, or supervisor crash for any profile claiming cleanup in those cases. Any failure blocks the affected profile from release. |
| Minimal resource overhead | For the native offline direct-workspace profile, target less than 50 ms p95 added startup latency over an unsandboxed launch, less than 15 MB combined idle RSS for Ograda-owned session processes, and less than 2% median elapsed-time overhead for a fixed CPU-bound workload. Require zero mandatory resident services. Use the same host, executable, and workload inputs for baseline and sandboxed runs. Report cold and warm startup separately, and report staging and gateway costs separately. |

These are initial release criteria for the tested workflows and host matrix. Containment uses synthetic fixtures and asserts the declared capability boundary. It cannot establish a probability of harm or guarantee protection against host-kernel vulnerabilities.

## Architecture review

| Proposal | Decision |
| --- | --- |
| Native execution with explicit capabilities | Keep. Compile grants into an effective policy before launch. Require backend support for every mandatory capability and abort if enforcement cannot be established. |
| Seatbelt first, Linux next | Keep macOS first because it is the intended workstation. Treat Seatbelt as a release risk and pin support to tested OS versions and architectures. The macOS manual marks `sandbox-exec` deprecated. [macOS manual](https://man.freebsd.org/cgi/man.cgi?manpath=macOS+27.0&query=sandbox-exec&sektion=1) |
| Repository-local TOML | Treat it as a request. Trusted presets and approvals live outside the workspace. An omitted request grants only the documented preset defaults. Deny unknown fields, unsupported requirements, and out-of-policy requests. Show grant provenance before launch. |
| Automatic toolchain discovery | Begin with explicit, read-only toolchain roots and a runtime-owned PATH. Give each session a synthetic home and private temp/cache directories. Add discovery after measuring which grants real workloads need. |
| Transactional workspace | Prioritize review before changes reach the source tree. Use a deliberately limited file model and preview first. Multi-file apply and remote effects have separate failure and recovery semantics. |
| Networking and credentials | Separate destination authorization from authenticated operations. An HTTPS tunnel can enforce a destination policy. Repository, branch, and API-operation rules require a cooperating client or a protocol-aware broker. Start with one supported agent/provider path. |
| Cross-platform runtime and SDK | Start with one Rust package and modules for policy, session, macOS, and workspace. Define a backend interface around tested capabilities before adding Linux. Publish an SDK after a real embedding use case exercises the interface. |
| Competitive positioning | Nono already documents native agent execution, proxy credential handling, and snapshot rollback. Validate the narrower hypothesis that users value a separate writable tree, a readable change preview, and explicit apply on dirty Git and non-Git projects. Test a representative workflow against Nono before investing in a new backend. [Nono repository](https://github.com/nolabs-ai/nono) |

## Trust and enforcement

The host OS, launcher, supervisor, trusted policy, and any broker sit inside the trusted computing base. Treat the workspace, its local policy, the agent and all descendants, and supervisor or broker inputs originating from a workload as untrusted. Native mode targets single-user developer workflows on tested hosts and shares the host kernel. Reserve hostile multi-tenant execution for an independently evaluated stronger backend.

- **Launch.** Resolve grants and executable search paths in trusted code. Create private session state, then launch with an environment allowlist and explicitly selected standard streams. Close other inherited descriptors. Establish OS restrictions before workload code runs. Keep the supervisor's state, control channels, and credentials outside workload grants.
- **Host access.** Model filesystem reads, writes, network, IPC, and process lifecycle separately. Check credential files, local services and sockets, process access, and link handling with disposable fixtures. Interactive terminal support needs its own acceptance check.
- **Lifecycle.** Define normal exit, timeout, interrupt, supervisor crash, and restart behavior. A process group is useful for signaling but alone cannot establish whole-session cleanup for arbitrary descendants. Advertise only the cleanup and resource guarantees the backend can demonstrate.
- **Network.** The first profile is offline. A subsequent gateway authorizes one session and one destination set, with direct egress blocked by the OS. Normalize destinations and validate the peer address actually connected to. Cover DNS, redirects, loopback, private, link-local and metadata addresses in gateway policy. Keep credential-bearing requests out of logs.
- **Staging.** Keep a baseline manifest in trusted state. Expose only the staged copy to the workload. Generate a host-side preview after the workload has stopped. Start with regular files and directories. Establish a supported link policy before broadening the file model. Revalidate source paths and baseline entries on apply, including creates and deletions. If concurrent writers cannot be reliably controlled, ship preview/export first. Before enabling apply, demonstrate conflict handling and interrupted-operation recovery. Describe the resulting guarantee precisely.
- **Audit.** Record policy decisions, session state transitions, and broker decisions. Omit environment values, credentials, and raw request bodies. Label diagnostics with the effective policy, backend, and host version, and report unsupported capabilities explicitly.

## Milestones and release gates

Estimates assume one experienced developer working substantially full-time. Gates determine sequencing. Calendar estimates are planning ranges.

| Milestone | Work | Exit criteria |
| --- | --- | --- |
| 0 · Feasibility, 1–2 weeks | Write the threat model and support matrix. Spike Seatbelt on the local macOS version and select the initial CI host. Compare a dirty checkout and a non-Git directory with Nono's documented workflow. | A fixture can read an approved tool directory and write its workspace. Unauthorized file, network and IPC operations fail on the supported host. Establish a credible descendant lifecycle strategy. If a required boundary cannot be enforced, limit the spike to internal use and evaluate Linux before committing to a macOS release. |
| 1 · Offline CLI, 2–3 weeks | Implement `ograda run -- <command>`, `doctor`, and `policy explain`. Add trusted policy loading, synthetic home, read-only toolchain grants and private session state. | Offline builds and tests run with preinstalled dependencies. Invalid policy and failed sandbox initialization abort before launch. Exit codes and interrupts propagate. Fixtures validate declared cleanup behavior on normal exit, timeout and crash. |
| 2 · Reviewable staging, 2–3 weeks | Implement staged launch, `diff`, and `discard`. Support Git and non-Git source trees with a bounded copy strategy and explicit metadata rules. Add `apply` only after the recovery gate. | Edits, creates and deletions appear in previews. The source stays unchanged through launch, preview and discard. Apply tests reject conflicts and unsafe paths and demonstrate recovery after an interrupted apply. Otherwise release preview/export. |
| 3 · Online agent preview, 2–4 weeks | Prototype enforced gateway-only egress and one agent/provider integration. Add a narrow credential broker if the client supports it. | One pinned agent version completes an authenticated coding task. Tests demonstrate allowed and denied connections, per-session authorization, and credential confinement. If authentication requires broad home or secret access, retain the offline preview until a supported integration is ready. |
| 4 · Public alpha, 2–3 weeks | Run the supported-host matrix, publish documentation and benchmark results, and obtain a second-person review of policy translation, launch, and staging. | Publish the autonomy and containment results, overhead measurements, supported agent versions, known limitations, and a vulnerability reporting channel. Hold the alpha for failed autonomy or containment criteria. If an overhead target is missed, resolve it or explicitly revise the target with measured evidence before release. Add Claude Code and a third agent once each passes the same compatibility checks. |

### Verification and performance

Run capability tests against the packaged binary on each supported host. Pair each denial case with an allowed control to distinguish enforcement from broken fixtures. Include checks for unknown policy fields, requests outside trusted grants, inaccessible toolchains, inherited environment and descriptors, separate sessions, and cleanup. Use temporary directories and local test services. Record the host version and test outcome alongside each supported feature.

Collect at least 100 paired warm launches and 20 paired cold launches per reference host. Report p50 and p95 for launch time and paired startup deltas. Measure idle RSS in a session with a waiting workload and exclude the workload itself. Use at least 20 paired CPU runs and report the median relative elapsed-time overhead. Capture staging time and storage for small and large trees, and record gateway request latency and session RSS separately.

### After alpha

Add Linux after the policy semantics stabilize. Probe required kernel and host features at runtime. Evaluate namespaces for visibility and lifecycle, Landlock for supported access controls, seccomp for syscall policy, and cgroups v2 where delegation supports aggregate limits. Landlock features vary by ABI and should be tested per supported host. Delay generalized credential integrations, live filesystem grant expansion, Windows, and VM support until their prerequisites have an owner and acceptance criteria. [Linux kernel Landlock documentation](https://www.kernel.org/doc/html/latest/userspace-api/landlock.html)

The review uses the supplied proposal and public documentation. It does not include source audits, runtime experiments, or benchmark measurements.
