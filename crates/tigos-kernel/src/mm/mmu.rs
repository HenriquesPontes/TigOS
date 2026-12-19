use core::arch::asm;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};

use tigos_abi::{BootInfo, CapId, ObjectKind, PageFlags, Rights};

use crate::cap::CAPS;
use crate::mm::frame::{self, PhysAddr, PAGE_SIZE};
use crate::sync::SpinLock;

pub const BLOCK_2M: usize = 2 * 1024 * 1024;
pub const BLOCK_1G: usize = 1024 * 1024 * 1024;
pub const PHYS_MAP_OFFSET: usize = 0xFFFF_8000_0000_0000;
const DRAM_BASE: usize = 0x4000_0000;
const MIN_RAM_END: usize = 0x6000_0000; // At least 512 MiB on QEMU virt

// MAIR_EL1:
//   AttrIdx 0 = 0x00 (Device-nGnRnE)
//   AttrIdx 1 = 0xFF (Normal Write-Back Cacheable RW-Alloc)
//   AttrIdx 2 = 0x44 (Normal Non-Cacheable)
const MAIR_VALUE: u64 = 0x0000_0000_0044_FF00;

const ATTR_IDX_DEVICE: u64 = 0 << 2;
const ATTR_IDX_NORMAL_WB: u64 = 1 << 2;
const ATTR_IDX_NORMAL_NC: u64 = 2 << 2;

// VMSAv8-64 descriptor bits
const DESC_VALID: u64 = 1 << 0;
const DESC_TABLE_OR_PAGE: u64 = 1 << 1; // 0b11 for L0/L1/L2 table and L3 4K page
const DESC_AF: u64 = 1 << 10;
const DESC_NG: u64 = 1 << 11;
const DESC_SH_INNER: u64 = 0b11 << 8;
const DESC_SH_NONE: u64 = 0b00 << 8;
const DESC_AP_RW_EL1: u64 = 0b00 << 6;
const DESC_AP_RW_ALL: u64 = 0b01 << 6;
const DESC_AP_RO_EL1: u64 = 0b10 << 6;
const DESC_AP_RO_ALL: u64 = 0b11 << 6;
const DESC_PXN: u64 = 1 << 53;
const DESC_UXN: u64 = 1 << 54;
const OA_MASK: u64 = 0x0000_FFFF_FFFF_F000;

// SCTLR_EL1 bits
const SCTLR_M: u64 = 1 << 0;
const SCTLR_C: u64 = 1 << 2;
const SCTLR_I: u64 = 1 << 12;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum VmError {
    OutOfMemory,
    Unaligned,
    NonCanonicalVa,
    WxViolation,
    NotMapped,
    BlockConflict,
    InvalidKernelVa,
    NotInitialized,
    Cap(crate::cap::CapError),
}

#[derive(Copy, Clone, Debug)]
pub struct MmuRegs {
    pub ttbr0_el1: u64,
    pub ttbr1_el1: u64,
    pub tcr_el1: u64,
    pub mair_el1: u64,
    pub sctlr_el1: u64,
    pub phys_map_offset: usize,
    pub ram_end: usize,
}

#[repr(C, align(4096))]
struct PageTable {
    entries: [u64; 512],
}

impl PageTable {
    #[inline]
    unsafe fn from_pa_mut(pa: PhysAddr) -> &'static mut Self {
        &mut *(pa.as_usize() as *mut Self)
    }

    #[inline]
    unsafe fn from_pa(pa: PhysAddr) -> &'static Self {
        &*(pa.as_usize() as *const Self)
    }
}

/// An isolated 4-level AArch64 virtual address space backed by 4 KiB page tables.
pub struct AddressSpace {
    root: PhysAddr,
    asid: u16,
    cap: CapId,
    is_kernel: bool,
}

static NEXT_ASID: AtomicU16 = AtomicU16::new(1);
static MMU_READY: AtomicBool = AtomicBool::new(false);
static KERNEL_TTBR0_ROOT: AtomicUsize = AtomicUsize::new(0);
static KERNEL_TTBR1_ROOT: AtomicUsize = AtomicUsize::new(0);
static MAPPED_RAM_END: AtomicUsize = AtomicUsize::new(0);
static KERNEL_VM_LOCK: SpinLock<()> = SpinLock::new(());

