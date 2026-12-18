# TigKernel Specification

**TigKernel** is the original `#![no_std]` Rust microkernel at the core of **TigOS**.

---

## 1. Design Philosophy

- **Independent Codebase:** Written from scratch in Rust without Linux, BSD, or Darwin kernel code.
- **Minimal Trusted Computing Base (TCB):** Only CPU traps, memory management, capability enforcement, IPC routing, and hardware discovery live in kernel space. Drivers, filesystems, networking, Wasm runtimes, and AI inference are architected to run as isolated userspace servers.
- **Zero Ambient Authority:** Every kernel resource is accessed exclusively via `CapId` handles validated against `CapTable`.

## 2. Boot Sequence (`tigos-boot-uefi` -> `TigKernel`)

1. UEFI firmware loads `EFI/BOOT/BOOTAA64.EFI` (`crates/tigos-boot-uefi/src/main.rs`).
2. Bootloader records `LoadedImageProtocol` bounds (`image_base`, `image_size`).
3. Bootloader queries UEFI Graphics Output Protocol (`GOP`) and selects a clean linear framebuffer (`1280x800` or `1024x768`, `Bgrx`/`Rgbx`) backed by QEMU `ramfb` or native display hardware.
4. Bootloader retrieves the UEFI memory map, merges adjacent regions of identical `MemoryKind`, and invokes `ExitBootServices`.
5. Bootloader transfers control to `tigos_kernel::kernel_main(boot_info: BootInfo) -> !`.

## 3. Subsystems Implemented (Phase 1)

### 3.1 AArch64 Hardware Abstraction (`src/arch/aarch64/`)
- **Serial Console (`uart.rs`):** PL011 UART0 MMIO driver at `0x0900_0000` with spinlock protection and `kprint!`/`kprintln!` macros mirrored to the graphical console.
- **Exceptions (`exceptions.rs`):** 2048-byte aligned EL1 vector table (`16` entries, `.balign 128`) installed into `VBAR_EL1`, logging `ESR_EL1`, `ELR_EL1`, and `FAR_EL1` diagnostics on unhandled traps.
- **Timer (`timer.rs`):** Reads `CNTPCT_EL0` and `CNTFRQ_EL0` for monotonic millisecond uptime.
- **Power (`power.rs`):** PSCI `SYSTEM_OFF` (`0x8400_0008`) and `SYSTEM_RESET` (`0x8400_0009`) via `hvc #0` with `wfe` halt fallback.

### 3.2 Memory Manager (`src/mm/mod.rs`)
- Implements a coalescing free-list `#[global_allocator]` (`KernelAllocator`).
- Dynamically selects up to `16 MiB` from the largest `MemoryKind::Usable` (`EfiConventionalMemory`) region while explicitly avoiding the active stack (`SP ± 1 MiB`), loaded EFI image, and framebuffer memory.

### 3.3 Capability Engine (`src/cap/mod.rs`)
- Global `CAPS: CapTable` supporting `mint`, `check`, `derive` (enforcing `Rights::GRANT` and strict subset attenuation `RightsEscalation`), and `revoke` (enforcing `Rights::REVOKE` and recursive cascading revocation of derived children).

### 3.4 IPC Router (`src/ipc/mod.rs`)
- Global `IPC: IpcRouter` managing `EndpointId` message queues (`MAX_QUEUE_LEN = 32`).
- Every `send` and `recv` checks `IPC_SEND` / `IPC_RECV` rights and `ObjectKind::Endpoint` identity, and validates any `delegated_cap` attached to `IpcMessage`.

### 3.5 UHI Device Discovery (`src/uhi/mod.rs`)
- Registers core platform devices (`pl011-uart0`, `uefi-gop-ramfb`, `arm-generic-timer`).
- Probes the 32 VirtIO MMIO slots (`0x0a00_0000`–`0x0a00_3e00`, stride `0x200`) for magic `0x7472_6976` and mints `ObjectKind::Device` capabilities for each active device (e.g., `virtio-rng`).

## 4. Phase 2 Kernel Roadmap

- Configure `TTBR0_EL1` / `TTBR1_EL1` 4 KiB page tables for strict kernel/user address space separation.
- Transition initial userspace `init` task to `EL0` (`eret`) with capability-invoking `svc` syscalls.
- Add preemptive timer-driven scheduling and multi-core SMP bring-up via PSCI `CPU_ON`.
