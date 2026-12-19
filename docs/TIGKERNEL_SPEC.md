# TigKernel Technical Specification

The foundation of **tigOS** is an original microkernel called **TigKernel**, built from scratch and governed by the **Universal Computing Architecture (UCA)** specification.

It does not depend on Linux, Unix, Windows NT, XNU, or Android.

> **UCA defines the architecture. TigKernel powers the system. tigOS delivers the computing experience.**

---

## 1. tigOS System Foundation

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

---

## 2. Why an Original Microkernel?

There are three major kernel architectures to consider:

| Architecture | Examples | Layout | Key Property |
| :--- | :--- | :--- | :--- |
| **Monolithic** | Linux | Applications -> Drivers, Filesystem, Networking inside Kernel | Most core services operate in kernel space |
| **Hybrid** | Windows / macOS | Applications -> Services, Drivers, System services -> Kernel | Combines multiple kernel design approaches |
| **Microkernel** | **tigOS (TigKernel)** | Applications, Drivers, Filesystem, Networking in isolated user space -> **TigKernel** | Most services operate in isolated user space |

A microkernel is particularly suitable for tigOS because it allows individual system components to be isolated, replaced, updated, and developed independently. A failed audio driver, for example, can be restarted without crashing the entire operating system.

---

## 3. The Technical Foundation

| Component | Proposed Foundation |
| :--- | :--- |
| **Kernel** | TigKernel, original microkernel |
| **Primary language** | Rust (`#![no_std]`) |
| **Low-level instructions** | Assembly |
| **Kernel architecture** | Capability-based microkernel |
| **Processor architectures** | x86-64, ARM64, RISC-V |
| **Boot** | UEFI initially |
| **Memory management** | Virtual memory and isolated address spaces |
| **Process communication** | Capability-based IPC |
| **Drivers** | Isolated user-space drivers |
| **Graphics** | Vulkan-compatible graphics stack |
| **Native application runtime** | WebAssembly and native binaries |
| **Executable format** | ELF initially |
| **Application packaging** | `.tig` proposed format |
| **Security** | Zero-trust principles and capability-based access |
| **AI** | Independent cognitive system services |
| **Virtualization** | Native hypervisor support as a future milestone |
| **Filesystem** | Independent filesystem research |
| **Networking** | Standard TCP/IP and QUIC |

Using open standards such as ELF, UEFI, and WebAssembly does not make tigOS a Linux derivative. These technologies can be implemented independently.

---

## 4. TigKernel Responsibilities

The kernel itself remains small and responsible strictly for essential operations:

1. **Memory management**
2. **Process scheduling**
3. **Thread management**
4. **Interrupt handling**
5. **Capability enforcement**
6. **Interprocess communication (IPC)**
7. **Resource allocation**
8. **Hardware primitives**

Everything else—including drivers, filesystems, networking, graphics compositors, and artificial intelligence—operates outside the kernel in isolated user space.

---

## 5. Target Source Code Structure

As tigOS grows from the Phase 1 simulator prototype into the complete platform, the repository scales toward the following full source layout:

```text
TigOS/
├── kernel/
│   ├── arch/
│   │   ├── x86_64/
│   │   ├── aarch64/
│   │   └── riscv64/
│   ├── memory/
│   ├── scheduler/
│   ├── process/
│   ├── ipc/
│   ├── interrupts/
│   └── capabilities/
├── boot/
├── hal/
├── drivers/
├── services/
├── filesystem/
├── networking/
├── graphics/
├── runtime/
├── bridge/
├── intelligence/
├── security/
├── desktop/
├── sdk/
├── applications/
├── tests/
├── tools/
└── specifications/
```

### Mapping to Current Phase 1 Simulator Workspace (`crates/`)

| Target Directory | Current Phase 1 Implementation |
| :--- | :--- |
| `boot/` | [`crates/tigos-boot-uefi`](../crates/tigos-boot-uefi/src/main.rs) |
| `kernel/arch/aarch64/` & `interrupts/` | [`crates/tigos-kernel/src/arch/aarch64/`](../crates/tigos-kernel/src/arch/aarch64/mod.rs) |
| `kernel/memory/` | [`crates/tigos-kernel/src/mm/mod.rs`](../crates/tigos-kernel/src/mm/mod.rs) |
| `kernel/capabilities/` | [`crates/tigos-kernel/src/cap/mod.rs`](../crates/tigos-kernel/src/cap/mod.rs) |
| `kernel/ipc/` | [`crates/tigos-kernel/src/ipc/mod.rs`](../crates/tigos-kernel/src/ipc/mod.rs) |
| `hal/` | [`crates/tigos-kernel/src/uhi/mod.rs`](../crates/tigos-kernel/src/uhi/mod.rs) |
| `specifications/` | [`docs/`](../docs/UCA_SPECIFICATION.md) & [`crates/tigos-abi`](../crates/tigos-abi/src/lib.rs) |

---

## 6. Current Simulator Implementation (`TigKernel 0.0.2` Active)

The current working prototype in [`crates/tigos-kernel`](../crates/tigos-kernel/src/lib.rs) boots in QEMU `virt` (`ARM64` UEFI) via [`scripts/run-sim.sh`](../scripts/run-sim.sh):

- **Boot Handoff (`tigos-boot-uefi`):** Locates UEFI GOP (`ramfb`), records image bounds, captures the UEFI memory map, calls `ExitBootServices`, and invokes `tigos_kernel::kernel_main(boot_info)`.
- **AArch64 Hardware Primitives:** PL011 UART0 (`0x0900_0000`), 2048-byte-aligned EL1 `VBAR_EL1` exception vectors (`16` entries, `.balign 128`), `CNTPCT_EL0`/`CNTFRQ_EL0` timer, and PSCI `SYSTEM_OFF` / `SYSTEM_RESET`.
- **Memory Manager (`mm`, `frame`, `mmu`):** Coalescing free-list `#[global_allocator]`, 4 KiB physical bitmap frame allocator (`crates/tigos-kernel/src/mm/frame.rs`), and kernel-owned AArch64 4-level page tables (`TTBR0_EL1` identity map + `TTBR1_EL1` higher-half direct map at `0xFFFF_8000_0000_0000`) with `W^X` enforcement, `Normal NC` framebuffer mapping, L2->L3 block splitting, isolated `AddressSpace` with 16-bit ASIDs, and `AT S1E1R` hardware translation checks (`mem` and `vm-test`).
- **Capability Engine (`CapTable`):** `mint`, `check`, monotonic attenuated `derive`, and cascading `revoke`.
- **IPC Router (`IpcRouter`):** Capability-gated message passing (`IPC_SEND` / `IPC_RECV`) with delegated capability validation.
- **UHI Probe (`UhiRegistry`):** Registers platform console/display/timer and probes VirtIO MMIO slots (`0x0a00_0000`–`0x0a00_3e00`).

See [ROADMAP.md](ROADMAP.md) for the milestone progression from `TigKernel 0.0.1` through `tigOS 0.5`.
