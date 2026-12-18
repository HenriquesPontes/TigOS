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
    uart::write_serial_only("\r\n[BOOT] tigOS Kernel v0.1 (AArch64) starting...\r\n");

    // 1. Install EL1 exception vector table
    exceptions::init();

    // 2. Initialize kernel heap from UEFI memory map
    mm::init(&boot_info);
    let mem = mm::stats();

    // 3. Initialize framebuffer UI (falls back cleanly to serial-only if unavailable)
    let fb_available = boot_info.framebuffer.is_available();
    framebuffer::init(boot_info.framebuffer);

    kprintln!("====================================================");
    kprintln!("  tigOS v0.1 - Independent Capability Microkernel");
    kprintln!("====================================================");
    kprintln!("[OK] Exception vectors installed (EL{})", exceptions::current_el());
    kprintln!(
        "[OK] Memory manager ready: {} MiB usable, {} KiB heap @ {:#x}",
        mem.total_usable_ram / (1024 * 1024),
        mem.heap_capacity / 1024,
        mem.heap_base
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
    let _ = WORKSPACE.put(workspace_cap, "system.version", "tigOS 0.1.0-sim");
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
    kprintln!("\n[PANIC] {}", info);
    power::halt_forever()
}
