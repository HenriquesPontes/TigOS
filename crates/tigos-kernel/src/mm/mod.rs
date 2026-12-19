pub mod frame;
pub mod mmu;

use core::alloc::{GlobalAlloc, Layout};
use core::arch::asm;
use core::ptr::null_mut;

use tigos_abi::{BootInfo, MemoryKind};

use crate::sync::SpinLock;

const MAX_HEAP_SIZE: usize = 16 * 1024 * 1024; // 16 MiB initial kernel heap
const MIN_ALIGN: usize = 16;

#[repr(C)]
struct FreeNode {
    size: usize,
    next: *mut FreeNode,
}

struct FreeListHeap {
    head: *mut FreeNode,
    base: usize,
    capacity: usize,
    used: usize,
    total_usable_ram: usize,
}

unsafe impl Send for FreeListHeap {}

impl FreeListHeap {
    const fn empty() -> Self {
        Self {
            head: null_mut(),
            base: 0,
            capacity: 0,
            used: 0,
            total_usable_ram: 0,
        }
    }

    unsafe fn init(&mut self, base: usize, size: usize, total_usable_ram: usize) {
        let aligned_base = align_up(base, MIN_ALIGN);
        let diff = aligned_base.saturating_sub(base);
        let usable = size.saturating_sub(diff) & !(MIN_ALIGN - 1);
        if usable < core::mem::size_of::<FreeNode>() {
            return;
        }
        let node = aligned_base as *mut FreeNode;
        (*node).size = usable;
        (*node).next = null_mut();
        self.head = node;
        self.base = aligned_base;
        self.capacity = usable;
        self.used = 0;
        self.total_usable_ram = total_usable_ram;
    }

    unsafe fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let size = layout.size().max(core::mem::size_of::<FreeNode>());
        let align = layout.align().max(MIN_ALIGN);

        let mut prev: *mut FreeNode = null_mut();
        let mut curr = self.head;

        while !curr.is_null() {
            let block_start = curr as usize;
            let block_size = (*curr).size;
            let block_end = block_start + block_size;

            let alloc_start = match checked_align_up(block_start, align) {
                Some(v) => v,
                None => {
                    prev = curr;
                    curr = (*curr).next;
                    continue;
                }
            };
            let front_pad = alloc_start - block_start;
            let alloc_size = match checked_align_up(size, MIN_ALIGN) {
                Some(v) => v,
                None => return null_mut(),
            };

            // If front_pad is non-zero, it must be large enough to hold a FreeNode,
            // or else we bump alloc_start forward enough to fit a FreeNode.
            let (final_alloc_start, actual_front_pad) = if front_pad == 0 {
                (alloc_start, 0)
            } else if front_pad >= core::mem::size_of::<FreeNode>() {
                (alloc_start, front_pad)
            } else {
                let bumped = match checked_align_up(block_start.saturating_add(core::mem::size_of::<FreeNode>()), align) {
                    Some(v) => v,
                    None => {
                        prev = curr;
                        curr = (*curr).next;
                        continue;
                    }
                };
                (bumped, bumped - block_start)
            };

            let Some(final_alloc_end) = final_alloc_start.checked_add(alloc_size) else {
                prev = curr;
                curr = (*curr).next;
                continue;
            };

            if final_alloc_end <= block_end {
                let back_rem = block_end - final_alloc_end;
                let next_node = (*curr).next;

                let tail_node = if back_rem >= core::mem::size_of::<FreeNode>() {
                    let tail = final_alloc_end as *mut FreeNode;
                    (*tail).size = back_rem;
                    (*tail).next = next_node;
                    tail
                } else {
                    next_node
                };

                if actual_front_pad >= core::mem::size_of::<FreeNode>() {
                    (*curr).size = actual_front_pad;
                    (*curr).next = tail_node;
                } else if prev.is_null() {
                    self.head = tail_node;
                } else {
                    (*prev).next = tail_node;
                }

                let consumed = final_alloc_end - block_start
                    - if actual_front_pad >= core::mem::size_of::<FreeNode>() {
                        actual_front_pad
                    } else {
                        0
                    }
                    + if back_rem < core::mem::size_of::<FreeNode>() {
                        back_rem
                    } else {
                        0
                    };
                self.used += consumed;
                return final_alloc_start as *mut u8;
            }

            prev = curr;
            curr = (*curr).next;
        }

