use core::arch::asm;

/// Reads the ARM Generic Timer frequency (`CNTFRQ_EL0`) in Hz.
pub fn frequency_hz() -> u64 {
    let freq: u64;
    unsafe {
        asm!("mrs {0}, cntfrq_el0", out(reg) freq, options(nomem, nostack, preserves_flags));
    }
    freq
}

/// Reads the physical counter (`CNTPCT_EL0`).
pub fn counter() -> u64 {
    let cnt: u64;
    unsafe {
        asm!("mrs {0}, cntpct_el0", out(reg) cnt, options(nomem, nostack, preserves_flags));
    }
    cnt
}

/// Returns system uptime in milliseconds since virtual machine counter reset.
pub fn uptime_ms() -> u64 {
    let freq = frequency_hz() as u128;
    if freq == 0 {
        return 0;
    }
    let cnt = counter() as u128;
    ((cnt * 1000) / freq) as u64
}
