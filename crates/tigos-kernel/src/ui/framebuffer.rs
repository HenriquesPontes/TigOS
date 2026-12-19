use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use core::ptr::write_volatile;

use tigos_abi::{FramebufferInfo, PixelFormat};

use crate::arch::aarch64::{exceptions, timer};
use crate::cap::CAPS;
use crate::ipc::IPC;
use crate::mm;
use crate::sync::SpinLock;
use crate::uhi::UHI;
use crate::ui::font::{glyph, FONT_HEIGHT, FONT_WIDTH};
use crate::workspace::WORKSPACE;

const BG_DARK: u32 = 0x0D11_17;
const BG_HEADER: u32 = 0x161B_22;
const BG_PANEL: u32 = 0x1218_21;
const BORDER_COLOR: u32 = 0x3036_3D;
const ACCENT_CYAN: u32 = 0x39C5_BB;
const ACCENT_BLUE: u32 = 0x58A6_FF;
const ACCENT_GREEN: u32 = 0x3FB9_50;
const TEXT_PRIMARY: u32 = 0xE6ED_F3;
const TEXT_MUTED: u32 = 0x8B94_9E;

const HEADER_H: usize = 44;
const PADDING: usize = 14;
const MAX_LOG_LINES: usize = 40;

struct UiState {
    fb: FramebufferInfo,
    lines: VecDeque<String>,
    current_line: String,
    dirty_console: bool,
}

impl UiState {
    const fn new() -> Self {
        Self {
            fb: FramebufferInfo::empty(),
            lines: VecDeque::new(),
            current_line: String::new(),
            dirty_console: false,
        }
    }

    fn encode_rgb(&self, rgb: u32) -> u32 {
        let r = (rgb >> 16) & 0xFF;
        let g = (rgb >> 8) & 0xFF;
        let b = rgb & 0xFF;
        match self.fb.format {
            PixelFormat::Bgrx => (r << 16) | (g << 8) | b,
            PixelFormat::Rgbx => (b << 16) | (g << 8) | r,
        }
    }

    #[inline]
    fn put_pixel_encoded(&self, x: usize, y: usize, encoded: u32) {
        if x >= self.fb.width || y >= self.fb.height {
            return;
        }
        let offset = y * self.fb.stride + x;
        unsafe {
            let ptr = (self.fb.base as *mut u32).add(offset);
            write_volatile(ptr, encoded);
        }
    }

    fn fill_rect(&self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        if !self.fb.is_available() {
            return;
        }
        let encoded = self.encode_rgb(rgb);
        let x_end = (x + w).min(self.fb.width);
        let y_end = (y + h).min(self.fb.height);
        for py in y..y_end {
            let row_base = py * self.fb.stride;
            for px in x..x_end {
                unsafe {
                    let ptr = (self.fb.base as *mut u32).add(row_base + px);
                    write_volatile(ptr, encoded);
                }
            }
        }
    }

    fn draw_border(&self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        if w < 2 || h < 2 {
            return;
        }
        self.fill_rect(x, y, w, 1, rgb);
        self.fill_rect(x, y + h - 1, w, 1, rgb);
        self.fill_rect(x, y, 1, h, rgb);
        self.fill_rect(x + w - 1, y, 1, h, rgb);
    }

    fn draw_char(&self, x: usize, y: usize, ch: u8, fg_rgb: u32, bg_rgb: u32) {
        if !self.fb.is_available() {
            return;
        }
        let fg = self.encode_rgb(fg_rgb);
        let bg = self.encode_rgb(bg_rgb);
        let bitmap = glyph(ch);
        for (row, bits) in bitmap.iter().enumerate() {
            let py = y + row;
            if py >= self.fb.height {
                break;
            }
            for col in 0..FONT_WIDTH {
                let px = x + col;
                if px >= self.fb.width {
                    break;
                }
                let on = (bits & (0x80 >> col)) != 0;
                self.put_pixel_encoded(px, py, if on { fg } else { bg });
            }
        }
    }

    fn draw_str(&self, x: usize, y: usize, text: &str, fg: u32, bg: u32, max_chars: usize) {
        for (i, b) in text.bytes().take(max_chars).enumerate() {
            self.draw_char(x + i * FONT_WIDTH, y, b, fg, bg);
        }
    }

    fn layout(&self) -> (usize, usize, usize, usize, usize, usize) {
        let w = self.fb.width;
        let h = self.fb.height;
        let left_w = ((w * 38) / 100).max(260).min(420);
        let panel_y = HEADER_H + PADDING;
        let panel_h = h.saturating_sub(panel_y + PADDING);
        let right_x = PADDING + left_w + PADDING;
        let right_w = w.saturating_sub(right_x + PADDING);
        (PADDING, panel_y, left_w, panel_h, right_x, right_w)
    }

