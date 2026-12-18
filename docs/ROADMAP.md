# TigOS Roadmap

**Engineering & Development Path from macOS Simulator to Independent Desktop OS**

---

## Phase 1 — Foundations & macOS Simulator *(Current)*
- [x] Establish **TigOS** & **UCA** open-source workspace (`MIT` license, `tigos-abi`, `tigos-boot-uefi`, `tigos-kernel`).
- [x] Boot `aarch64-unknown-uefi` in QEMU `virt` on macOS (`./scripts/run-sim.sh` and `--headless`).
- [x] Install EL1 `VBAR_EL1` vectors, free-list `#[global_allocator]`, ARM timer, and PSCI power management.
- [x] Implement `CapTable` (mint, check, attenuated `derive`, cascading `revoke`), `IpcRouter`, `UhiRegistry` (including VirtIO MMIO probing), and versioned `WorkspaceStore`.
- [x] Render **Tig Design** Phase 1 graphical telemetry dashboard + interactive `tigos>` shell.

## Phase 2 — Address Space Isolation & Userspace Bring-Up (`TigKernel`)
- [ ] Enable AArch64 MMU (`TTBR0_EL1`/`TTBR1_EL1`) with per-task virtual address spaces.
- [ ] Transition `init` root task to `EL0` and define the capability-based `svc` syscall ABI.
- [ ] Implement preemptive timer-tick scheduling and multi-core SMP bring-up.

## Phase 3 — Userspace Drivers & Persistence (`UHI` + Storage + Net)
- [ ] Move VirtIO drivers (`virtio-blk`, `virtio-net`, `virtio-gpu`, `virtio-input`) into isolated userspace servers behind UHI capabilities.
- [ ] Back `WorkspaceStore` with persistent block storage and content-addressed snapshots.
- [ ] Bring up userspace TCP/IP/QUIC networking (`smoltcp`).

## Phase 4 — Portable Apps & Compositor (`TigRuntime` + `Tig Design`)
- [ ] Embed a sandboxed WebAssembly (`Wasm` Component Model / WASI) runtime (**TigRuntime**) mapping WASI capabilities directly to `CapId` handles.
- [ ] Build the GPU-accelerated **Tig Design** compositor, window/workspace manager, and input pipeline.
- [ ] Launch **Tig Studio** (`tigos-sdk` CLI and WIT interface definitions).

## Phase 5 — Native Intelligence & Distributed Mesh (`Tig Intelligence` + `Tig Connect`)
- [ ] Add **Tig Connect**: location-transparent IPC across peer devices over encrypted QUIC + Noise with CRDT workspace sync.
- [ ] Add **Tig Intelligence**: capability-scoped (`Rights::AI_INVOKE`) local NPU/GPU inference & semantic context service.

## Phase 6 — Bare-Metal Daily-Driver Hardware (`x86_64` + ARM64 PCs)
- [ ] Port `TigKernel` HAL to `x86_64` UEFI hardware (ACPI, APIC, PCIe, NVMe, xHCI USB, Wi-Fi/GPU via native drivers or sandboxed Driver Execution Environment).
- [ ] Add modern web engine + sandboxed Linux/Windows compatibility layers so users can replace Windows or macOS seamlessly.
- [ ] Deliver live USB installer, atomic A/B updates with rollback, and TPM/passkey full-disk encryption.
