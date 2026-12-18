# TigOS Architecture

**TigOS** is an independent, AI-native operating system built from first principles upon the **Universal Computing Architecture (UCA)** specification and powered by **TigKernel**.

It does not depend on Linux, Unix, Windows NT, XNU, or Android.

> **UCA defines the architecture. TigKernel powers the system. TigOS delivers the computing experience.**

---

## 1. System Foundation

```text
┌───────────────────────────────────────────────────────────────────────┐
│  Tig Experience       — Desktop · Windows · Human interaction         │
├───────────────────────────────────────────────────────────────────────┤
│  Tig Intelligence     — AI · Agents · Context · Reasoning             │
├───────────────────────────────────────────────────────────────────────┤
│  Tig Runtime          — Native and cross-platform applications        │
├───────────────────────────────────────────────────────────────────────┤
│  Tig System Services  — Networking · Filesystem · Graphics · Drivers  │
├───────────────────────────────────────────────────────────────────────┤
│  TigKernel            — Original microkernel · Rust                   │
├───────────────────────────────────────────────────────────────────────┤
│  Tig HAL              — Universal hardware abstraction layer          │
├───────────────────────────────────────────────────────────────────────┤
│  Tig Boot             — System initialization and verified boot       │
├───────────────────────────┬───────────────────────┬───────────────────┤
│          x86-64           │         ARM64         │      RISC-V       │
└───────────────────────────┴───────────────────────┴───────────────────┘
```

### Branded Platform Components

| Component | Role in UCA / TigOS | Current Status |
| :--- | :--- | :--- |
| **UCA** | Universal Computing Architecture · Open standard | **Active** — Specified in [UCA_SPECIFICATION.md](UCA_SPECIFICATION.md) & [`tigos-abi`](../crates/tigos-abi/src/lib.rs) |
| **TigBoot / Tig HAL** | System initialization, UEFI boot, and Universal Hardware Interface (`UHI`) | **Active (Phase 1)** — [`tigos-boot-uefi`](../crates/tigos-boot-uefi/src/main.rs) + `UhiRegistry` & VirtIO MMIO probe |
| **TigKernel** | Original capability-based microkernel (`#![no_std]` Rust + Assembly) | **Active (Phase 1)** — `aarch64` EL1, `VBAR_EL1`, free-list heap, oCap, IPC |
| **Tig System Services** | Isolated user-space drivers, filesystem, networking (`TCP/IP` + `QUIC`), Vulkan graphics | **Foundation** — In-kernel `WorkspaceStore` & `IpcRouter` ready to move to user space |
| **TigRuntime** | Native ELF / `.tig` & WebAssembly portable execution | **Planned (Phase 4)** — Capability-sandboxed component runtime |
| **Tig Intelligence** | Independent cognitive system services (AI, agents, context, reasoning) | **Planned (Phase 5)** — Capability-gated (`AI_INVOKE`) outside the kernel |
| **Tig Connect** | Distributed computing engine & location-transparent IPC | **Foundation** — Capability-gated `IpcRouter` -> encrypted QUIC mesh |
| **Tig Experience / Tig Design** | Desktop, windows, and adaptive human interaction system | **Active (Phase 1)** — `ramfb` GOP dark telemetry UI + PL011 UART shell |
| **Tig Studio** | Developer tools, `tigos-sdk`, and simulator tooling | **Active (Phase 1)** — `tigos-abi`, Cargo workspace, [`run-sim.sh`](../scripts/run-sim.sh) |

---

## 2. How Existing Applications Run (`TigBridge`)

To enable practical adoption without compromising the pure microkernel core, TigOS introduces **TigBridge**—an optional user-space compatibility subsystem:

| Subsystem | Purpose |
| :--- | :--- |
| **TigBridge NT** | Windows application compatibility |
| **TigBridge Darwin** | macOS application compatibility |
| **TigBridge Linux** | Linux application compatibility |
| **TigBridge Android** | Android application compatibility |
| **TigBridge Web** | Web application execution |
| **Tig Native** | Applications developed specifically for TigOS |

These environments use API translation, binary translation, virtualization, or remote execution where appropriate. They do not form the foundation of TigOS and remain optional, capability-isolated compatibility layers. Full compatibility with proprietary applications remains a major research challenge, particularly for macOS and iOS software.

---

## 3. The Identity of TigOS

| Operating System | Foundation |
| :--- | :--- |
| Windows | Windows NT |
| macOS | XNU |
| Ubuntu | Linux |
| Android | Linux |
| Fuchsia | Zircon |
| **TigOS** | **TigKernel** |

For full kernel internals and target directory layout, see [TIGKERNEL_SPEC.md](TIGKERNEL_SPEC.md).
