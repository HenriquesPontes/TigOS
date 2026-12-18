use alloc::vec::Vec;
use core::ptr::read_volatile;

use tigos_abi::{BootInfo, CapId, ObjectKind, Rights, UhiDeviceClass, UhiDeviceDesc};

use crate::cap::CAPS;
use crate::sync::SpinLock;

const VIRTIO_MMIO_BASE: usize = 0x0a00_0000;
const VIRTIO_MMIO_STRIDE: usize = 0x200;
const VIRTIO_MMIO_SLOTS: usize = 32;
const VIRTIO_MAGIC: u32 = 0x7472_6976; // "virt" in little-endian

#[derive(Copy, Clone, Debug)]
pub struct RegisteredDevice {
    pub desc: UhiDeviceDesc,
    pub cap: CapId,
}

struct UhiRegistryInner {
    next_id: u32,
    devices: Vec<RegisteredDevice>,
}

impl UhiRegistryInner {
    const fn new() -> Self {
        Self {
            next_id: 1,
            devices: Vec::new(),
        }
    }
}

pub struct UhiRegistry {
    inner: SpinLock<UhiRegistryInner>,
}

impl UhiRegistry {
    pub const fn new() -> Self {
        Self {
            inner: SpinLock::new(UhiRegistryInner::new()),
        }
    }

    pub fn register(
        &self,
        class: UhiDeviceClass,
        mmio_base: usize,
        mmio_size: usize,
        irq: u32,
        name: &'static str,
        bus: &'static str,
    ) -> RegisteredDevice {
        let mut guard = self.inner.lock();
        let id = guard.next_id;
        guard.next_id += 1;
        drop(guard);

        let cap = CAPS.mint(
            ObjectKind::Device,
            id as u64,
            Rights::DEVICE
                .union(Rights::READ)
                .union(Rights::WRITE)
                .union(Rights::GRANT)
                .union(Rights::REVOKE),
        );

        let reg = RegisteredDevice {
            desc: UhiDeviceDesc {
                id,
                class,
                mmio_base,
                mmio_size,
                irq,
                name,
                bus,
            },
            cap,
        };
        self.inner.lock().devices.push(reg);
        reg
    }

    pub fn snapshot(&self) -> Vec<RegisteredDevice> {
        self.inner.lock().devices.clone()
    }

    pub fn count(&self) -> usize {
        self.inner.lock().devices.len()
    }
}

pub static UHI: UhiRegistry = UhiRegistry::new();

fn virtio_device_info(dev_id: u32) -> (UhiDeviceClass, &'static str) {
    match dev_id {
        1 => (UhiDeviceClass::Network, "virtio-net"),
        2 => (UhiDeviceClass::Block, "virtio-blk"),
        3 => (UhiDeviceClass::Console, "virtio-console"),
        4 => (UhiDeviceClass::Rng, "virtio-rng"),
        16 => (UhiDeviceClass::Display, "virtio-gpu"),
        18 => (UhiDeviceClass::Input, "virtio-input"),
        _ => (UhiDeviceClass::Unknown(dev_id), "virtio-device"),
    }
}

/// Discovers core platform devices and probes QEMU `virt` VirtIO MMIO slots.
pub fn discover(boot_info: &BootInfo) {
    UHI.register(
        UhiDeviceClass::Console,
        crate::arch::aarch64::uart::UART0_BASE,
        0x1000,
        33,
        "pl011-uart0",
        "platform-mmio",
    );

    if boot_info.framebuffer.is_available() {
        UHI.register(
            UhiDeviceClass::Display,
            boot_info.framebuffer.base,
            boot_info.framebuffer.size,
            0,
            "uefi-gop-ramfb",
            "framebuffer",
        );
    }

    UHI.register(
        UhiDeviceClass::Timer,
        0,
        0,
        30,
        "arm-generic-timer",
        "sysreg",
    );

    // Probe QEMU virtio-mmio bus (32 slots starting at 0x0a00_0000).
    for slot in 0..VIRTIO_MMIO_SLOTS {
        let base = VIRTIO_MMIO_BASE + slot * VIRTIO_MMIO_STRIDE;
        let magic = unsafe { read_volatile(base as *const u32) };
        if magic != VIRTIO_MAGIC {
            continue;
        }
        let version = unsafe { read_volatile((base + 0x04) as *const u32) };
        let device_id = unsafe { read_volatile((base + 0x08) as *const u32) };
        if version == 0 || device_id == 0 {
            continue;
        }
        let (class, name) = virtio_device_info(device_id);
        let irq = 48 + slot as u32;
        UHI.register(class, base, VIRTIO_MMIO_STRIDE, irq, name, "virtio-mmio");
    }
}