#[inline]
fn va_indices(va: usize) -> (usize, usize, usize, usize) {
    let l0 = (va >> 39) & 0x1FF;
    let l1 = (va >> 30) & 0x1FF;
    let l2 = (va >> 21) & 0x1FF;
    let l3 = (va >> 12) & 0x1FF;
    (l0, l1, l2, l3)
}

#[inline]
fn is_table_desc(entry: u64) -> bool {
    (entry & 0b11) == 0b11
}

#[inline]
fn is_block_desc(entry: u64) -> bool {
    (entry & 0b11) == 0b01
}

#[inline]
fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

#[inline]
fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}

fn encode_attrs(flags: PageFlags, allow_wx: bool) -> Result<u64, VmError> {
    let write = flags.contains(PageFlags::WRITE);
    let exec = flags.contains(PageFlags::EXEC);
    let user = flags.contains(PageFlags::USER);
    let device = flags.contains(PageFlags::DEVICE);
    let non_cacheable = flags.contains(PageFlags::NON_CACHEABLE);

    if write && exec && !allow_wx {
        return Err(VmError::WxViolation);
    }

    let (attr_idx, sh) = if device {
        (ATTR_IDX_DEVICE, DESC_SH_NONE)
    } else if non_cacheable {
        (ATTR_IDX_NORMAL_NC, DESC_SH_INNER)
    } else {
        (ATTR_IDX_NORMAL_WB, DESC_SH_INNER)
    };

    let ap = match (user, write) {
        (false, true) => DESC_AP_RW_EL1,
        (false, false) => DESC_AP_RO_EL1,
        (true, true) => DESC_AP_RW_ALL,
        (true, false) => DESC_AP_RO_ALL,
    };

    let mut attrs = DESC_AF | attr_idx | sh | ap;

    if user {
        attrs |= DESC_NG; // Non-global for per-ASID TLB isolation
    }

    if !exec || device {
        attrs |= DESC_PXN | DESC_UXN;
    } else if user {
        attrs |= DESC_PXN; // Prevent EL1 executing EL0 code (PXN)
    } else {
        attrs |= DESC_UXN; // Prevent EL0 executing EL1 code (UXN)
    }

    Ok(attrs)
}

#[inline]
fn tlbi_va(va: usize) {
    let page = ((va as u64) >> 12) & 0x0FFF_FFFF_FFFF;
    unsafe {
        asm!(
            "dsb ishst",
            "tlbi vaae1is, {0}",
            "dsb ish",
            "isb",
            in(reg) page,
            options(nostack, preserves_flags)
        );
    }
}

fn ensure_next_table(entry_ptr: *mut u64) -> Result<PhysAddr, VmError> {
    let entry = unsafe { read_volatile(entry_ptr) };
    if is_table_desc(entry) {
        return Ok(PhysAddr((entry & OA_MASK) as usize));
    }
    if is_block_desc(entry) {
        return Err(VmError::BlockConflict);
    }
    let frame = frame::alloc_frame().ok_or(VmError::OutOfMemory)?;
    let desc = (frame.as_usize() as u64) | DESC_TABLE_OR_PAGE | DESC_VALID;
    unsafe {
        write_volatile(entry_ptr, desc);
    }
    Ok(frame)
}

/// Splits an existing L2 2 MiB block descriptor into 512 L3 4 KiB page descriptors.
fn split_l2_block(l2_entry_ptr: *mut u64) -> Result<PhysAddr, VmError> {
    let block_desc = unsafe { read_volatile(l2_entry_ptr) };
    if is_table_desc(block_desc) {
        return Ok(PhysAddr((block_desc & OA_MASK) as usize));
    }
    if !is_block_desc(block_desc) {
        return ensure_next_table(l2_entry_ptr);
    }

    let l3_frame = frame::alloc_frame().ok_or(VmError::OutOfMemory)?;
    let l3_table = unsafe { PageTable::from_pa_mut(l3_frame) };

    let base_pa = block_desc & OA_MASK;
    let attrs = block_desc & !OA_MASK & !0b11;

    for i in 0..512 {
        let page_pa = base_pa + (i as u64) * (PAGE_SIZE as u64);
        l3_table.entries[i] = page_pa | attrs | DESC_TABLE_OR_PAGE | DESC_VALID;
    }

    let table_desc = (l3_frame.as_usize() as u64) | DESC_TABLE_OR_PAGE | DESC_VALID;
    unsafe {
        write_volatile(l2_entry_ptr, table_desc);
    }
    Ok(l3_frame)
}

