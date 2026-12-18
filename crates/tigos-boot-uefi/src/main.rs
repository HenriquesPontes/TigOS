#![no_std]
#![no_main]

use core::ffi::c_void;
use core::ptr::null_mut;

use r_efi::efi::{
    self, Handle, MemoryDescriptor, Status, SystemTable, BOOT_SERVICES_CODE, BOOT_SERVICES_DATA,
    CONVENTIONAL_MEMORY, LOADER_CODE, LOADER_DATA,
};
use r_efi::protocols::graphics_output::{
    self, ModeInformation, Protocol as GopProtocol,
    PIXEL_BLUE_GREEN_RED_RESERVED_8_BIT_PER_COLOR, PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR,
};
use r_efi::protocols::loaded_image::{self, Protocol as LoadedImageProtocol};

use tigos_abi::{BootInfo, FramebufferInfo, MemoryKind, MemoryMap, MemoryRegion, PixelFormat};

const PAGE_SIZE: usize = 4096;

#[no_mangle]
pub extern "efiapi" fn efi_main(image_handle: Handle, system_table: *mut SystemTable) -> Status {
    let st = unsafe { &*system_table };
    let bs = unsafe { &*st.boot_services };

    let mut boot_info = BootInfo::empty();

    // 1. Record loaded image bounds so kernel heap avoids overwriting our code/data.
    let mut loaded_img_ptr: *mut c_void = null_mut();
    let mut loaded_guid = loaded_image::PROTOCOL_GUID;
    let status = (bs.handle_protocol)(image_handle, &mut loaded_guid, &mut loaded_img_ptr);
    if status == Status::SUCCESS && !loaded_img_ptr.is_null() {
        let li = unsafe { &*(loaded_img_ptr as *const LoadedImageProtocol) };
        boot_info.image_base = li.image_base as usize;
        boot_info.image_size = li.image_size as usize;
    }

    // 2. Locate UEFI Graphics Output Protocol (GOP) for ramfb / display framebuffer.
    boot_info.framebuffer = init_gop(bs);

    // 3. Fetch UEFI memory map and ExitBootServices.
    let mut map_size: usize = 0;
    let mut map_key: usize = 0;
    let mut desc_size: usize = 0;
    let mut desc_ver: u32 = 0;

    let _ = (bs.get_memory_map)(
        &mut map_size,
        null_mut(),
        &mut map_key,
        &mut desc_size,
        &mut desc_ver,
    );

    if desc_size == 0 {
        desc_size = core::mem::size_of::<MemoryDescriptor>();
    }
    let buf_capacity = map_size + desc_size * 16;
    let mut map_buf: *mut c_void = null_mut();
    let alloc_status = (bs.allocate_pool)(LOADER_DATA, buf_capacity, &mut map_buf);
    if alloc_status != Status::SUCCESS || map_buf.is_null() {
        return alloc_status;
    }

    for attempt in 0..3 {
        let mut current_size = buf_capacity;
        let status = (bs.get_memory_map)(
            &mut current_size,
            map_buf as *mut MemoryDescriptor,
            &mut map_key,
            &mut desc_size,
            &mut desc_ver,
        );
        if status != Status::SUCCESS {
            return status;
        }

        boot_info.memory_map = parse_memory_map(map_buf as *const u8, current_size, desc_size);

        let exit_status = (bs.exit_boot_services)(image_handle, map_key);
        if exit_status == Status::SUCCESS {
            tigos_kernel::kernel_main(boot_info);
        }
        if exit_status != Status::INVALID_PARAMETER || attempt == 2 {
            return exit_status;
        }
    }

    Status::ABORTED
}