    fn render_chrome_and_telemetry(&self) {
        if !self.fb.is_available() {
            return;
        }

        // Header bar
        self.fill_rect(0, 0, self.fb.width, HEADER_H, BG_HEADER);
        self.fill_rect(0, HEADER_H - 1, self.fb.width, 1, BORDER_COLOR);

        self.draw_str(
            PADDING,
            14,
            "tigOS | TigKernel 0.0.2 | AArch64 MMU",
            TEXT_PRIMARY,
            BG_HEADER,
            80,
        );

        // Security badge on right side of header
        let badge_text = "oCap Active";
        let badge_w = badge_text.len() * FONT_WIDTH + 20;
        let badge_x = self.fb.width.saturating_sub(badge_w + PADDING);
        self.fill_rect(badge_x, 8, badge_w, 28, 0x132D_1F);
        self.draw_border(badge_x, 8, badge_w, 28, ACCENT_GREEN);
        self.draw_str(badge_x + 10, 14, badge_text, ACCENT_GREEN, 0x132D_1F, 20);

        let (lx, py, lw, ph, rx, rw) = self.layout();

        // Left Telemetry Panel
        self.fill_rect(lx, py, lw, ph, BG_PANEL);
        self.draw_border(lx, py, lw, ph, BORDER_COLOR);
        self.render_telemetry_contents(lx, py, lw, ph);

        // Right Console Panel frame
        self.fill_rect(rx, py, rw, ph, BG_PANEL);
        self.draw_border(rx, py, rw, ph, BORDER_COLOR);
        self.draw_str(
            rx + 12,
            py + 10,
            "INTERACTIVE KERNEL CONSOLE (UART0)",
            ACCENT_CYAN,
            BG_PANEL,
            rw.saturating_sub(24) / FONT_WIDTH,
        );
        self.fill_rect(rx + 1, py + 32, rw.saturating_sub(2), 1, BORDER_COLOR);
    }

    fn render_telemetry_contents(&self, lx: usize, py: usize, lw: usize, ph: usize) {
        let max_chars = lw.saturating_sub(24) / FONT_WIDTH;
        let tx = lx + 12;
        let mut ty = py + 10;

        self.draw_str(tx, ty, "SYSTEM TELEMETRY", ACCENT_CYAN, BG_PANEL, max_chars);
        self.fill_rect(lx + 1, py + 32, lw.saturating_sub(2), 1, BORDER_COLOR);
        ty += 32;

        let mem = mm::stats();
        let frames = mm::frame::stats();
        let (active_caps, total_caps) = CAPS.counts();
        let devs = UHI.snapshot();

        let info_lines = [
            format!("CPU Mode   : AArch64 EL{}", exceptions::current_el()),
            format!("Uptime     : {} ms", timer::uptime_ms()),
            format!("MMU        : 4K TTBR0/1 Active"),
            format!("Frames Free: {} / {} (4K)", frames.free_frames, frames.total_frames),
            format!(
                "Heap Used  : {} / {} KiB",
                mem.heap_used / 1024,
                mem.heap_capacity / 1024
            ),
            format!(
                "Display    : {}x{} {:?}",
                self.fb.width, self.fb.height, self.fb.format
            ),
            format!("Caps Active: {} (total {})", active_caps, total_caps),
            format!("IPC Endpts : {}", IPC.endpoint_count()),
            format!("Workspace  : {} objects", WORKSPACE.object_count()),
        ];

        for line in &info_lines {
            if ty + FONT_HEIGHT > py + ph - 10 {
                return;
            }
            self.fill_rect(tx, ty, lw.saturating_sub(24), FONT_HEIGHT, BG_PANEL);
            self.draw_str(tx, ty, line, TEXT_PRIMARY, BG_PANEL, max_chars);
            ty += 18;
        }

        ty += 10;
        if ty + 36 > py + ph {
            return;
        }
        self.draw_str(
            tx,
            ty,
            "UHI DISCOVERED DEVICES",
            ACCENT_BLUE,
            BG_PANEL,
            max_chars,
        );
        ty += 22;

        for dev in devs.iter().take(6) {
            if ty + FONT_HEIGHT > py + ph - 10 {
                return;
            }
            let line = format!("#{} {} ({})", dev.desc.id, dev.desc.name, dev.desc.bus);
            self.fill_rect(tx, ty, lw.saturating_sub(24), FONT_HEIGHT, BG_PANEL);
            self.draw_str(tx, ty, &line, TEXT_MUTED, BG_PANEL, max_chars);
            ty += 18;
        }

        ty += 10;
        if ty + 36 > py + ph {
            return;
        }
        self.draw_str(
            tx,
            ty,
            "9-PILLAR PLATFORM STATUS",
            ACCENT_GREEN,
            BG_PANEL,
            max_chars,
        );
        ty += 22;

        let pillars = [
            "[ON] 1. TigKernel (MMU+4K Frames)",
            "[ON] 2. UHI Bus & VirtIO Probe",
            "[ON] 3. oCap Security Table",
            "[ON] 4. Capability IPC Router",
            "[ON] 5. Continuous Workspace",
            "[ON] 6. Adaptive UI Dashboard",
            "[P4] 7. TigRuntime (Wasm/WASI)",
            "[P5] 8. Tig Intelligence (AI)",
            "[P5] 9. Tig Connect (QUIC Mesh)",
        ];

        for p in pillars {
            if ty + FONT_HEIGHT > py + ph - 8 {
                break;
            }
            let color = if p.starts_with("[ON]") {
                TEXT_PRIMARY
            } else {
                TEXT_MUTED
            };
            self.fill_rect(tx, ty, lw.saturating_sub(24), FONT_HEIGHT, BG_PANEL);
            self.draw_str(tx, ty, p, color, BG_PANEL, max_chars);
            ty += 18;
        }
    }