fn alloc_asid() -> u16 {
    loop {
        let asid = NEXT_ASID.fetch_add(1, Ordering::Relaxed);
        if asid != 0 {
            return asid;
        }
    }
}

impl AddressSpace {
    /// Creates a new empty isolated address space with a unique non-zero ASID and `AddressSpace` capability.
    pub fn new() -> Result<Self, VmError> {
        let root = frame::alloc_frame().ok_or(VmError::OutOfMemory)?;
        let asid = alloc_asid();
        let cap = CAPS.mint(
            ObjectKind::AddressSpace,
            asid as u64,
            Rights::MAP_MEM
                .union(Rights::READ)
                .union(Rights::WRITE)
                .union(Rights::GRANT)
                .union(Rights::REVOKE),
        );
        Ok(Self {
            root,
            asid,
            cap,
            is_kernel: false,
        })
    }

    fn from_kernel_root(root: PhysAddr) -> Self {
        Self {
            root,
            asid: 0,
            cap: CapId(0),
            is_kernel: true,
        }
    }

    pub fn root(&self) -> PhysAddr {
        self.root
    }

    pub fn asid(&self) -> u16 {
        self.asid
    }

    pub fn cap(&self) -> CapId {
        self.cap
    }

    /// Maps a 4 KiB page (`va -> pa`) enforcing canonical VA bounds and `W^X` unless `allow_wx` is explicitly true.
    pub fn map_4k(
        &mut self,
        va: usize,
        pa: PhysAddr,
        flags: PageFlags,
        allow_wx: bool,
    ) -> Result<(), VmError> {
        if (va & (PAGE_SIZE - 1)) != 0 || !pa.is_page_aligned() {
            return Err(VmError::Unaligned);
        }
        if !self.is_kernel && va >= (1usize << 48) {
            return Err(VmError::NonCanonicalVa);
        }
        let attrs = encode_attrs(flags, allow_wx)?;
        let (l0_i, l1_i, l2_i, l3_i) = va_indices(va);

        let l0 = unsafe { PageTable::from_pa_mut(self.root) };
        let l1_pa = ensure_next_table(&mut l0.entries[l0_i])?;
        let l1 = unsafe { PageTable::from_pa_mut(l1_pa) };
        let l2_pa = ensure_next_table(&mut l1.entries[l1_i])?;
        let l2 = unsafe { PageTable::from_pa_mut(l2_pa) };
        let l3_pa = split_l2_block(&mut l2.entries[l2_i])?;
        let l3 = unsafe { PageTable::from_pa_mut(l3_pa) };

        let desc = (pa.as_usize() as u64 & OA_MASK) | attrs | DESC_TABLE_OR_PAGE | DESC_VALID;
        unsafe {
            write_volatile(&mut l3.entries[l3_i], desc);
        }

        if MMU_READY.load(Ordering::Acquire) && self.is_kernel {
            tlbi_va(va);
        }
        Ok(())
    }

    /// Maps a 2 MiB L2 block (`va -> pa`).
    pub fn map_2m_block(
        &mut self,
        va: usize,
        pa: PhysAddr,
        flags: PageFlags,
        allow_wx: bool,
    ) -> Result<(), VmError> {
        if (va & (BLOCK_2M - 1)) != 0 || (pa.as_usize() & (BLOCK_2M - 1)) != 0 {
            return Err(VmError::Unaligned);
        }
        let attrs = encode_attrs(flags, allow_wx)?;
        let (l0_i, l1_i, l2_i, _) = va_indices(va);

        let l0 = unsafe { PageTable::from_pa_mut(self.root) };
        let l1_pa = ensure_next_table(&mut l0.entries[l0_i])?;
        let l1 = unsafe { PageTable::from_pa_mut(l1_pa) };
        let l2_pa = ensure_next_table(&mut l1.entries[l1_i])?;
        let l2 = unsafe { PageTable::from_pa_mut(l2_pa) };

        let desc = (pa.as_usize() as u64 & OA_MASK) | attrs | DESC_VALID;
        unsafe {
            write_volatile(&mut l2.entries[l2_i], desc);
        }
        Ok(())
    }

