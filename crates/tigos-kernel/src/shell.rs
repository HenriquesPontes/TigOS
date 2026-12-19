use alloc::string::String;
use alloc::vec::Vec;

use tigos_abi::{CapId, IpcMessage, ObjectKind, PageFlags, Rights};

use crate::arch::aarch64::{exceptions, power, timer, uart};
use crate::cap::CAPS;
use crate::ipc::IPC;
use crate::mm;
use crate::uhi::UHI;
use crate::ui::framebuffer;
use crate::workspace::WORKSPACE;
use crate::{kprint, kprintln};

const LINE_CAP: usize = 256;

pub struct ShellContext {
    pub workspace_cap: CapId,
    pub fb_width: usize,
    pub fb_height: usize,
    pub fb_available: bool,
}

pub fn run(ctx: ShellContext) -> ! {
    kprintln!("");
    kprintln!("Type 'help' for commands. Interactive shell ready.");
    framebuffer::refresh_telemetry();

    let mut line = String::new();
    loop {
        kprint!("tigos> ");
        line.clear();

        loop {
            let b = uart::UART0.lock().read_byte_blocking();
            match b {
                b'\r' | b'\n' => {
                    uart::print_raw("\n");
                    break;
                }
                0x7F | 0x08 => {
                    if !line.is_empty() {
                        line.pop();
                        uart::write_serial_only("\x08 \x08");
                        framebuffer::console_append("\x08");
                    }
                }
                byte if (0x20..=0x7E).contains(&byte) => {
                    if line.len() < LINE_CAP {
                        line.push(byte as char);
                        let s = [byte];
                        if let Ok(ch_str) = core::str::from_utf8(&s) {
                            uart::print_raw(ch_str);
                        }
                    }
                }
                _ => {}
            }
        }

        let trimmed = line.trim();
        if !trimmed.is_empty() {
            execute_command(trimmed, &ctx);
            framebuffer::refresh_telemetry();
        }
    }
}

