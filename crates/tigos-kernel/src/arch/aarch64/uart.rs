use core::fmt;
use core::ptr::{read_volatile, write_volatile};

use crate::sync::SpinLock;

/// QEMU `virt` machine PL011 UART0 base address.
pub const UART0_BASE: usize = 0x0900_0000;

const UART_DR: usize = 0x00;
const UART_FR: usize = 0x18;
const FR_RXFE: u32 = 1 << 4;
const FR_TXFF: u32 = 1 << 5;

pub struct Pl011Uart {
    base: usize,
}

impl Pl011Uart {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }

    #[inline]
    fn reg_read(&self, offset: usize) -> u32 {
        unsafe { read_volatile((self.base + offset) as *const u32) }
    }

    #[inline]
    fn reg_write(&self, offset: usize, val: u32) {
        unsafe { write_volatile((self.base + offset) as *mut u32, val) }
    }

    pub fn write_byte(&self, byte: u8) {
        if byte == b'\n' {
            self.write_raw_byte(b'\r');
        }
        self.write_raw_byte(byte);
    }

    pub fn write_raw_byte(&self, byte: u8) {
        while (self.reg_read(UART_FR) & FR_TXFF) != 0 {
            core::hint::spin_loop();
        }
        self.reg_write(UART_DR, byte as u32);
    }

    pub fn write_str(&self, s: &str) {
        for b in s.bytes() {
            self.write_byte(b);
        }
    }

    pub fn read_byte_nonblocking(&self) -> Option<u8> {
        if (self.reg_read(UART_FR) & FR_RXFE) != 0 {
            None
        } else {
            Some((self.reg_read(UART_DR) & 0xFF) as u8)
        }
    }

    pub fn read_byte_blocking(&self) -> u8 {
        loop {
            if let Some(b) = self.read_byte_nonblocking() {
                return b;
            }
            core::hint::spin_loop();
        }
    }
}

impl fmt::Write for Pl011Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        Pl011Uart::write_str(self, s);
        Ok(())
    }
}

pub static UART0: SpinLock<Pl011Uart> = SpinLock::new(Pl011Uart::new(UART0_BASE));

pub fn _print(args: fmt::Arguments<'_>) {
    use fmt::Write;
    let mut buf = StackFmtBuf::new();
    let _ = buf.write_fmt(args);
    let text = buf.as_str();
    {
        let uart = UART0.lock();
        uart.write_str(text);
    }
    crate::ui::framebuffer::console_append(text);
}

pub fn print_raw(text: &str) {
    {
        let uart = UART0.lock();
        uart.write_str(text);
    }
    crate::ui::framebuffer::console_append(text);
}

pub fn write_serial_only(text: &str) {
    let uart = UART0.lock();
    uart.write_str(text);
}

/// Lock-free, allocation-free emergency serial writer for traps and panics.
pub fn emergency_write_str(text: &str) {
    let uart = Pl011Uart::new(UART0_BASE);
    uart.write_str(text);
}

/// Lock-free, allocation-free formatted emergency serial writer for traps and panics.
pub fn emergency_write_fmt(args: fmt::Arguments<'_>) {
    use fmt::Write;
    let mut uart = Pl011Uart::new(UART0_BASE);
    let _ = uart.write_fmt(args);
}

struct StackFmtBuf {
    buf: [u8; 512],
    len: usize,
}

impl StackFmtBuf {
    const fn new() -> Self {
        Self {
            buf: [0; 512],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl fmt::Write for StackFmtBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let avail = self.buf.len().saturating_sub(self.len);
        let n = bytes.len().min(avail);
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {
        $crate::arch::aarch64::uart::_print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! kprintln {
    () => {
        $crate::kprint!("\n")
    };
    ($($arg:tt)*) => {
        $crate::arch::aarch64::uart::_print(format_args!("{}\n", format_args!($($arg)*)))
    };
}