    /// Maps a 1 GiB L1 block (`va -> pa`).
    pub fn map_1g_block(&mut self, va: usize, pa: PhysAddr, flags: PageFlags) -> Result<(), VmError> {
        if (va & (BLOCK_1G - 1)) != 0 || (pa.as_usize() & (BLOCK_1G - 1)) != 0 {
            return Err(VmError::Unaligned);
        }
        let attrs = encode_attrs(flags, false)?;
        let (l0_i, l1_i, _, _) = va_indices(va);

        let l0 = unsafe { PageTable::from_pa_mut(self.root) };
        let l1_pa = ensure_next_table(&mut l0.entries[l0_i])?;
        let l1 = unsafe { PageTable::from_pa_mut(l1_pa) };

        let desc = (pa.as_usize() as u64 & OA_MASK) | attrs | DESC_VALID;
        unsafe {
            write_volatile(&mut l1.entries[l1_i], desc);
        }
        Ok(())
    }

    /// Capability-checked 4 KiB mapping enforcing `Rights::MAP_MEM`, `ObjectKind::AddressSpace`, and `W^X`.
    pub fn map_4k_with_cap(
        &mut self,
        cap_id: CapId,
        va: usize,
        pa: PhysAddr,
        flags: PageFlags,
    ) -> Result<(), VmError> {
        let entry = CAPS.check(cap_id, Rights::MAP_MEM).map_err(VmError::Cap)?;
        if entry.kind != ObjectKind::AddressSpace || entry.object_id != self.asid as u64 {
            return Err(VmError::Cap(crate::cap::CapError::InsufficientRights));
        }
        self.map_4k(va, pa, flags, false)
    }

    /// Capability-checked 4 KiB unmap enforcing `Rights::MAP_MEM` and `ObjectKind::AddressSpace`.
    pub fn unmap_4k_with_cap(&mut self, cap_id: CapId, va: usize) -> Result<PhysAddr, VmError> {
        let entry = CAPS.check(cap_id, Rights::MAP_MEM).map_err(VmError::Cap)?;
        if entry.kind != ObjectKind::AddressSpace || entry.object_id != self.asid as u64 {
            return Err(VmError::Cap(crate::cap::CapError::InsufficientRights));
        }
        self.unmap_4k(va)
    }

    /// Unmaps a 4 KiB page and returns the previously mapped physical frame address.
    pub fn unmap_4k(&mut self, va: usize) -> Result<PhysAddr, VmError> {
        if (va & (PAGE_SIZE - 1)) != 0 {
            return Err(VmError::Unaligned);
        }
        if !self.is_kernel && va >= (1usize << 48) {
            return Err(VmError::NonCanonicalVa);
        }
        let (l0_i, l1_i, l2_i, l3_i) = va_indices(va);

        let l0 = unsafe { PageTable::from_pa(self.root) };
        let l0_e = l0.entries[l0_i];
        if !is_table_desc(l0_e) {
            return Err(VmError::NotMapped);
        }
        let l1 = unsafe { PageTable::from_pa(PhysAddr((l0_e & OA_MASK) as usize)) };
        let l1_e = l1.entries[l1_i];
        if !is_table_desc(l1_e) {
            return Err(VmError::NotMapped);
        }
        let l2 = unsafe { PageTable::from_pa(PhysAddr((l1_e & OA_MASK) as usize)) };
        let l2_e = l2.entries[l2_i];
        if !is_table_desc(l2_e) {
            return Err(VmError::NotMapped);
        }
        let l3 = unsafe { PageTable::from_pa_mut(PhysAddr((l2_e & OA_MASK) as usize)) };
        let old = unsafe { read_volatile(&l3.entries[l3_i]) };
        if (old & DESC_VALID) == 0 {
            return Err(VmError::NotMapped);
        }
        unsafe {
            write_volatile(&mut l3.entries[l3_i], 0);
        }
        if MMU_READY.load(Ordering::Acquire) && self.is_kernel {
            tlbi_va(va);
        }
        Ok(PhysAddr((old & OA_MASK) as usize))
    }

