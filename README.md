# tigOS

**A new operating system. A universal computing architecture.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Standard: UCA](https://img.shields.io/badge/Standard-UCA%20Open%20Architecture-58a6ff.svg)](docs/UCA_SPECIFICATION.md)
[![Kernel: TigKernel](https://img.shields.io/badge/Kernel-TigKernel%20(Rust%20no__std)-orange.svg)](docs/TIGKERNEL_SPEC.md)
[![Arch](https://img.shields.io/badge/Targets-x86--64%20%7C%20ARM64%20%7C%20RISC--V-39c5bb.svg)](docs/ARCHITECTURE.md)
[![Status](https://img.shields.io/badge/Stage-TigKernel%200.0.2%20Simulator-3fb950.svg)](docs/ROADMAP.md)

**tigOS** will be the independent, AI-native operating system built upon **Universal Computing Architecture (UCA)** and powered by **TigKernel**, an original capability-based microkernel in Rust.

It does not depend on Linux, Unix, Windows NT, XNU, or Android.

*Not Linux. Not Windows. Not macOS.*

---

## Official Project Definition

**tigOS — Computing without boundaries.**

tigOS is a proposed independent, AI-native operating system built from first principles upon **Universal Computing Architecture (UCA)**.

Designed to transcend the limitations of conventional operating systems, tigOS aims to unify applications, hardware, intelligence, and human interaction within a continuous computing environment.

Its mission is not simply to replace existing operating systems, but to redefine the relationship between humanity and computing.

*One architecture. Any compatible device. A universal computing experience.*

---

## System Foundation & Brand Architecture

> **UCA defines the architecture. TigKernel powers the system. tigOS delivers the computing experience.**
>
> *UCA is the architecture. tigOS is the operating system.* This distinction allows other manufacturers and developers to adopt UCA without necessarily adopting tigOS.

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

### TigKernel Core Responsibilities

**TigKernel** stays small and handles strictly essential operations, while drivers, filesystems, networking, graphics, and AI run in isolated user space:

- **Memory management** & virtual address spaces
- **Process & thread scheduling**
- **Interrupt handling** & hardware primitives
- **Capability enforcement** (zero-trust access control)
- **Interprocess communication (IPC)** & resource allocation

### Identity & Compatibility (`TigBridge`)

| Operating System | Kernel Foundation |
| :--- | :--- |
| Windows | Windows NT |
| macOS | XNU |
| Ubuntu | Linux |
| Android | Linux |
| Fuchsia | Zircon |
| **tigOS** | **TigKernel** |

Optional compatibility environments under **TigBridge** (`TigBridge NT`, `TigBridge Darwin`, `TigBridge Linux`, `TigBridge Android`, `TigBridge Web`, alongside `Tig Native`) allow existing applications to run via translation or virtualization without forming the foundation of tigOS. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for details.

---

## User Interface Concept (`Tig Design`)

**tigOS** combines the visual refinement of macOS, the productivity and window management of Windows, and the flexibility of Linux—feeling familiar from the first interaction rather than like an experimental AI interface.

![tigOS Desktop Concept (Dark Graphite)](docs/assets/tigos-desktop-concept.png)

- **Six Primary Interfaces:** `01. Desktop` · `02. Tig Files` · `03. Tig Launcher` · `04. Tig Settings` · `05. Tig Intelligence` · `06. Tig Spaces`
- **Two Ways to Interact:** **Classic Workspace** (desktop, windows, files, keyboard/mouse) + **Intelligent Workspace** (unobtrusive, capability-scoped contextual assistance).
- **Interactive Desktop Simulation:** Open [docs/simulation/index.html](docs/simulation/index.html) in a browser to try the dock, **Tig Files**, **Tig Launcher**, **Tig Settings** (Light / Dark / Automatic themes), **Tig Intelligence** drawer, and **Tig Spaces** window snapping.
- **Full UI Spec & Light Mode Preview:** See [docs/TIG_DESIGN_SYSTEM.md](docs/TIG_DESIGN_SYSTEM.md) and [docs/assets/tigos-desktop-light.png](docs/assets/tigos-desktop-light.png).

---

## Foundational Documentation

| Document | Purpose | Link |
| :--- | :--- | :--- |
| **UCA Manifesto** | Founding philosophy | [docs/UCA_MANIFESTO.md](docs/UCA_MANIFESTO.md) |
| **UCA White Paper** | Scientific vision | [docs/UCA_WHITEPAPER.md](docs/UCA_WHITEPAPER.md) |
| **UCA Specification** | Open architectural standard | [docs/UCA_SPECIFICATION.md](docs/UCA_SPECIFICATION.md) |
| **tigOS Manifesto** | Operating system philosophy | [docs/TIGOS_MANIFESTO.md](docs/TIGOS_MANIFESTO.md) |
| **tigOS Architecture** | Technical system design | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| **TigKernel Specification** | Independent kernel architecture | [docs/TIGKERNEL_SPEC.md](docs/TIGKERNEL_SPEC.md) |
| **Tig Design System** | Visual identity and interaction | [docs/TIG_DESIGN_SYSTEM.md](docs/TIG_DESIGN_SYSTEM.md) |
| **tigOS Roadmap** | Engineering and development | [docs/ROADMAP.md](docs/ROADMAP.md) |

---

## Development Milestones

1. **TigKernel 0.0.1** — Boot an original Rust kernel inside QEMU *(Completed on ARM64 UEFI)*
2. **TigKernel 0.0.2** — Physical and virtual memory management *(Completed on ARM64: 4K frame allocator, TTBR0/TTBR1 MMU, W^X, AddressSpace)*
3. **TigKernel 0.0.3** — Process scheduling and interrupts
4. **TigKernel 0.0.4** — IPC, capabilities, and user-space isolation *(In-kernel oCap & IPC active; EL0 next)*
5. **tigOS 0.1** — First independent native application
6. **tigOS 0.2** — Storage, networking (`TCP/IP` & `QUIC`), and isolated hardware drivers
7. **tigOS 0.3** — Graphical environment (**Tig Experience** + Vulkan-compatible stack)
8. **tigOS 0.4** — Native intelligence services (**Tig Intelligence**)
9. **tigOS 0.5** — Legacy application compatibility (**TigBridge**)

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

# Launch tigOS with the macOS graphical simulator window (Cocoa) + serial shell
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

To run the automated headless QEMU regression suite (enforces `-D warnings`):

```bash
./scripts/test-sim.sh
```

---

## Interactive Shell Reference

Once booted to the `tigos>` prompt, both the serial terminal and the **Tig Design** graphical console mirror all input and output:

| Command | Description |
| :--- | :--- |
| `help` | List all available simulator shell commands |
| `sysinfo` | Show CPU exception level (`EL1`), timer frequency, uptime, usable RAM, heap, and display info |
| `mem` | Display 4 KiB frame allocator stats, heap usage, and live `TTBR0/TTBR1/TCR/MAIR/SCTLR` registers |
| `vm-test` | Run live frame double-free, `TTBR1` `AT S1E1R`, `W^X`, canonical VA, cap-checked map, and `AddressSpace` tests |
| `uhi` | List discovered UHI platform and VirtIO MMIO devices with assigned capability IDs |
| `caps` | Inspect `CapTable` entries and run a live attenuation, escalation-denial, and cascade-revocation check |
| `ipc-test` | Run a live capability-gated IPC send/receive test (delegation checks & endpoint cleanup) |
| `workspace list` | List all objects and revision counts in the continuous workspace |
| `workspace put <key> <value>` | Store a new versioned revision under `<key>` |
| `workspace get <key>` | Retrieve the latest revision and timestamp for `<key>` |
| `workspace history <key>` | List all stored revisions and timestamps for `<key>` |
| `pillars` | Display live status of all 9 tigOS platform pillars |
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
├── docs/                       # TigKernel Technical Spec, UCA specs, Design & Roadmap
├── scripts/
│   └── run-sim.sh              # Builds UEFI image & launches macOS QEMU simulator
└── crates/
    ├── tigos-abi/              # Shared #![no_std] UCA v0.1 BootInfo, CapId/Rights, IPC & UHI types
    ├── tigos-boot-uefi/        # Tig Boot: UEFI loader (GOP framebuffer, memory map, ExitBootServices)
    └── tigos-kernel/           # TigKernel 0.0.1 prototype: AArch64, MM, oCap, IPC, UHI, UI & Shell
```

---

## Contributing & License

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a pull request.

tigOS and the UCA specifications are open-source under the [MIT License](LICENSE).

> **Note:** The component names and taglines (`tigOS`, `UCA`, `TigKernel`, `TigRuntime`, `Tig Intelligence`, `Tig Connect`, `Tig Studio`, `Tig Design`, `TigBridge`, `Tig Experience`, `Tig HAL`, `Tig Boot`) are initial proposals. Availability of the tigOS name, trademarks, and domains has not yet been verified.
