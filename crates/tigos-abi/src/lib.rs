#![no_std]

/// Maximum number of physical memory regions passed from the bootloader to the kernel.
pub const MAX_MEMORY_REGIONS: usize = 256;

/// Pixel layout of a linear framebuffer.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PixelFormat {
    Bgrx,
    Rgbx,
}

/// Linear framebuffer descriptor provided by UEFI GOP or platform firmware.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct FramebufferInfo {
    pub base: usize,
    pub size: usize,
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub format: PixelFormat,
}

impl FramebufferInfo {
    pub const fn empty() -> Self {
        Self {
            base: 0,
            size: 0,
            width: 0,
            height: 0,
            stride: 0,
            format: PixelFormat::Bgrx,
        }
    }

    pub const fn is_available(&self) -> bool {
        self.base != 0 && self.width > 0 && self.height > 0 && self.stride >= self.width
    }
}

/// Classification of physical memory regions.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum MemoryKind {
    Usable,
    Reserved,
    Bootloader,
    Framebuffer,
}

/// Single contiguous physical memory region.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct MemoryRegion {
    pub start: usize,
    pub size: usize,
    pub kind: MemoryKind,
}

impl MemoryRegion {
    pub const fn empty() -> Self {
        Self {
            start: 0,
            size: 0,
            kind: MemoryKind::Reserved,
        }
    }
}

/// Fixed-capacity physical memory map handed off across the boot boundary.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct MemoryMap {
    pub regions: [MemoryRegion; MAX_MEMORY_REGIONS],
    pub count: usize,
}

impl MemoryMap {
    pub const fn empty() -> Self {
        Self {
            regions: [MemoryRegion::empty(); MAX_MEMORY_REGIONS],
            count: 0,
        }
    }

    pub fn push(&mut self, region: MemoryRegion) -> bool {
        if self.count >= MAX_MEMORY_REGIONS {
            return false;
        }
        self.regions[self.count] = region;
        self.count += 1;
        true
    }

    pub fn as_slice(&self) -> &[MemoryRegion] {
        &self.regions[..self.count]
    }
}

/// Boot-time information passed from `tigos-boot-uefi` to `tigos-kernel`.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct BootInfo {
    pub framebuffer: FramebufferInfo,
    pub memory_map: MemoryMap,
    pub image_base: usize,
    pub image_size: usize,
}

impl BootInfo {
    pub const fn empty() -> Self {
        Self {
            framebuffer: FramebufferInfo::empty(),
            memory_map: MemoryMap::empty(),
            image_base: 0,
            image_size: 0,
        }
    }
}

/// Unforgeable object-capability identifier.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CapId(pub u64);

/// Bitmask of fine-grained capability rights.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Rights(pub u32);

impl Rights {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXEC: Self = Self(1 << 2);
    pub const GRANT: Self = Self(1 << 3);
    pub const REVOKE: Self = Self(1 << 4);
    pub const DEVICE: Self = Self(1 << 5);
    pub const IPC_SEND: Self = Self(1 << 6);
    pub const IPC_RECV: Self = Self(1 << 7);
    pub const WORKSPACE_RW: Self = Self(1 << 8);
    pub const AI_INVOKE: Self = Self(1 << 9);
    pub const MAP_MEM: Self = Self(1 << 10);
    pub const ALL: Self = Self(0x07FF);

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }
}

/// Kind of kernel or platform object referenced by a capability.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ObjectKind {
    Kernel,
    Device,
    Endpoint,
    Workspace,
    Inference,
    AddressSpace,
}

/// Architecture-neutral virtual memory mapping flags (4 KiB / 2 MiB / 1 GiB).
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct PageFlags(pub u32);

impl PageFlags {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXEC: Self = Self(1 << 2);
    pub const USER: Self = Self(1 << 3);
    pub const DEVICE: Self = Self(1 << 4);
    pub const NON_CACHEABLE: Self = Self(1 << 5);

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }
}

/// Identifier of an IPC message endpoint.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct EndpointId(pub u32);

/// Fixed-size inline IPC message with optional capability delegation.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct IpcMessage {
    pub sender: EndpointId,
    pub tag: u32,
    pub payload: [u8; 64],
    pub len: usize,
    pub delegated_cap: Option<CapId>,
}

impl IpcMessage {
    pub const fn empty(sender: EndpointId, tag: u32) -> Self {
        Self {
            sender,
            tag,
            payload: [0; 64],
            len: 0,
            delegated_cap: None,
        }
    }

    pub fn from_bytes(
        sender: EndpointId,
        tag: u32,
        bytes: &[u8],
        delegated_cap: Option<CapId>,
    ) -> Self {
        let mut msg = Self::empty(sender, tag);
        let copy_len = if bytes.len() > 64 { 64 } else { bytes.len() };
        msg.payload[..copy_len].copy_from_slice(&bytes[..copy_len]);
        msg.len = copy_len;
        msg.delegated_cap = delegated_cap;
        msg
    }

    pub fn data(&self) -> &[u8] {
        let n = if self.len > 64 { 64 } else { self.len };
        &self.payload[..n]
    }
}

/// Universal Hardware Interface (UHI) device categories.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UhiDeviceClass {
    Console,
    Display,
    Timer,
    Rng,
    Block,
    Network,
    Input,
    Accelerator,
    Unknown(u32),
}

/// Descriptor for a hardware or virtualized device registered under UHI.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct UhiDeviceDesc {
    pub id: u32,
    pub class: UhiDeviceClass,
    pub mmio_base: usize,
    pub mmio_size: usize,
    pub irq: u32,
    pub name: &'static str,
    pub bus: &'static str,
}