    /// Software 4-level page-table walk supporting 1 GiB, 2 MiB, and 4 KiB descriptors.
    pub fn translate(&self, va: usize) -> Option<(PhysAddr, u64)> {
        let (l0_i, l1_i, l2_i, l3_i) = va_indices(va);
        let l0 = unsafe { PageTable::from_pa(self.root) };
        let l0_e = l0.entries[l0_i];
        if !is_table_desc(l0_e) {
            return None;
        }
        let l1 = unsafe { PageTable::from_pa(PhysAddr((l0_e & OA_MASK) as usize)) };
        let l1_e = l1.entries[l1_i];
        if is_block_desc(l1_e) {
            let pa = ((l1_e & OA_MASK) as usize) | (va & (BLOCK_1G - 1));
            return Some((PhysAddr(pa), l1_e));
        }
        if !is_table_desc(l1_e) {
            return None;
        }
        let l2 = unsafe { PageTable::from_pa(PhysAddr((l1_e & OA_MASK) as usize)) };
        let l2_e = l2.entries[l2_i];
        if is_block_desc(l2_e) {
            let pa = ((l2_e & OA_MASK) as usize) | (va & (BLOCK_2M - 1));
            return Some((PhysAddr(pa), l2_e));
        }
        if !is_table_desc(l2_e) {
            return None;
        }
        let l3 = unsafe { PageTable::from_pa(PhysAddr((l2_e & OA_MASK) as usize)) };
        let l3_e = l3.entries[l3_i];
        if (l3_e & DESC_VALID) == 0 {
            return None;
        }
        let pa = ((l3_e & OA_MASK) as usize) | (va & (PAGE_SIZE - 1));
        Some((PhysAddr(pa), l3_e))
    }
}

fn free_table_recursive(table_pa: PhysAddr, level: usize) {
    if level < 3 {
        let table = unsafe { PageTable::from_pa(table_pa) };
        for i in 0..512 {
            let entry = table.entries[i];
            if is_table_desc(entry) {
                let child = PhysAddr((entry & OA_MASK) as usize);
                free_table_recursive(child, level + 1);
            }
        }
    }
    let _ = frame::dealloc_frame(table_pa);
}

impl Drop for AddressSpace {
    fn drop(&mut self) {
        if self.is_kernel {
            return;
        }
        free_table_recursive(self.root, 0);
        if self.cap.0 != 0 {
            let _ = CAPS.revoke(self.cap);
        }
    }
}

fn compute_ram_end(boot_info: &BootInfo) -> usize {
    let mut ram_end = MIN_RAM_END;
    for region in boot_info.memory_map.as_slice() {
        if region.start >= DRAM_BASE && region.size > 0 {
            let end = region.start.saturating_add(region.size);
            if end > ram_end {
                ram_end = end;
            }
        }
    }
    if boot_info.framebuffer.is_available() {
        let fb_end = boot_info
            .framebuffer
            .base
            .saturating_add(boot_info.framebuffer.size);
        if fb_end >= DRAM_BASE && fb_end > ram_end {
            ram_end = fb_end;
        }
    }
    align_up(ram_end, BLOCK_2M).min(DRAM_BASE + 2 * BLOCK_1G)
}

fn build_tcr_el1() -> u64 {
    let mmfr0: u64;
    unsafe {
        asm!("mrs {0}, id_aa64mmfr0_el1", out(reg) mmfr0, options(nomem, nostack, preserves_flags));
    }
    let ips = (mmfr0 & 0xF).min(5); // Cap at 48-bit PA (0b101)

    let t0sz: u64 = 16;
    let irgn0: u64 = 0b01 << 8;
    let orgn0: u64 = 0b01 << 10;
    let sh0: u64 = 0b11 << 12;
    let tg0: u64 = 0b00 << 14; // 4 KiB granule

    let t1sz: u64 = 16 << 16;
    let irgn1: u64 = 0b01 << 24;
    let orgn1: u64 = 0b01 << 26;
    let sh1: u64 = 0b11 << 28;
    let tg1: u64 = 0b10 << 30; // 4 KiB granule (TG1 = 0b10!)

    let ips_bits: u64 = ips << 32;
    let as_16bit: u64 = 1 << 36;

    t0sz | irgn0 | orgn0 | sh0 | tg0 | t1sz | irgn1 | orgn1 | sh1 | tg1 | ips_bits | as_16bit
}

