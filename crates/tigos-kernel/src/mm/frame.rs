use core::ptr::write_bytes;

use tigos_abi::{BootInfo, MemoryKind};

use crate::sync::SpinLock;

pub const PAGE_SIZE: usize = 4096;
pub const PAGE_SHIFT: usize = 12;

/// Maximum physical RAM tracked by the static bitmap (2 GiB = 524,288 frames).
const MAX_FRAMES: usize = 524_288;
const BITMAP_WORDS: usize = MAX_FRAMES / 64; // 8192 * 8 = 64 KiB

/// Strongly typed 4 KiB-aligned (or raw) physical memory address.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PhysAddr(pub usize);

impl PhysAddr {
    #[inline]
    pub const fn as_usize(self) -> usize {
        self.0
    }

    #[inline]
    pub const fn is_page_aligned(self) -> bool {
        (self.0 & (PAGE_SIZE - 1)) == 0
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FrameError {
    Unaligned,
    OutOfRange,
    Reserved,
    AlreadyFree,
}

#[derive(Copy, Clone, Debug)]
pub struct FrameStats {
    pub phys_base: usize,
    pub phys_end: usize,
    pub total_frames: usize,
    pub free_frames: usize,
    pub used_frames: usize,
    pub reserved_frames: usize,
}

struct BitmapAllocator {
    phys_base: usize,
    total_frames: usize,
    free_frames: usize,
    used_frames: usize,
    /// Bit = 1 means FREE & allocatable. Bit = 0 means USED or RESERVED.
    free_bits: [u64; BITMAP_WORDS],
    /// Bit = 1 means managed usable RAM (never permanently reserved).
    usable_bits: [u64; BITMAP_WORDS],
    next_hint: usize,
}

impl BitmapAllocator {
    const fn new() -> Self {
        Self {
            phys_base: 0,
            total_frames: 0,
            free_frames: 0,
            used_frames: 0,
            free_bits: [0; BITMAP_WORDS],
            usable_bits: [0; BITMAP_WORDS],
            next_hint: 0,
        }
    }

    #[inline]
    fn get_bit(bits: &[u64; BITMAP_WORDS], idx: usize) -> bool {
        ((bits[idx / 64] >> (idx % 64)) & 1) != 0
    }

    #[inline]
    fn set_bit(bits: &mut [u64; BITMAP_WORDS], idx: usize) {
        bits[idx / 64] |= 1u64 << (idx % 64);
    }

    #[inline]
    fn clear_bit(bits: &mut [u64; BITMAP_WORDS], idx: usize) {
        bits[idx / 64] &= !(1u64 << (idx % 64));
    }

    fn mark_range_usable(&mut self, start: usize, end: usize) {
        let s = align_up(start.max(self.phys_base), PAGE_SIZE);
        let max_end = self.phys_base.saturating_add(self.total_frames * PAGE_SIZE);
        let e = align_down(end.min(max_end), PAGE_SIZE);
        if e <= s {
            return;
        }
        let mut addr = s;
        while addr < e {
            let idx = (addr - self.phys_base) / PAGE_SIZE;
            if idx < self.total_frames && !Self::get_bit(&self.free_bits, idx) {
                Self::set_bit(&mut self.usable_bits, idx);
                Self::set_bit(&mut self.free_bits, idx);
                self.free_frames += 1;
            }
            addr += PAGE_SIZE;
        }
    }

    fn mark_range_reserved(&mut self, start: usize, end: usize) {
        if end <= start {
            return;
        }
        let s = align_down(start, PAGE_SIZE).max(self.phys_base);
        let max_end = self.phys_base.saturating_add(self.total_frames * PAGE_SIZE);
        let e = align_up(end, PAGE_SIZE).min(max_end);
        if e <= s {
            return;
        }
        let mut addr = s;
        while addr < e {
            let idx = (addr - self.phys_base) / PAGE_SIZE;
            if idx < self.total_frames {
                Self::clear_bit(&mut self.usable_bits, idx);
                if Self::get_bit(&self.free_bits, idx) {
                    Self::clear_bit(&mut self.free_bits, idx);
                    self.free_frames = self.free_frames.saturating_sub(1);
                }
            }
            addr += PAGE_SIZE;
        }
    }

    fn init(&mut self, boot_info: &BootInfo, heap_base: usize, heap_size: usize, sp: usize) {
        let mut min_base = usize::MAX;
        let mut max_end = 0usize;

        for region in boot_info.memory_map.as_slice() {
            if region.kind != MemoryKind::Usable || region.size == 0 {
                continue;
            }
            let r_start = align_up(region.start, PAGE_SIZE);
            let r_end = align_down(region.start.saturating_add(region.size), PAGE_SIZE);
            if r_end <= r_start {
                continue;
            }
            if r_start < min_base {
                min_base = r_start;
            }
            if r_end > max_end {
                max_end = r_end;
            }
        }

        if min_base == usize::MAX || max_end <= min_base {
            return;
        }

        let span_frames = ((max_end - min_base) / PAGE_SIZE).min(MAX_FRAMES);
        self.phys_base = min_base;
        self.total_frames = span_frames;
        self.free_frames = 0;
        self.used_frames = 0;
        self.next_hint = 0;

        for word in &mut self.free_bits {
            *word = 0;
        }
        for word in &mut self.usable_bits {
            *word = 0;
        }

        // 1. Mark all `MemoryKind::Usable` regions as free.
        for region in boot_info.memory_map.as_slice() {
            if region.kind == MemoryKind::Usable {
                self.mark_range_usable(region.start, region.start.saturating_add(region.size));
            }
        }

        // 2. Explicitly reserve critical runtime regions so they are never handed out.
        if heap_size > 0 {
            self.mark_range_reserved(heap_base, heap_base.saturating_add(heap_size));
        }
        if boot_info.image_size > 0 {
            self.mark_range_reserved(
                boot_info.image_base,
                boot_info.image_base.saturating_add(boot_info.image_size),
            );
        }
        // Guard 1 MiB around active stack pointer.
        self.mark_range_reserved(sp.saturating_sub(1024 * 1024), sp.saturating_add(1024 * 1024));
        if boot_info.framebuffer.is_available() {
            self.mark_range_reserved(
                boot_info.framebuffer.base,
                boot_info
                    .framebuffer
                    .base
                    .saturating_add(boot_info.framebuffer.size),
            );
        }
    }

    fn alloc_frame(&mut self) -> Option<PhysAddr> {
        if self.free_frames == 0 || self.total_frames == 0 {
            return None;
        }

        let total = self.total_frames;
        let words = (total + 63) / 64;
        let start_word = (self.next_hint / 64).min(words.saturating_sub(1));

        for offset in 0..words {
            let w = (start_word + offset) % words;
            let bits = self.free_bits[w];
            if bits == 0 {
                continue;
            }
            let bit = bits.trailing_zeros() as usize;
            let idx = w * 64 + bit;
            if idx >= total {
                continue;
            }
            Self::clear_bit(&mut self.free_bits, idx);
            self.free_frames -= 1;
            self.used_frames += 1;
            self.next_hint = (idx + 1) % total;

            let pa = self.phys_base + idx * PAGE_SIZE;
            unsafe {
                write_bytes(pa as *mut u8, 0, PAGE_SIZE);
            }
            return Some(PhysAddr(pa));
        }

        None
    }

    fn dealloc_frame(&mut self, pa: PhysAddr) -> Result<(), FrameError> {
        if !pa.is_page_aligned() {
            return Err(FrameError::Unaligned);
        }
        let addr = pa.as_usize();
        if addr < self.phys_base {
            return Err(FrameError::OutOfRange);
        }
        let idx = (addr - self.phys_base) / PAGE_SIZE;
        if idx >= self.total_frames {
            return Err(FrameError::OutOfRange);
        }
        if !Self::get_bit(&self.usable_bits, idx) {
            return Err(FrameError::Reserved);
        }
        if Self::get_bit(&self.free_bits, idx) {
            return Err(FrameError::AlreadyFree);
        }
        Self::set_bit(&mut self.free_bits, idx);
        self.free_frames += 1;
        self.used_frames = self.used_frames.saturating_sub(1);
        if idx < self.next_hint {
            self.next_hint = idx;
        }
        Ok(())
    }

    fn stats(&self) -> FrameStats {
        let managed = self.free_frames + self.used_frames;
        FrameStats {
            phys_base: self.phys_base,
            phys_end: self.phys_base.saturating_add(self.total_frames * PAGE_SIZE),
            total_frames: self.total_frames,
            free_frames: self.free_frames,
            used_frames: self.used_frames,
            reserved_frames: self.total_frames.saturating_sub(managed),
        }
    }
}

static FRAME_ALLOC: SpinLock<BitmapAllocator> = SpinLock::new(BitmapAllocator::new());

#[inline]
const fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

#[inline]
const fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}

/// Initializes the 4 KiB physical frame allocator from `BootInfo`.
pub fn init(boot_info: &BootInfo, heap_base: usize, heap_size: usize, sp: usize) {
    FRAME_ALLOC.lock().init(boot_info, heap_base, heap_size, sp);
}

/// Allocates a single zeroed 4 KiB physical frame.
pub fn alloc_frame() -> Option<PhysAddr> {
    FRAME_ALLOC.lock().alloc_frame()
}

/// Releases a previously allocated 4 KiB physical frame.
pub fn dealloc_frame(pa: PhysAddr) -> Result<(), FrameError> {
    FRAME_ALLOC.lock().dealloc_frame(pa)
}

/// Returns current physical frame allocator telemetry.
pub fn stats() -> FrameStats {
    FRAME_ALLOC.lock().stats()
}
