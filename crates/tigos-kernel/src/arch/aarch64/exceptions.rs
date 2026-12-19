use core::arch::{asm, global_asm};

use crate::arch::aarch64::uart::{emergency_write_fmt, emergency_write_str};

global_asm!(
    r#"
    .text
    .balign 2048
    .globl tigos_el1_vectors
tigos_el1_vectors:
    // Current EL with SP0
    .balign 128
    mov x0, #0
    b tigos_exc_entry
    .balign 128
    mov x0, #1
    b tigos_exc_entry
    .balign 128
    mov x0, #2
    b tigos_exc_entry
    .balign 128
    mov x0, #3
    b tigos_exc_entry

    // Current EL with SPx
    .balign 128
    mov x0, #4
    b tigos_exc_entry
    .balign 128
    mov x0, #5
    b tigos_exc_entry
    .balign 128
    mov x0, #6
    b tigos_exc_entry
    .balign 128
    mov x0, #7
    b tigos_exc_entry

    // Lower EL using AArch64
    .balign 128
    mov x0, #8
    b tigos_exc_entry
    .balign 128
    mov x0, #9
    b tigos_exc_entry
    .balign 128
    mov x0, #10
    b tigos_exc_entry
    .balign 128
    mov x0, #11
    b tigos_exc_entry

    // Lower EL using AArch32
    .balign 128
    mov x0, #12
    b tigos_exc_entry
    .balign 128
    mov x0, #13
    b tigos_exc_entry
    .balign 128
    mov x0, #14
    b tigos_exc_entry
    .balign 128
    mov x0, #15
    b tigos_exc_entry

tigos_exc_entry:
    mrs x1, esr_el1
    mrs x2, elr_el1
    mrs x3, far_el1
    bl tigos_exception_handler
1:
    wfe
    b 1b
"#
);

extern "C" {
    static tigos_el1_vectors: u8;
}

/// Returns the current AArch64 Exception Level (0..=3).
pub fn current_el() -> u64 {
    let el: u64;
    unsafe {
        asm!("mrs {0}, CurrentEL", out(reg) el, options(nomem, nostack, preserves_flags));
    }
    (el >> 2) & 0x3
}

/// Installs the 2048-byte aligned EL1 exception vector table into `VBAR_EL1`
/// and masks DAIF interrupts until the interrupt controller (GIC) is initialized.
pub fn init() {
    let vbar = unsafe { &tigos_el1_vectors as *const u8 as usize };
    if current_el() == 1 {
        unsafe {
            asm!(
                "msr daifset, #0xF",
                "msr vbar_el1, {0}",
                "isb",
                in(reg) vbar,
                options(nostack, preserves_flags)
            );
        }
    }
}

#[no_mangle]
pub extern "C" fn tigos_exception_handler(slot: u64, esr: u64, elr: u64, far: u64) -> ! {
    emergency_write_str("\n[tigOS TRAP] Unhandled CPU exception!\n");
    emergency_write_fmt(format_args!(
        "  slot={} ESR_EL1={:#018x} ELR_EL1={:#018x} FAR_EL1={:#018x}\n",
        slot, esr, elr, far
    ));
    crate::arch::aarch64::power::halt_forever()
}