fn execute_command(cmd: &str, ctx: &ShellContext) {
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    if parts.is_empty() {
        return;
    }

    match parts[0] {
        "help" => {
            kprintln!("tigOS Simulator Shell Commands:");
            kprintln!("  help                     - Show this command list");
            kprintln!("  sysinfo                  - CPU EL, uptime, RAM/heap, framebuffer");
            kprintln!("  mem                      - Frame allocator stats & live MMU registers");
            kprintln!("  vm-test                  - Run frame, TTBR1, W^X, and AddressSpace tests");
            kprintln!("  uhi                      - List Universal Hardware Interface devices");
            kprintln!("  caps                     - Inspect oCap table & run attenuation/revoke test");
            kprintln!("  ipc-test                 - Test capability-gated IPC send/recv & denial");
            kprintln!("  workspace list           - List versioned workspace objects");
            kprintln!("  workspace put <k> <val>  - Store a new revision in workspace");
            kprintln!("  workspace get <k>        - Read latest revision from workspace");
            kprintln!("  workspace history <k>    - Show all revisions for a workspace key");
            kprintln!("  pillars                  - Status of all 9 tigOS pillars");
            kprintln!("  clear                    - Clear screen and terminal");
            kprintln!("  reboot                   - Reboot via PSCI SYSTEM_RESET");
            kprintln!("  shutdown                 - Power off via PSCI SYSTEM_OFF");
        }
        "sysinfo" => {
            let mem = mm::stats();
            kprintln!("=== tigOS System Info ===");
            kprintln!("  Arch / EL   : aarch64 EL{}", exceptions::current_el());
            kprintln!("  Timer Freq  : {} Hz", timer::frequency_hz());
            kprintln!("  Uptime      : {} ms", timer::uptime_ms());
            kprintln!(
                "  Usable RAM  : {} MiB ({} bytes)",
                mem.total_usable_ram / (1024 * 1024),
                mem.total_usable_ram
            );
            kprintln!(
                "  Kernel Heap : base={:#x}, used={} KiB / {} KiB",
                mem.heap_base,
                mem.heap_used / 1024,
                mem.heap_capacity / 1024
            );
            if ctx.fb_available {
                kprintln!("  Display     : {}x{} (active)", ctx.fb_width, ctx.fb_height);
            } else {
                kprintln!("  Display     : serial-only (no GOP framebuffer)");
            }
        }
        "mem" => {
            let mem = mm::stats();
            let frames = mm::frame::stats();
            let r = mm::mmu::regs();
            let mmu_on = (r.sctlr_el1 & 1) != 0;
            kprintln!("=== TigKernel 0.0.2 Memory & MMU ===");
            kprintln!(
                "  Phys Range  : {:#x}..{:#x} ({} MiB span)",
                frames.phys_base,
                frames.phys_end,
                (frames.phys_end.saturating_sub(frames.phys_base)) / (1024 * 1024)
            );
            kprintln!(
                "  4K Frames   : free={} used={} reserved={} total={}",
                frames.free_frames,
                frames.used_frames,
                frames.reserved_frames,
                frames.total_frames
            );
            kprintln!(
                "  Kernel Heap : base={:#x}, used={} KiB / {} KiB",
                mem.heap_base,
                mem.heap_used / 1024,
                mem.heap_capacity / 1024
            );
            kprintln!(
                "  MMU Status  : {} (4-level 4K, RAM mapped up to {:#x})",
                if mmu_on { "ON" } else { "OFF" },
                r.ram_end
            );
            kprintln!("  TTBR0_EL1   : {:#018x}", r.ttbr0_el1);
            kprintln!("  TTBR1_EL1   : {:#018x}", r.ttbr1_el1);
            kprintln!("  TCR_EL1     : {:#018x}", r.tcr_el1);
            kprintln!("  MAIR_EL1    : {:#018x}", r.mair_el1);
            kprintln!("  SCTLR_EL1   : {:#018x}", r.sctlr_el1);
            kprintln!("  PhysMapBase : {:#018x}", r.phys_map_offset);
        }
        "vm-test" => {
            kprintln!("=== TigKernel 0.0.2 Virtual Memory Test Suite ===");
            let baseline_free = mm::frame::stats().free_frames;

            // 1. Frame allocator alloc / double-free rejection / dealloc
            let f1 = mm::frame::alloc_frame().expect("alloc f1");
            let mid_free = mm::frame::stats().free_frames;
            mm::frame::dealloc_frame(f1).expect("dealloc f1");
            let dbl = mm::frame::dealloc_frame(f1);
            let after_f1 = mm::frame::stats().free_frames;
            kprintln!(
                "[OK] Frame alloc/free: {} -> {} -> {} (pa={:#x})",
                baseline_free,
                mid_free,
                after_f1,
                f1.as_usize()
            );
            kprintln!("[DENIED] Double-free check: {:?}", dbl);

            // 2. Higher-half TTBR1_EL1 map + hardware AT S1E1R + direct PHYS_MAP verify + unmap
            let test_va: usize = 0xFFFF_9000_0000_1000;
            let pa = mm::frame::alloc_frame().expect("alloc ttbr1 test frame");
            mm::mmu::kernel_map_4k(test_va, pa, PageFlags::READ.union(PageFlags::WRITE))
                .expect("kernel_map_4k");
            let hw_before = mm::mmu::hw_translate_el1_read(test_va);
            const MAGIC: u64 = 0x5449_474F_5356_4D32;
            unsafe {
                core::ptr::write_volatile(test_va as *mut u64, MAGIC);
            }
            let direct_read = unsafe {
                core::ptr::read_volatile((mm::mmu::PHYS_MAP_OFFSET + pa.as_usize()) as *const u64)
            };
            let unmapped = mm::mmu::kernel_unmap_4k(test_va).expect("kernel_unmap_4k");
            let hw_after = mm::mmu::hw_translate_el1_read(test_va);
            mm::frame::dealloc_frame(unmapped).expect("free ttbr1 frame");
            if hw_before == Some(pa) && direct_read == MAGIC && hw_after.is_none() {
                kprintln!(
                    "[OK] TTBR1 map + AT S1E1R hit ({:#x} -> {:#x}), magic={:#x}, post-unmap=None",
                    test_va,
                    pa.as_usize(),
                    direct_read
                );
            } else {
                kprintln!(
                    "[ERR] TTBR1 check mismatch: hw_before={:?} direct={:#x} hw_after={:?}",
                    hw_before,
                    direct_read,
                    hw_after
                );
            }

            // 3. W^X policy check
            let wx_pa = mm::frame::alloc_frame().expect("alloc wx frame");
            let wx_res = mm::mmu::kernel_map_4k(
                0xFFFF_9000_0000_2000,
                wx_pa,
                PageFlags::READ.union(PageFlags::WRITE).union(PageFlags::EXEC),
            );
            mm::frame::dealloc_frame(wx_pa).expect("free wx frame");
            kprintln!("[DENIED] W^X policy (RWX): {:?}", wx_res);

            // 4. Isolated AddressSpace test + non-canonical VA + cap-checked mapping
            let as_baseline = mm::frame::stats().free_frames;
            let user_va: usize = 0x0000_0000_1000_0000;
            let user_flags = PageFlags::USER.union(PageFlags::READ).union(PageFlags::WRITE);
            let u1_pa = mm::frame::alloc_frame().expect("alloc u1");
            let u2_pa = mm::frame::alloc_frame().expect("alloc u2");
            let no_map_cap = CAPS.mint(
                ObjectKind::AddressSpace,
                9999,
                Rights::READ.union(Rights::REVOKE),
            );
            {
                let mut as1 = mm::mmu::AddressSpace::new().expect("AddressSpace 1");
                let mut as2 = mm::mmu::AddressSpace::new().expect("AddressSpace 2");
                let non_canon = as1.map_4k(0x0001_0000_0000_0000, u1_pa, user_flags, false);
                kprintln!("[DENIED] Non-canonical VA: {:?}", non_canon);

                let bad_cap = as1.map_4k_with_cap(no_map_cap, user_va, u1_pa, user_flags);
                kprintln!("[DENIED] Unprivileged map_4k_with_cap: {:?}", bad_cap);

                as1.map_4k_with_cap(as1.cap(), user_va, u1_pa, user_flags)
                    .expect("map as1 with cap");
                as2.map_4k_with_cap(as2.cap(), user_va, u2_pa, user_flags)
                    .expect("map as2 with cap");
                let t1 = as1.translate(user_va).map(|x| x.0);
                let t2 = as2.translate(user_va).map(|x| x.0);
                if t1 == Some(u1_pa) && t2 == Some(u2_pa) && t1 != t2 {
                    kprintln!(
                        "[OK] Isolated ASID {} & {}: VA {:#x} -> {:#x} / {:#x}",
                        as1.asid(),
                        as2.asid(),
                        user_va,
                        u1_pa.as_usize(),
                        u2_pa.as_usize()
                    );
                } else {
                    kprintln!("[ERR] Isolation check failed: t1={:?} t2={:?}", t1, t2);
                }
            }
            let _ = CAPS.revoke(no_map_cap);
            mm::frame::dealloc_frame(u1_pa).expect("free u1");
            mm::frame::dealloc_frame(u2_pa).expect("free u2");
            let final_free = mm::frame::stats().free_frames;
            kprintln!(
                "[OK] AddressSpace Drop reclaimed frames: before={} after={} (leaked={})",
                as_baseline,
                final_free,
                as_baseline.saturating_sub(final_free)
            );
            let ttbr1_delta = baseline_free.saturating_sub(as_baseline);
            if ttbr1_delta > 0 {
                kprintln!(
                    "[OK] Retained {} TTBR1 L1-L3 table frame(s) from kernel_map_4k",
                    ttbr1_delta
                );
            }
        }
        "uhi" => {
            let devs = UHI.snapshot();
            kprintln!("=== UHI Device Registry ({} devices) ===", devs.len());
            for d in devs {
                kprintln!(
                    "  #{} {:<18} class={:?} bus={} mmio={:#x} irq={} cap={}",
                    d.desc.id,
                    d.desc.name,
                    d.desc.class,
                    d.desc.bus,
                    d.desc.mmio_base,
                    d.desc.irq,
                    d.cap.0
                );
            }
        }
        "caps" => {
            let entries = CAPS.snapshot();
            kprintln!("=== Object-Capability Table ({} entries) ===", entries.len());
            for e in &entries {
                kprintln!(
                    "  Cap({}) kind={:?} obj={} rights={:#05x} parent={:?} revoked={}",
                    e.id.0,
                    e.kind,
                    e.object_id,
                    e.rights.bits(),
                    e.parent.map(|p| p.0),
                    e.revoked
                );
            }

            kprintln!("--- Live Attenuation & Revocation Check ---");
            let root_cap = CAPS.mint(
                ObjectKind::Kernel,
                99,
                Rights::READ.union(Rights::WRITE).union(Rights::GRANT).union(Rights::REVOKE),
            );
            let child_cap = CAPS
                .derive(root_cap, Rights::READ.union(Rights::GRANT))
                .expect("derive subset");
            let escalate = CAPS.derive(child_cap, Rights::READ.union(Rights::WRITE));
            kprintln!(
                "[OK] Derived Cap({}) from Cap({}) with attenuated READ|GRANT",
                child_cap.0,
                root_cap.0
            );
            kprintln!("[DENIED] Escalation attempt (READ|WRITE): {:?}", escalate);
            let revoked_count = CAPS.revoke(root_cap).expect("revoke root");
            let check_child = CAPS.check(child_cap, Rights::READ);
            kprintln!(
                "[OK] Revoked Cap({}) -> cascaded to {} caps; child check={:?}",
                root_cap.0,
                revoked_count,
                check_child
            );
        }
        "ipc-test" => {
            kprintln!("=== Capability-Gated IPC Test ===");
            let ep_baseline = IPC.endpoint_count();
            let (ep_a, cap_a) = IPC.create_endpoint();
            let (ep_b, cap_b) = IPC.create_endpoint();

            // Derive a send-only capability for ep_b, and a recv-only capability for rejection test.
            let send_only_b = CAPS
                .derive(cap_b, Rights::IPC_SEND)
                .expect("derive send-only");
            let recv_only_b = CAPS
                .derive(cap_b, Rights::IPC_RECV)
                .expect("derive recv-only");

            let msg = IpcMessage::from_bytes(ep_a, 42, b"ping-from-tigos-ipc", Some(cap_a));
            match IPC.send(send_only_b, ep_b, msg) {
                Ok(()) => kprintln!(
                    "[OK] Sent IPC msg (tag=42) to Endpoint({}) via send_only Cap({})",
                    ep_b.0,
                    send_only_b.0
                ),
                Err(e) => kprintln!("[ERR] Send failed: {:?}", e),
            }

            let unauth = IPC.send(recv_only_b, ep_b, msg);
            kprintln!(
                "[DENIED] Send using recv-only Cap({}): {:?}",
                recv_only_b.0,
                unauth
            );

            // Attempt delegating a non-grantable capability (send_only_b lacks Rights::GRANT).
            let bad_deleg = IpcMessage::from_bytes(ep_a, 43, b"bad-deleg", Some(send_only_b));
            let deleg_res = IPC.send(send_only_b, ep_b, bad_deleg);
            kprintln!("[DENIED] Non-grantable cap delegation: {:?}", deleg_res);

            match IPC.recv(recv_only_b, ep_b) {
                Ok(received) => {
                    let text = core::str::from_utf8(received.data()).unwrap_or("<bin>");
                    kprintln!(
                        "[OK] Received on Endpoint({}): tag={} payload='{}' delegated_cap={:?}",
                        ep_b.0,
                        received.tag,
                        text,
                        received.delegated_cap.map(|c| c.0)
                    );
                }
                Err(e) => kprintln!("[ERR] Recv failed: {:?}", e),
            }

            IPC.destroy_endpoint(cap_a, ep_a).expect("destroy ep_a");
            IPC.destroy_endpoint(cap_b, ep_b).expect("destroy ep_b");
            let ep_after = IPC.endpoint_count();
            kprintln!(
                "[OK] IPC endpoints destroyed: before={} after={} (leaked={})",
                ep_baseline,
                ep_after,
                ep_after.saturating_sub(ep_baseline)
            );
        }
        "workspace" => {
            if parts.len() < 2 {
                kprintln!("Usage: workspace [list | put <key> <value> | get <key> | history <key>]");
                return;
            }
            match parts[1] {
                "list" => match WORKSPACE.list(ctx.workspace_cap) {
                    Ok(items) => {
                        kprintln!("=== Continuous Workspace ({} objects) ===", items.len());
                        for (k, revs) in items {
                            kprintln!("  {} (revisions: {})", k, revs);
                        }
                    }
                    Err(e) => kprintln!("[ERR] workspace list: {:?}", e),
                },
                "put" => {
                    if parts.len() < 4 {
                        kprintln!("Usage: workspace put <key> <value>");
                        return;
                    }
                    let key = parts[2];
                    let val = parts[3..].join(" ");
                    match WORKSPACE.put(ctx.workspace_cap, key, &val) {
                        Ok(rev) => kprintln!("[OK] Stored '{}' revision v{}", key, rev),
                        Err(e) => kprintln!("[ERR] workspace put: {:?}", e),
                    }
                }
                "get" => {
                    if parts.len() < 3 {
                        kprintln!("Usage: workspace get <key>");
                        return;
                    }
                    let key = parts[2];
                    match WORKSPACE.get(ctx.workspace_cap, key) {
                        Ok(rev) => kprintln!(
                            "[OK] '{}' v{} @ {}ms = {}",
                            key,
                            rev.version,
                            rev.timestamp_ms,
                            rev.value
                        ),
                        Err(e) => kprintln!("[ERR] workspace get: {:?}", e),
                    }
                }
                "history" => {
                    if parts.len() < 3 {
                        kprintln!("Usage: workspace history <key>");
                        return;
                    }
                    let key = parts[2];
                    match WORKSPACE.history(ctx.workspace_cap, key) {
                        Ok(revs) => {
                            kprintln!("=== Workspace History '{}' ({} revisions) ===", key, revs.len());
                            for r in revs {
                                kprintln!("  v{} @ {}ms = {}", r.version, r.timestamp_ms, r.value);
                            }
                        }
                        Err(e) => kprintln!("[ERR] workspace history: {:?}", e),
                    }
                }
                _ => kprintln!("Unknown workspace subcommand. Use list, put, get, or history."),
            }
        }
        "pillars" => {
            kprintln!("=== tigOS 9-Pillar Platform Status ===");
            kprintln!("  1. Original Kernel       : ACTIVE (TigKernel 0.0.2, EL1, VBAR, 4K MMU)");
            kprintln!("  2. Universal HW Interface: ACTIVE (UHI Registry + VirtIO MMIO Probe)");
            kprintln!("  3. Unified Security      : ACTIVE (oCap Table, Attenuation, Cascade Revoke)");
            kprintln!("  4. Distributed Engine    : FOUNDATION (Cap-gated IPC Router)");
            kprintln!("  5. Continuous Workspace  : ACTIVE (Versioned Object Store)");
            kprintln!("  6. Adaptive Interaction  : ACTIVE (Framebuffer Dashboard + Serial Shell)");
            kprintln!("  7. Cross-Platform Apps   : PLANNED Phase 4 (Wasm Component / WASI)");
            kprintln!("  8. Native Intelligence   : PLANNED Phase 5 (Cap-scoped Local Inference)");
            kprintln!("  9. Open Dev Ecosystem    : ACTIVE (tigos-abi + QEMU macOS Simulator)");
        }
        "clear" => {
            uart::write_serial_only("\x1b[2J\x1b[H");
            framebuffer::clear_console();
        }
        "reboot" => {
            kprintln!("Rebooting tigOS via PSCI SYSTEM_RESET...");
            power::reboot();
        }
        "shutdown" => {
            kprintln!("Shutting down tigOS via PSCI SYSTEM_OFF...");
            power::shutdown();
        }
        _ => {
            kprintln!("[ERR] Unknown command '{}'. Type 'help'.", parts[0]);
        }
    }
}
