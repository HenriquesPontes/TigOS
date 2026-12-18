# TigOS Architecture

**TigOS** is an independent, AI-native operating system built from first principles upon **Universal Computing Architecture (UCA)**. It is conceived to run first in a fast macOS QEMU simulator (`aarch64` UEFI) and evolve into a daily-driver desktop platform on bare-metal UEFI hardware.

> **UCA is the architecture. TigOS is the operating system.**

---

## Branded Component Architecture

| Component | Role in UCA / TigOS | Current Phase 1 Status |
| :--- | :--- | :--- |
| **UCA** | Universal Computing Architecture · Open architectural standard | **Active** — Specified in [UCA_SPECIFICATION.md](UCA_SPECIFICATION.md) & [`tigos-abi`](../crates/tigos-abi/src/lib.rs) |
| **TigKernel** | Original `#![no_std]` Rust capability microkernel + UHI + IPC | **Active** — Boots via UEFI in QEMU (`aarch64` EL1, `VBAR_EL1`, heap, oCap, IPC, UHI) |
| **TigRuntime** | Universal cross-platform application execution (Wasm/WASI + compat) | **Planned (Phase 4)** — Capability-sandboxed portable component runtime |
| **Tig Intelligence** | Native AI reasoning & local NPU/GPU inference service | **Planned (Phase 5)** — Capability-gated (`AI_INVOKE`) context & intent engine |
| **Tig Connect** | Distributed computing engine & location-transparent QUIC IPC | **Foundation** — Local capability-gated `IpcRouter` with cap delegation |
| **Tig Studio** | Open developer tools, `tigos-sdk`, WIT contracts, and simulator | **Active (Phase 1)** — `tigos-abi`, Cargo workspace, [`run-sim.sh`](../scripts/run-sim.sh) |
| **Tig Design** | Universal adaptive human interaction & visual design system | **Active (Phase 1)** — `ramfb` GOP dark telemetry dashboard + PL011 UART shell |

---

## Layered System Stack

```text
┌───────────────────────────────────────────────────────────────────────┐
│  Tig Design — Adaptive Human Interaction System (UI Shell / Compositor)│
├───────────────────┬─────────────────────┬─────────────────────────────┤
│  TigRuntime       │  Tig Intelligence   │  Continuous Workspace       │
│  (Wasm / Compat)  │  (Native AI Layer)  │  (Versioned Object Store)   │
├───────────────────┴─────────────────────┴─────────────────────────────┤
│  Tig Connect — Distributed Computing Engine (Cap IPC -> QUIC Mesh)    │
├───────────────────────────────────────────────────────────────────────┤
│  Unified Security & Permission Architecture (Object-Capabilities)     │
├───────────────────────────────────────────────────────────────────────┤
│  Universal Hardware Interface (UHI Registry + VirtIO MMIO / DDE)      │
├───────────────────────────────────────────────────────────────────────┤
│  TigKernel — Original Microkernel (no_std Rust: EL1, MM, Caps, IPC)   │
└───────────────────────────────────────────────────────────────────────┘
```

## Mapping the 9 Core Pillars

1. **Original Operating System Kernel (`TigKernel`):** `#![no_std]` Rust microkernel (`crates/tigos-kernel`) managing memory, `VBAR_EL1` exception traps, timers, PSCI power control, capability tables, and IPC endpoints.
2. **Universal Hardware Interface (UHI):** Capability-gated `UhiRegistry` discovering core platform devices and QEMU `virt` VirtIO MMIO devices, evolving into isolated userspace Driver Execution Environments (DDE).
3. **Cross-Platform Application Execution (`TigRuntime`):** Portable WebAssembly (Component Model / WASI) execution alongside sandboxed compatibility layers for legacy Linux/Windows apps during transition.
4. **Native Intelligence & Reasoning (`Tig Intelligence`):** Local NPU/GPU inference and semantic context service bounded strictly by `Rights::AI_INVOKE` capabilities.
5. **Distributed Computing Engine (`Tig Connect`):** Location-transparent IPC (`IpcRouter`) designed to tunnel capabilities across peer devices over QUIC + Noise.
6. **Continuous Personal Workspace (`WorkspaceStore`):** Versioned, object-oriented persistent workspace retaining revision history across reboots and synced devices.
7. **Unified Security & Permission Architecture (`CapTable`):** Pure object-capability security (`no root`) with monotonic attenuation and cascading revocation.
8. **Adaptive Human Interaction (`Tig Design`):** Framebuffer telemetry + interactive shell evolving into a GPU-accelerated retained-mode semantic compositor.
9. **Open Developer Ecosystem (`Tig Studio`):** Shared `#![no_std]` ABI (`tigos-abi`), macOS QEMU simulator (`scripts/run-sim.sh`), MIT license, and upcoming `tigos-sdk`.
