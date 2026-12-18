use core::arch::asm;

const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;
const PSCI_SYSTEM_RESET: u64 = 0x8400_0009;

/// Powers off the system via PSCI `SYSTEM_OFF` (HVC conduit on QEMU `virt`).
pub fn shutdown() -> ! {
    unsafe {
        asm!(
            "hvc #0",
            in("x0") PSCI_SYSTEM_OFF,
            options(nomem, nostack)
        );
    }
    halt_forever()
}

/// Reboots the system via PSCI `SYSTEM_RESET` (HVC conduit on QEMU `virt`).
pub fn reboot() -> ! {
    unsafe {
        asm!(
            "hvc #0",
            in("x0") PSCI_SYSTEM_RESET,
            options(nomem, nostack)
        );
    }
    halt_forever()
}

/// Halts the CPU cleanly in a low-power wait loop.
pub fn halt_forever() -> ! {
    loop {
        unsafe {
            asm!("wfe", options(nomem, nostack, preserves_flags));
        }
    }
}
