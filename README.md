# TigOS

**A new operating system. A universal computing architecture.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Standard: UCA](https://img.shields.io/badge/Standard-UCA%20Open%20Architecture-58a6ff.svg)](docs/UCA_SPECIFICATION.md)
[![Rust](https://img.shields.io/badge/Rust-no__std-orange.svg)](https://www.rust-lang.org/)
[![Arch](https://img.shields.io/badge/Arch-AArch64%20UEFI-39c5bb.svg)](crates/tigos-boot-uefi/src/main.rs)
[![Status](https://img.shields.io/badge/Stage-Phase%201%20Simulator-3fb950.svg)](docs/ROADMAP.md)

**TigOS** will be the independent, AI-native operating system built upon **Universal Computing Architecture (UCA)**.

*Not Linux. Not Windows. Not macOS.*

---

## Official Project Definition

**TigOS — Computing without boundaries.**

TigOS is a proposed independent, AI-native operating system built from first principles upon **Universal Computing Architecture (UCA)**.

Designed to transcend the limitations of conventional operating systems, TigOS aims to unify applications, hardware, intelligence, and human interaction within a continuous computing environment.

Its mission is not simply to replace existing operating systems, but to redefine the relationship between humanity and computing.

*One architecture. Any compatible device. A universal computing experience.*

---

## Brand and Architecture

> **UCA is the architecture. TigOS is the operating system.**
>
> This distinction allows other manufacturers and developers to adopt UCA without necessarily adopting TigOS.

| Component | Role | Phase 1 Status |
| :--- | :--- | :--- |
| **UCA** | Universal Computing Architecture · Open standard | **Active** — [UCA Specification](docs/UCA_SPECIFICATION.md) & [`tigos-abi`](crates/tigos-abi/src/lib.rs) |
| **TigOS** | Independent operating system | **Active** — Phase 1 simulator bootable on macOS |
| **TigKernel** | Original system kernel (`#![no_std]` Rust microkernel) | **Active** — `aarch64` EL1, `VBAR_EL1`, heap, oCap, IPC, UHI |
| **TigRuntime** | Universal application execution (Wasm/WASI + compat) | **Planned (Phase 4)** — Capability-sandboxed portable apps |
| **Tig Intelligence** | Native AI architecture & local reasoning layer | **Planned (Phase 5)** — Capability-gated (`AI_INVOKE`) inference |
| **Tig Connect** | Distributed computing engine | **Foundation** — Capability-gated `IpcRouter` -> QUIC mesh |
| **Tig Studio** | Developer tools and SDK | **Active (Phase 1)** — `tigos-abi`, Cargo workspace, [`run-sim.sh`](scripts/run-sim.sh) |
| **Tig Design** | Universal design system & adaptive interaction | **Active (Phase 1)** — `ramfb` dark telemetry UI + serial shell |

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

---

## Foundational Documentation

| Document | Purpose | Link |
| :--- | :--- | :--- |
| **UCA Manifesto** | Founding philosophy | [docs/UCA_MANIFESTO.md](docs/UCA_MANIFESTO.md) |
| **UCA White Paper** | Scientific vision | [docs/UCA_WHITEPAPER.md](docs/UCA_WHITEPAPER.md) |
| **UCA Specification** | Open architectural standard | [docs/UCA_SPECIFICATION.md](docs/UCA_SPECIFICATION.md) |
| **TigOS Manifesto** | Operating system philosophy | [docs/TIGOS_MANIFESTO.md](docs/TIGOS_MANIFESTO.md) |
| **TigOS Architecture** | Technical system design | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| **TigKernel Specification** | Independent kernel architecture | [docs/TIGKERNEL_SPEC.md](docs/TIGKERNEL_SPEC.md) |
| **Tig Design System** | Visual identity and interaction | [docs/TIG_DESIGN_SYSTEM.md](docs/TIG_DESIGN_SYSTEM.md) |
| **TigOS Roadmap** | Engineering and development | [docs/ROADMAP.md](docs/ROADMAP.md) |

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

To compile the UEFI bootloader + `TigKernel` image directly:

```bash
cargo build --release --target aarch64-unknown-uefi -p tigos-boot-uefi
```

---

## Interactive Shell Reference

Once booted to the `tigos>` prompt, both the serial terminal and the **Tig Design** graphical console mirror all input and output:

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
├── docs/                       # UCA & TigOS foundational specification suite
├── scripts/
│   └── run-sim.sh              # Builds UEFI image & launches macOS QEMU simulator
└── crates/
    ├── tigos-abi/              # Shared #![no_std] UCA v0.1 BootInfo, CapId/Rights, IPC & UHI types
    ├── tigos-boot-uefi/        # UEFI loader (GOP framebuffer, memory map, ExitBootServices)
    └── tigos-kernel/           # TigKernel: AArch64 microkernel, UHI, oCap, IPC, Workspace & UI
```

---

## Contributing & License

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a pull request.

TigOS and the UCA documentation are open-source under the [MIT License](LICENSE).

> **Note:** The component names and taglines (`TigOS`, `UCA`, `TigKernel`, `TigRuntime`, `Tig Intelligence`, `Tig Connect`, `Tig Studio`, `Tig Design`) are initial proposals. Availability of the TigOS name, trademarks, and domains has not yet been verified.