/// Initializes kernel-owned 4-level AArch64 page tables (`TTBR0_EL1` + `TTBR1_EL1`) and switches to them.
pub fn init(boot_info: &BootInfo) -> Result<(), VmError> {
    let _guard = KERNEL_VM_LOCK.lock();

    let ram_end = compute_ram_end(boot_info);
    let ttbr0_root = frame::alloc_frame().ok_or(VmError::OutOfMemory)?;
    let ttbr1_root = frame::alloc_frame().ok_or(VmError::OutOfMemory)?;

    let mut ttbr0 = AddressSpace::from_kernel_root(ttbr0_root);
    let mut ttbr1 = AddressSpace::from_kernel_root(ttbr1_root);

    // 1. Identity-map MMIO region (0x0000_0000 .. 0x4000_0000) as Device-nGnRnE (PXN | UXN).
    ttbr0.map_1g_block(
        0x0000_0000,
        PhysAddr(0x0000_0000),
        PageFlags::READ.union(PageFlags::WRITE).union(PageFlags::DEVICE),
    )?;

    // 2. Identity-map DRAM (0x4000_0000 .. ram_end) as 2 MiB Normal WB blocks (KERNEL_RW, NX).
    let mut pa = DRAM_BASE;
    while pa < ram_end {
        ttbr0.map_2m_block(
            pa,
            PhysAddr(pa),
            PageFlags::READ.union(PageFlags::WRITE),
            false,
        )?;
        pa += BLOCK_2M;
    }

    // 3. Remap loaded EFI/kernel image at 4 KiB granularity as RWX (PE shares code/data pages).
    if boot_info.image_size > 0 {
        let img_start = align_down(boot_info.image_base, PAGE_SIZE);
        let img_end = align_up(
            boot_info.image_base.saturating_add(boot_info.image_size),
            PAGE_SIZE,
        );
        let mut p = img_start;
        while p < img_end {
            ttbr0.map_4k(
                p,
                PhysAddr(p),
                PageFlags::READ.union(PageFlags::WRITE).union(PageFlags::EXEC),
                true,
            )?;
            p += PAGE_SIZE;
        }
    }

    // 4. Remap framebuffer at 4 KiB granularity as Normal Non-Cacheable (AttrIdx 2), NX.
    if boot_info.framebuffer.is_available() {
        let fb_start = align_down(boot_info.framebuffer.base, PAGE_SIZE);
        let fb_end = align_up(
            boot_info
                .framebuffer
                .base
                .saturating_add(boot_info.framebuffer.size),
            PAGE_SIZE,
        );
        let mut p = fb_start;
        while p < fb_end {
            ttbr0.map_4k(
                p,
                PhysAddr(p),
                PageFlags::READ
                    .union(PageFlags::WRITE)
                    .union(PageFlags::NON_CACHEABLE),
                false,
            )?;
            p += PAGE_SIZE;
        }
    }

    // 5. Higher-half direct physical map in TTBR1_EL1 (PHYS_MAP_OFFSET + 0x4000_0000 .. ram_end).
    let mut pa = DRAM_BASE;
    while pa < ram_end {
        ttbr1.map_2m_block(
            PHYS_MAP_OFFSET + pa,
            PhysAddr(pa),
            PageFlags::READ.union(PageFlags::WRITE),
            false,
        )?;
        pa += BLOCK_2M;
    }

    let tcr = build_tcr_el1();
    let ttbr0_val = ttbr0_root.as_usize() as u64;
    let ttbr1_val = ttbr1_root.as_usize() as u64;

    // 6. Atomically install MAIR_EL1, TCR_EL1, TTBR0_EL1, TTBR1_EL1 and enable MMU + caches.
    unsafe {
        asm!(
            "dsb ishst",
            "msr mair_el1, {mair}",
            "msr tcr_el1, {tcr}",
            "msr ttbr0_el1, {ttbr0}",
            "msr ttbr1_el1, {ttbr1}",
            "isb",
            "tlbi vmalle1is",
            "dsb ish",
            "isb",
            "mrs {sctlr}, sctlr_el1",
            "orr {sctlr}, {sctlr}, {sctlr_bits}",
            "msr sctlr_el1, {sctlr}",
            "isb",
            mair = in(reg) MAIR_VALUE,
            tcr = in(reg) tcr,
            ttbr0 = in(reg) ttbr0_val,
            ttbr1 = in(reg) ttbr1_val,
            sctlr = out(reg) _,
            sctlr_bits = in(reg) (SCTLR_M | SCTLR_C | SCTLR_I),
            options(nostack)
        );
    }

    KERNEL_TTBR0_ROOT.store(ttbr0_root.as_usize(), Ordering::Release);
    KERNEL_TTBR1_ROOT.store(ttbr1_root.as_usize(), Ordering::Release);
    MAPPED_RAM_END.store(ram_end, Ordering::Release);
    MMU_READY.store(true, Ordering::Release);
    Ok(())
}