    fn render_console_lines(&mut self) {
        if !self.fb.is_available() {
            return;
        }
        let (_, py, _, ph, rx, rw) = self.layout();
        let inner_x = rx + 12;
        let inner_y = py + 40;
        let inner_w = rw.saturating_sub(24);
        let inner_h = ph.saturating_sub(50);

        let max_cols = (inner_w / FONT_WIDTH).max(1);
        let max_rows = (inner_h / (FONT_HEIGHT + 2)).max(1);

        // Build wrapped visual lines from history + current_line
        let mut visual: alloc::vec::Vec<String> = alloc::vec::Vec::new();
        for line in &self.lines {
            push_wrapped(&mut visual, line, max_cols);
        }
        if !self.current_line.is_empty() {
            push_wrapped(&mut visual, &self.current_line, max_cols);
        }

        let start = visual.len().saturating_sub(max_rows);
        self.fill_rect(inner_x, inner_y, inner_w, inner_h, BG_PANEL);

        for (row, text) in visual[start..].iter().enumerate() {
            let y = inner_y + row * (FONT_HEIGHT + 2);
            let color = if text.starts_with("tigos>") {
                ACCENT_CYAN
            } else if text.starts_with("[ERR]") || text.starts_with("[DENIED]") {
                0xF851_49
            } else if text.starts_with("[OK]") {
                ACCENT_GREEN
            } else {
                TEXT_PRIMARY
            };
            self.draw_str(inner_x, y, text, color, BG_PANEL, max_cols);
        }
        self.dirty_console = false;
    }

    fn append_text(&mut self, text: &str) {
        for ch in text.chars() {
            match ch {
                '\r' => {}
                '\n' => {
                    let completed = core::mem::take(&mut self.current_line);
                    self.lines.push_back(completed);
                    while self.lines.len() > MAX_LOG_LINES {
                        self.lines.pop_front();
                    }
                    self.dirty_console = true;
                }
                '\x08' => {
                    self.current_line.pop();
                    self.dirty_console = true;
                }
                c if c.is_ascii() && !c.is_ascii_control() => {
                    self.current_line.push(c);
                    self.dirty_console = true;
                }
                _ => {}
            }
        }
    }
}

fn push_wrapped(out: &mut alloc::vec::Vec<String>, s: &str, max_cols: usize) {
    if s.is_empty() {
        out.push(String::new());
        return;
    }
    let mut start = 0;
    let bytes = s.as_bytes();
    while start < bytes.len() {
        let end = (start + max_cols).min(bytes.len());
        if let Ok(slice) = core::str::from_utf8(&bytes[start..end]) {
            out.push(String::from(slice));
        }
        start = end;
    }
}

static UI: SpinLock<UiState> = SpinLock::new(UiState::new());

/// Initializes the framebuffer UI and draws the initial simulator dashboard.
pub fn init(fb: FramebufferInfo) {
    let mut ui = UI.lock();
    ui.fb = fb;
    if ui.fb.is_available() {
        ui.fill_rect(0, 0, ui.fb.width, ui.fb.height, BG_DARK);
        ui.render_chrome_and_telemetry();
        ui.render_console_lines();
    }
}

/// Appends text to the on-screen console buffer and refreshes the console panel.
pub fn console_append(text: &str) {
    let mut ui = UI.lock();
    if !ui.fb.is_available() {
        return;
    }
    ui.append_text(text);
    if ui.dirty_console {
        ui.render_console_lines();
    }
}

/// Refreshes the left telemetry panel (heap, uptime, capabilities, workspace count).
pub fn refresh_telemetry() {
    let ui = UI.lock();
    if ui.fb.is_available() {
        let (lx, py, lw, ph, _, _) = ui.layout();
        ui.render_telemetry_contents(lx, py, lw, ph);
    }
}

/// Clears the console log buffer and redraws the console panel.
pub fn clear_console() {
    let mut ui = UI.lock();
    ui.lines.clear();
    ui.current_line.clear();
    if ui.fb.is_available() {
        ui.render_console_lines();
    }
}
