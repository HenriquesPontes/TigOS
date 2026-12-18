# TigOS Architecture Specification

TigOS is conceived as an independent computing platform designed to eventually replace traditional desktop operating systems (Windows / macOS) while running first in a fast macOS QEMU simulator (`aarch64` UEFI) and later on bare-metal UEFI hardware.

## The 9 Pillars

1. **Original Operating System Kernel (`tigos-kernel`)**
   - `#![no_std]` Rust microkernel targeting `aarch64` (with portable HAL separation for future `x86_64` bare-metal PCs).
   - Minimal trusted computing base: physical/virtual memory management, exception/trap handling (`VBAR_EL1`), timer/PSCI power control, object-capability tables, and IPC endpoints.

2. **Universal Hardware Interface (UHI)**
   - Capability-gated hardware abstraction (`UhiRegistry`) decoupling kernel/services from concrete bus implementations.
   - Phase 1 discovers core platform devices (PL011 UART console, GOP/ramfb display, ARM Generic Timer) and probes VirtIO MMIO slots (`0x0a00_0000`–`0x0a00_3e00`) in QEMU.
   - Future phases move drivers into isolated userspace Driver Execution Environments (DDE) for real NVMe, PCIe, USB, Wi-Fi, and GPU hardware.

3. **Cross-Platform Application Execution Environment**
   - Native portable apps target **WebAssembly (Wasm + Component Model / WASI)** running inside capability-confined sandboxes, alongside a web engine and sandboxed compatibility layers for legacy Linux/Windows apps during transition.

4. **Native Intelligence & Reasoning Layer**
   - A privileged userspace inference & semantic context service that schedules local NPU/GPU compute and operates strictly within user-granted, revocable capability tokens (`AI_INVOKE`).

5. **Distributed Computing Engine**
   - Location-transparent IPC (`IpcRouter`) designed to extend cleanly over encrypted QUIC + Noise tunnels, allowing capability delegation and compute/storage offloading across peer devices.

6. **Continuous Personal Workspace (`WorkspaceStore`)**
   - Versioned, object-oriented persistent workspace where user state, tasks, and documents retain revision history across reboots and sync across devices.

7. **Unified Security & Permission Architecture (`CapTable`)**
   - Pure Object-Capability (oCap) model with zero ambient authority (`no root`).
   - Every kernel object, device, workspace key, IPC endpoint, and AI action requires an explicit `CapId` with attenuatable `Rights` (`GRANT`, `REVOKE`, `READ`, `WRITE`, etc.) and cascading revocation.

8. **Adaptive Human Interaction System**
   - Framebuffer-backed UI shell (`tigos-kernel::ui`) rendering telemetry + real-time console output over `ramfb` / GOP, evolving into a GPU-accelerated retained-mode compositor with multimodal pointer, keyboard, touch, and intent-based interaction.

9. **Open Developer Ecosystem**
   - Shared `#![no_std]` ABI (`tigos-abi`), reproducible QEMU simulator tooling (`scripts/run-sim.sh`), and upcoming `tigos-sdk` / WIT interface definitions for cross-platform development on macOS, Linux, and Windows.

## Simulator-to-Hardware Roadmap

- **Phase 1 (Current):** `aarch64` UEFI bootloader (`tigos-boot-uefi`) -> original Rust microkernel (`tigos-kernel`) -> PL011 UART interactive shell + `ramfb` graphical Cocoa simulator window, live `CapTable` attenuation/revocation, `IpcRouter`, VirtIO MMIO UHI discovery, and versioned `WorkspaceStore`.
- **Phase 2:** Full MMU page-table isolation, EL0 userspace `init` task, synchronous/async syscall ABI.
- **Phase 3:** Userspace VirtIO drivers (`blk`, `net`, `gpu`, `input`), persistent block storage, and `smoltcp` networking.
- **Phase 4:** Embedded Wasm/WASI runtime + GPU-accelerated desktop compositor.
- **Phase 5–6:** Distributed QUIC IPC, local NPU/GPU inference service, `x86_64` bare-metal UEFI & laptop hardware drivers.
