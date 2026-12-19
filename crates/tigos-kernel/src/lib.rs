#![no_std]

extern crate alloc;

pub mod arch;
pub mod cap;
pub mod ipc;
pub mod mm;
pub mod shell;
pub mod sync;
pub mod uhi;
pub mod ui;
pub mod workspace;

use core::panic::PanicInfo;

use tigos_abi::{BootInfo, ObjectKind, Rights};

use crate::arch::aarch64::{exceptions, power, timer, uart};
use crate::cap::CAPS;
use crate::shell::ShellContext;
use crate::ui::framebuffer;
use crate::workspace::WORKSPACE;

/// Entry point called by `tigos-boot-uefi` after `ExitBootServices`.
pub fn kernel_main(boot_info: BootInfo) -> ! {
    uart::write_serial_only("\r\n[BOOT] tigOS / TigKernel 0.0.2 (AArch64) starting...\r\n");

    // 1. Install EL1 exception vector table
    exceptions::init();

    // 2. Initialize kernel heap, 4 KiB frame allocator, and AArch64 MMU (TTBR0/TTBR1)
    mm::init(&boot_info);
    let mem = mm::stats();
    let frames = mm::frame::stats();
    let mmu_regs = mm::mmu::regs();

    // 3. Initialize framebuffer UI (falls back cleanly to serial-only if unavailable)
    let fb_available = boot_info.framebuffer.is_available();
    framebuffer::init(boot_info.framebuffer);

    kprintln!("====================================================");
    kprintln!("  tigOS | TigKernel 0.0.2 - Capability Microkernel");
    kprintln!("====================================================");
    kprintln!("[OK] Exception vectors installed (EL{})", exceptions::current_el());
    kprintln!(
        "[OK] Memory manager ready: {} MiB usable, {} KiB heap @ {:#x}",
        mem.total_usable_ram / (1024 * 1024),
        mem.heap_capacity / 1024,
        mem.heap_base
    );
    kprintln!(
        "[OK] Frame allocator: {} free / {} total 4K frames ({} reserved)",
        frames.free_frames,
        frames.total_frames,
        frames.reserved_frames
    );
    kprintln!(
        "[OK] MMU active (4K L0-L3): TTBR0={:#x} TTBR1={:#x}",
        mmu_regs.ttbr0_el1,
        mmu_regs.ttbr1_el1
    );

    if fb_available {
        kprintln!(
            "[OK] Framebuffer active: {}x{} stride={} fmt={:?} base={:#x}",
            boot_info.framebuffer.width,
            boot_info.framebuffer.height,
            boot_info.framebuffer.stride,
            boot_info.framebuffer.format,
            boot_info.framebuffer.base
        );
    } else {
        kprintln!("[WARN] No GOP framebuffer detected; running serial-only.");
    }

    // 4. Discover UHI devices & VirtIO MMIO hardware
    uhi::discover(&boot_info);
    kprintln!(
        "[OK] UHI discovery complete: {} device(s) registered",
        uhi::UHI.count()
    );

    // 5. Mint initial root workspace capability & seed initial state
    let workspace_cap = CAPS.mint(
        ObjectKind::Workspace,
        1,
        Rights::READ
            .union(Rights::WRITE)
            .union(Rights::WORKSPACE_RW)
            .union(Rights::GRANT)
            .union(Rights::REVOKE),
    );
    let _ = WORKSPACE.put(workspace_cap, "system.version", "TigKernel 0.0.2 / tigOS");
    let _ = WORKSPACE.put(workspace_cap, "system.target", "aarch64-qemu-virt");
    kprintln!(
        "[OK] Continuous workspace initialized (Cap {}, {} ms)",
        workspace_cap.0,
        timer::uptime_ms()
    );

    // 6. Enter interactive shell
    shell::run(ShellContext {
        workspace_cap,
        fb_width: boot_info.framebuffer.width,
        fb_height: boot_info.framebuffer.height,
        fb_available,
    })
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    uart::emergency_write_fmt(format_args!("\n[PANIC] {}\n", info));
    power::halt_forever()
}