fn init_gop(bs: &efi::BootServices) -> FramebufferInfo {
    let mut gop_ptr: *mut c_void = null_mut();
    let mut gop_guid = graphics_output::PROTOCOL_GUID;
    let status = (bs.locate_protocol)(&mut gop_guid, null_mut(), &mut gop_ptr);
    if status != Status::SUCCESS || gop_ptr.is_null() {
        return FramebufferInfo::empty();
    }

    let gop = unsafe { &mut *(gop_ptr as *mut GopProtocol) };
    let mode = unsafe { &*gop.mode };

    // Prefer a clean 1280x800 or 1024x768 linear framebuffer mode if available.
    let mut best_mode: Option<u32> = None;
    let mut best_score: u64 = 0;

    for m in 0..mode.max_mode {
        let mut info_size: usize = 0;
        let mut info_ptr: *mut ModeInformation = null_mut();
        let q_status = (gop.query_mode)(gop_ptr as *mut GopProtocol, m, &mut info_size, &mut info_ptr);
        if q_status != Status::SUCCESS || info_ptr.is_null() {
            continue;
        }
        let info = unsafe { &*info_ptr };
        let supported_fmt = info.pixel_format == PIXEL_BLUE_GREEN_RED_RESERVED_8_BIT_PER_COLOR
            || info.pixel_format == PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR;
        if !supported_fmt {
            continue;
        }

        let score = if info.horizontal_resolution == 1280 && info.vertical_resolution == 800 {
            10_000
        } else if info.horizontal_resolution == 1024 && info.vertical_resolution == 768 {
            9_000
        } else if info.horizontal_resolution == 1280 && info.vertical_resolution == 720 {
            8_000
        } else if info.horizontal_resolution <= 1600 && info.vertical_resolution <= 1050 {
            (info.horizontal_resolution as u64) + (info.vertical_resolution as u64)
        } else {
            100
        };

        if score > best_score {
            best_score = score;
            best_mode = Some(m);
        }
    }

    if let Some(target_mode) = best_mode {
        if target_mode != mode.mode {
            let _ = (gop.set_mode)(gop_ptr as *mut GopProtocol, target_mode);
        }
    }

    let mode = unsafe { &*gop.mode };
    if mode.info.is_null() || mode.frame_buffer_base == 0 {
        return FramebufferInfo::empty();
    }

    let info = unsafe { &*mode.info };
    let format = match info.pixel_format {
        PIXEL_BLUE_GREEN_RED_RESERVED_8_BIT_PER_COLOR => PixelFormat::Bgrx,
        PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR => PixelFormat::Rgbx,
        _ => return FramebufferInfo::empty(),
    };

    FramebufferInfo {
        base: mode.frame_buffer_base as usize,
        size: mode.frame_buffer_size,
        width: info.horizontal_resolution as usize,
        height: info.vertical_resolution as usize,
        stride: info.pixels_per_scan_line as usize,
        format,
    }
}

fn classify_memory(ty: u32) -> MemoryKind {
    if ty == CONVENTIONAL_MEMORY {
        MemoryKind::Usable
    } else if ty == LOADER_CODE
        || ty == LOADER_DATA
        || ty == BOOT_SERVICES_CODE
        || ty == BOOT_SERVICES_DATA
    {
        MemoryKind::Bootloader
    } else {
        MemoryKind::Reserved
    }
}

fn parse_memory_map(buf: *const u8, map_size: usize, desc_size: usize) -> MemoryMap {
    let mut out = MemoryMap::empty();
    if desc_size == 0 {
        return out;
    }

    let mut offset = 0usize;
    while offset + desc_size <= map_size {
        let desc = unsafe { &*(buf.add(offset) as *const MemoryDescriptor) };
        let start = desc.physical_start as usize;
        let size = (desc.number_of_pages as usize).saturating_mul(PAGE_SIZE);
        let kind = classify_memory(desc.r#type);

        if size > 0 {
            if out.count > 0 {
                let prev = &mut out.regions[out.count - 1];
                if prev.kind == kind && prev.start.saturating_add(prev.size) == start {
                    prev.size = prev.size.saturating_add(size);
                    offset += desc_size;
                    continue;
                }
            }
            out.push(MemoryRegion { start, size, kind });
        }

        offset += desc_size;
    }

    out
}
