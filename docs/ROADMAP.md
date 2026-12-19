# tigOS Roadmap

**Engineering & Development Milestones (`TigKernel 0.0.1` -> `tigOS 0.5`)**

Development begins with **TigKernel** and progresses step by step toward a complete, independent operating system.

---

## Kernel Foundation Milestones

### 1. **TigKernel 0.0.1** — Boot an original Rust kernel inside QEMU *(Prototype Active)*
- [x] Boot `#![no_std]` Rust kernel via `aarch64-unknown-uefi` inside QEMU `virt` on macOS (`./scripts/run-sim.sh`).
- [x] Bring up PL011 UART0 serial console, `ramfb` graphical framebuffer dashboard, EL1 `VBAR_EL1` vectors, ARM timer, and PSCI shutdown/reboot.
- [ ] Extend minimal boot harness to `x86-64` and `riscv64` targets.

### 2. **TigKernel 0.0.2** — Physical and virtual memory management *(Completed on ARM64)*
- [x] Dynamic physical memory map parsing and coalescing free-list kernel heap (`crates/tigos-kernel/src/mm/mod.rs`).
- [x] 4 KiB physical bitmap frame allocator (`crates/tigos-kernel/src/mm/frame.rs`) with double-free and reserved-region protection.
- [x] AArch64 4-level MMU page tables (`TTBR0_EL1` / `TTBR1_EL1`, `W^X` policy, isolated `AddressSpace` with 16-bit ASIDs, `AT S1E1R` verification via `mem` and `vm-test`).
- [ ] Extend 4-level paging to `x86-64` and `riscv64` targets.

### 3. **TigKernel 0.0.3** — Process scheduling and interrupts
- [ ] Timer-driven preemptive thread & process scheduler.
- [ ] Hardware interrupt controller drivers (ARM GICv2/v3, x86 APIC, RISC-V PLIC) forwarding IRQs to user-space capabilities.
- [ ] Multi-core SMP bring-up.

### 4. **TigKernel 0.0.4** — IPC, capabilities, and user-space isolation *(Prototype In-Kernel)*
- [x] Capability engine (`CapTable`: mint, check, attenuated `derive`, cascading `revoke`) and capability-gated `IpcRouter`.
- [ ] Transition root `init` service to `EL0` / Ring 3 with capability-invoking syscall ABI (`svc` / `syscall`).
- [ ] Enforce strict user-space isolation for all non-kernel services.

---

## Operating System Milestones

### 5. **tigOS 0.1** — First independent native application (**TigRuntime**)
- [ ] Execute independent native ELF binaries and WebAssembly components in isolated user-space processes.
- [ ] Introduce `.tig` application package format and initial **Tig Studio** (`tigos-sdk`) tooling.

### 6. **tigOS 0.2** — Storage, networking, and isolated hardware drivers (**Tig System Services**)
- [ ] Move VirtIO and bare-metal drivers (`NVMe`, `USB`, `Audio`, `Net`) into restartable user-space driver servers behind **Tig HAL** (`UHI`).
- [ ] Independent filesystem research backing persistent `WorkspaceStore`.
- [ ] Standard user-space TCP/IP and QUIC networking stack + **Tig Connect** distributed IPC.

### 7. **tigOS 0.3** — Graphical environment (**Tig Experience** & **Tig Design**)
- [ ] GPU-accelerated Vulkan-compatible graphics stack and retained-mode semantic compositor.
- [ ] Window management, multi-modal input (keyboard, pointer, touch), and desktop shell.

### 8. **tigOS 0.4** — Native intelligence services (**Tig Intelligence**)
- [ ] Independent cognitive system services running strictly in user space under `Rights::AI_INVOKE`.
- [ ] Local NPU/GPU inference scheduling, semantic workspace context, and natural-language shell/agent orchestration.

### 9. **tigOS 0.5** — Legacy application compatibility (**TigBridge**)
- [ ] Introduce optional compatibility environments (`TigBridge NT`, `TigBridge Linux`, `TigBridge Web`, `TigBridge Android`, and research toward `TigBridge Darwin`).
- [ ] Add live USB installer, atomic A/B updates, and full-disk encryption for daily-driver desktop hardware.