        null_mut()
    }

    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        if ptr.is_null() {
            return;
        }
        let size = align_up(
            layout.size().max(core::mem::size_of::<FreeNode>()),
            MIN_ALIGN,
        );
        let addr = ptr as usize;

        let new_node = addr as *mut FreeNode;
        (*new_node).size = size;

        // Insert sorted by address to enable coalescing.
        let mut prev: *mut FreeNode = null_mut();
        let mut curr = self.head;
        while !curr.is_null() && (curr as usize) < addr {
            prev = curr;
            curr = (*curr).next;
        }

        (*new_node).next = curr;
        if prev.is_null() {
            self.head = new_node;
        } else {
            (*prev).next = new_node;
        }

        // Coalesce with next
        if !curr.is_null() && (new_node as usize + (*new_node).size) == curr as usize {
            (*new_node).size += (*curr).size;
            (*new_node).next = (*curr).next;
        }

        // Coalesce with prev
        if !prev.is_null() && (prev as usize + (*prev).size) == new_node as usize {
            (*prev).size += (*new_node).size;
            (*prev).next = (*new_node).next;
        }

        self.used = self.used.saturating_sub(size);
    }
}

pub struct KernelAllocator {
    inner: SpinLock<FreeListHeap>,
}

impl KernelAllocator {
    pub const fn new() -> Self {
        Self {
            inner: SpinLock::new(FreeListHeap::empty()),
        }
    }
}

unsafe impl GlobalAlloc for KernelAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.inner.lock().alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.inner.lock().dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: KernelAllocator = KernelAllocator::new();

#[derive(Copy, Clone, Debug)]
pub struct MemoryStats {
    pub total_usable_ram: usize,
    pub heap_base: usize,
    pub heap_capacity: usize,
    pub heap_used: usize,
}

pub fn stats() -> MemoryStats {
    let heap = ALLOCATOR.inner.lock();
    MemoryStats {
        total_usable_ram: heap.total_usable_ram,
        heap_base: heap.base,
        heap_capacity: heap.capacity,
        heap_used: heap.used,
    }
}

#[inline]
const fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

#[inline]
fn checked_align_up(addr: usize, align: usize) -> Option<usize> {
    let add = align.checked_sub(1)?;
    Some(addr.checked_add(add)? & !add)
}

fn current_sp() -> usize {
    let sp: usize;
    unsafe {
        asm!("mov {0}, sp", out(reg) sp, options(nomem, nostack, preserves_flags));
    }
    sp
}

fn trim_avoiding(start: usize, end: usize, avoid_start: usize, avoid_end: usize) -> (usize, usize) {
    if avoid_end <= start || avoid_start >= end {
        return (start, end);
    }
    let left_len = avoid_start.saturating_sub(start);
    let right_len = end.saturating_sub(avoid_end);
    if left_len >= right_len {
        (start, avoid_start.min(end))
    } else {
        (avoid_end.max(start), end)
    }
}

/// Initializes the kernel heap from the largest safe `Usable` region in `BootInfo`.
pub fn init(boot_info: &BootInfo) {
    let sp = current_sp();
    let sp_guard_start = sp.saturating_sub(1024 * 1024);
    let sp_guard_end = sp.saturating_add(1024 * 1024);

    let img_start = boot_info.image_base;
    let img_end = boot_info.image_base.saturating_add(boot_info.image_size);

    let fb_start = boot_info.framebuffer.base;
    let fb_end = boot_info
        .framebuffer
        .base
        .saturating_add(boot_info.framebuffer.size);

    let mut total_usable: usize = 0;
    let mut best_start: usize = 0;
    let mut best_len: usize = 0;

    for region in boot_info.memory_map.as_slice() {
        if region.kind != MemoryKind::Usable {
            continue;
        }
        total_usable = total_usable.saturating_add(region.size);

        // Never place heap below 1 MiB.
        let mut s = region.start.max(0x10_0000);
        let mut e = region.start.saturating_add(region.size);
        if e <= s {
            continue;
        }

        // Avoid active stack, loaded EFI image, and framebuffer.
        (s, e) = trim_avoiding(s, e, sp_guard_start, sp_guard_end);
        if img_end > img_start {
            (s, e) = trim_avoiding(s, e, img_start, img_end);
        }
        if fb_end > fb_start {
            (s, e) = trim_avoiding(s, e, fb_start, fb_end);
        }

        let len = e.saturating_sub(s);
        if len > best_len {
            best_start = s;
            best_len = len;
        }
    }

    let heap_size = best_len.min(MAX_HEAP_SIZE);
    let aligned_heap_base = align_up(best_start, MIN_ALIGN);
    let aligned_heap_size = heap_size.saturating_sub(aligned_heap_base.saturating_sub(best_start))
        & !(MIN_ALIGN - 1);

    unsafe {
        ALLOCATOR
            .inner
            .lock()
            .init(aligned_heap_base, aligned_heap_size, total_usable);
    }

    // Initialize 4 KiB physical frame allocator (excluding heap, image, stack guard, and framebuffer).
    frame::init(boot_info, aligned_heap_base, aligned_heap_size, sp);

    // Build and activate kernel-owned AArch64 4-level page tables (TTBR0_EL1 + TTBR1_EL1).
    mmu::init(boot_info).expect("AArch64 MMU initialization failed");
}