/// Maps a 4 KiB page inside the active higher-half kernel `TTBR1_EL1` space (`va >= 0xFFFF_0000_0000_0000`).
pub fn kernel_map_4k(va: usize, pa: PhysAddr, flags: PageFlags) -> Result<(), VmError> {
    if !MMU_READY.load(Ordering::Acquire) {
        return Err(VmError::NotInitialized);
    }
    if va < 0xFFFF_0000_0000_0000 {
        return Err(VmError::InvalidKernelVa);
    }
    let _guard = KERNEL_VM_LOCK.lock();
    let root = PhysAddr(KERNEL_TTBR1_ROOT.load(Ordering::Acquire));
    let mut kspace = AddressSpace::from_kernel_root(root);
    kspace.map_4k(va, pa, flags, false)
}

/// Unmaps a 4 KiB page inside the active higher-half kernel `TTBR1_EL1` space.
pub fn kernel_unmap_4k(va: usize) -> Result<PhysAddr, VmError> {
    if !MMU_READY.load(Ordering::Acquire) {
        return Err(VmError::NotInitialized);
    }
    if va < 0xFFFF_0000_0000_0000 {
        return Err(VmError::InvalidKernelVa);
    }
    let _guard = KERNEL_VM_LOCK.lock();
    let root = PhysAddr(KERNEL_TTBR1_ROOT.load(Ordering::Acquire));
    let mut kspace = AddressSpace::from_kernel_root(root);
    kspace.unmap_4k(va)
}

/// Uses hardware `AT S1E1R` address translation to verify live EL1 read translation.
pub fn hw_translate_el1_read(va: usize) -> Option<PhysAddr> {
    let par: u64;
    unsafe {
        asm!(
            "at s1e1r, {va}",
            "isb",
            "mrs {par}, par_el1",
            va = in(reg) va,
            par = out(reg) par,
            options(nostack, preserves_flags)
        );
    }
    // Bit 0 == 1 means translation fault.
    if (par & 1) != 0 {
        return None;
    }
    let pa = ((par & OA_MASK) as usize) | (va & (PAGE_SIZE - 1));
    Some(PhysAddr(pa))
}

/// Reads live AArch64 MMU control registers.
pub fn regs() -> MmuRegs {
    let ttbr0_el1: u64;
    let ttbr1_el1: u64;
    let tcr_el1: u64;
    let mair_el1: u64;
    let sctlr_el1: u64;
    unsafe {
        asm!("mrs {0}, ttbr0_el1", out(reg) ttbr0_el1, options(nomem, nostack, preserves_flags));
        asm!("mrs {0}, ttbr1_el1", out(reg) ttbr1_el1, options(nomem, nostack, preserves_flags));
        asm!("mrs {0}, tcr_el1", out(reg) tcr_el1, options(nomem, nostack, preserves_flags));
        asm!("mrs {0}, mair_el1", out(reg) mair_el1, options(nomem, nostack, preserves_flags));
        asm!("mrs {0}, sctlr_el1", out(reg) sctlr_el1, options(nomem, nostack, preserves_flags));
    }
    MmuRegs {
        ttbr0_el1,
        ttbr1_el1,
        tcr_el1,
        mair_el1,
        sctlr_el1,
        phys_map_offset: PHYS_MAP_OFFSET,
        ram_end: MAPPED_RAM_END.load(Ordering::Acquire),
    }
}
