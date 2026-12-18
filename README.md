# TigOS

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-no__std-orange.svg)](https://www.rust-lang.org/)
[![Arch](https://img.shields.io/badge/Arch-AArch64%20UEFI-39c5bb.svg)](crates/tigos-boot-uefi/src/main.rs)
[![Status](https://img.shields.io/badge/Stage-Phase%201%20Simulator-3fb950.svg)](docs/ARCHITECTURE.md)

**TigOS** is an independent, open-source operating system built from scratch in `#![no_std]` Rust around an object-capability microkernel, Universal Hardware Interface (UHI), and continuous personal workspace—designed to run first in a fast macOS QEMU simulator and evolve into a daily-driver desktop computing platform.

---

## Vision & 9-Pillar Architecture

TigOS is conceived as a unified platform where every subsystem shares one capability security model and clean ABI boundary:

```text
┌───────────────────────────────────────────────────────────────────────┐
│  Adaptive Human Interaction System (Framebuffer UI & Shell -> GPU)    │
├───────────────────┬─────────────────────┬─────────────────────────────┤
│ Cross-Platform    │ Native Intelligence │ Continuous Personal         │
│ Apps (Wasm/WASI)  │ & Reasoning Layer   │ Workspace (Versioned Store) │
├───────────────────┴─────────────────────┴─────────────────────────────┤
│  Distributed Computing Engine (Capability-Gated IPC -> QUIC Mesh)     │
├───────────────────────────────────────────────────────────────────────┤
│  Unified Security & Permission Architecture (Object-Capabilities)     │
├───────────────────────────────────────────────────────────────────────┤
│  Universal Hardware Interface (UHI Registry + VirtIO MMIO / DDE)      │
├───────────────────────────────────────────────────────────────────────┤
│  Original TigOS Microkernel (no_std Rust: EL1, VBAR, MM, Caps, IPC)   │
└───────────────────────────────────────────────────────────────────────┘
```

| # | Pillar | Current Status | Implementation |
| :- | :--- | :--- | :--- |
| 1 | **Original OS Kernel** | **Active** | `#![no_std]` Rust `aarch64` microkernel, `VBAR_EL1` exception vectors, free-list heap, PSCI power control |
| 2 | **Universal Hardware Interface (UHI)** | **Active** | Capability-gated `UhiRegistry` + QEMU `virt` VirtIO MMIO probe (`0x0a00_0000`–`0x0a00_3e00`) |
| 3 | **Unified Security & Permissions** | **Active** | Zero-ambient-authority `CapTable` with attenuated `derive` and cascading `revoke` |
| 4 | **Distributed Computing Engine** | **Foundation** | Capability-checked `IpcRouter` with delegated capability transfer |
| 5 | **Continuous Personal Workspace** | **Active** | Capability-gated versioned `WorkspaceStore` retaining revision history |
| 6 | **Adaptive Human Interaction** | **Active** | Dark-theme `ramfb` GOP graphical telemetry dashboard + PL011 UART interactive shell |
| 7 | **Cross-Platform App Execution** | **Planned (Phase 4)** | Embedded Wasm Component Model / WASI sandboxed app runtime |
| 8 | **Native Intelligence & Reasoning** | **Planned (Phase 5)** | Capability-scoped local NPU/GPU inference & semantic context service |
| 9 | **Open Developer Ecosystem** | **Active** | Shared [`tigos-abi`](crates/tigos-abi/src/lib.rs), reproducible [`run-sim.sh`](scripts/run-sim.sh), MIT license |

For full design details, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

## Quick Start (macOS Simulator)

### Prerequisites

- **QEMU** (with EDK2 AArch64 UEFI firmware and Cocoa display):
  ```bash
  brew install qemu
  ```
- **Rust** via `rustup` with the AArch64 UEFI target:
  ```bash
  rustup target add aarch64-unknown-uefi
  ```

### Clone & Run

```bash
git clone https://github.com/HenriquesPontes/TigOS.git
cd TigOS

# Launch TigOS with the macOS graphical simulator window (Cocoa) + serial shell
./scripts/run-sim.sh
```

For automated testing or terminal-only environments without a GUI window:

```bash
./scripts/run-sim.sh --headless
```

To compile the UEFI bootloader + kernel image directly:

```bash
cargo build --release --target aarch64-unknown-uefi -p tigos-boot-uefi
```

---

## Interactive Shell Reference

Once booted to the `tigos>` prompt, both the serial terminal and the graphical console mirror all input and output:

| Command | Description |
| :--- | :--- |
| `help` | List all available simulator shell commands |
| `sysinfo` | Show CPU exception level (`EL1`), timer frequency, uptime, usable RAM, heap, and display info |
| `uhi` | List discovered UHI platform and VirtIO MMIO devices with assigned capability IDs |
| `caps` | Inspect `CapTable` entries and run a live attenuation, escalation-denial, and cascade-revocation check |
| `ipc-test` | Run a live capability-gated IPC send/receive test (including delegated cap and unauthorized rejection) |
| `workspace list` | List all objects and revision counts in the continuous workspace |
| `workspace put <key> <value>` | Store a new versioned revision under `<key>` |
| `workspace get <key>` | Retrieve the latest revision and timestamp for `<key>` |
| `pillars` | Display live status of all 9 TigOS platform pillars |
| `clear` | Clear both the graphical console panel and serial terminal |
| `reboot` | Trigger system reset via PSCI `SYSTEM_RESET` |
| `shutdown` | Power off the VM cleanly via PSCI `SYSTEM_OFF` |

---

## Repository Structure

```text
TigOS/
├── Cargo.toml                  # Workspace manifest (panic = "abort", MIT metadata)
├── CONTRIBUTING.md             # Contributor setup & verification guide
├── LICENSE                     # MIT License
├── docs/
│   └── ARCHITECTURE.md         # 9-pillar specification & roadmap
├── scripts/
│   └── run-sim.sh              # Builds UEFI image & launches macOS QEMU simulator
└── crates/
    ├── tigos-abi/              # Shared #![no_std] BootInfo, CapId/Rights, IPC, and UHI types
    ├── tigos-boot-uefi/        # UEFI loader (GOP framebuffer, memory map, ExitBootServices)
    └── tigos-kernel/           # Original AArch64 microkernel, UHI, oCap, IPC, Workspace, UI & Shell
```

---

## Roadmap

- **Phase 1 (Current):** `aarch64` UEFI boot -> `tigos-kernel` -> PL011 UART shell + `ramfb` Cocoa UI, `CapTable`, `IpcRouter`, VirtIO MMIO UHI discovery, and `WorkspaceStore`.
- **Phase 2:** Full MMU page-table isolation, EL0 userspace `init` task, and capability-based syscall ABI.
- **Phase 3:** Userspace VirtIO drivers (`blk`, `net`, `gpu`, `input`), persistent block storage, and `smoltcp` networking.
- **Phase 4:** Sandboxed WebAssembly (Wasm/WASI) app runtime and GPU-accelerated compositor.
- **Phase 5–6:** Encrypted QUIC distributed IPC, local NPU/GPU inference service, `x86_64` bare-metal UEFI support, and desktop hardware drivers.

---

## Contributing & License

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a pull request.

TigOS is open-source software licensed under the [MIT License](LICENSE).
