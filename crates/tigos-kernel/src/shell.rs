use alloc::string::String;
use alloc::vec::Vec;

use tigos_abi::{CapId, IpcMessage, ObjectKind, Rights};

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
            kprintln!("  uhi                      - List Universal Hardware Interface devices");
            kprintln!("  caps                     - Inspect oCap table & run attenuation/revoke test");
            kprintln!("  ipc-test                 - Test capability-gated IPC send/recv & denial");
            kprintln!("  workspace list           - List versioned workspace objects");
            kprintln!("  workspace put <k> <val>  - Store a new revision in workspace");
            kprintln!("  workspace get <k>        - Read latest revision from workspace");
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

            let _ = CAPS.revoke(cap_a);
            let _ = CAPS.revoke(cap_b);
        }
        "workspace" => {
            if parts.len() < 2 {
                kprintln!("Usage: workspace [list | put <key> <value> | get <key>]");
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
                _ => kprintln!("Unknown workspace subcommand. Use list, put, or get."),
            }
        }
        "pillars" => {
            kprintln!("=== tigOS 9-Pillar Platform Status ===");
            kprintln!("  1. Original Kernel       : ACTIVE (no_std Rust, AArch64 EL1, VBAR, Heap)");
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
