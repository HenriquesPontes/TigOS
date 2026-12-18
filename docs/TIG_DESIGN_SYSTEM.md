# Tig Design System

**Universal Visual Identity & Adaptive Human Interaction System for tigOS**

**Tig Design** defines how humans perceive and interact with tigOS across desktops, tablets, voice, and assistive surfaces—starting from the Phase 1 simulator UI in [`crates/tigos-kernel/src/ui/`](../crates/tigos-kernel/src/ui/framebuffer.rs).

---

## 1. Design Principles

1. **Clarity Without Noise:** High-contrast dark surfaces prioritize legibility, system transparency, and calm focus.
2. **Semantic Over Pixel-Only:** As tigOS evolves from the Phase 1 kernel framebuffer into a GPU-accelerated compositor, applications will expose structured semantic UI trees and intents alongside rendered surfaces—enabling seamless adaptation across screen sizes and modalities.
3. **Security Visible at a Glance:** Active capability boundaries (such as the `oCap Active` indicator) remain legible without obstructing workflow.
4. **Multimodal Continuity:** Keyboard, pointer, touch, and natural-language command bar (**Tig Intelligence**) operate against the same underlying workspace and capability model.

## 2. Phase 1 Color Palette & Tokens

Implemented in [`crates/tigos-kernel/src/ui/framebuffer.rs`](../crates/tigos-kernel/src/ui/framebuffer.rs) for both `Bgrx` and `Rgbx` linear framebuffers:

| Token | Hex | Role |
| :--- | :--- | :--- |
| `BG_DARK` | `#0D1117` | Root canvas background |
| `BG_HEADER` | `#161B22` | Top system bar |
| `BG_PANEL` | `#121821` | Telemetry & console cards |
| `BORDER_COLOR` | `#30363D` | 1px structural dividers & frames |
| `TEXT_PRIMARY` | `#E6EDF3` | Primary telemetry & console text |
| `TEXT_MUTED` | `#8B949E` | Secondary device/roadmap labels |
| `ACCENT_CYAN` | `#39C5BB` | Section headers & `tigos>` prompt |
| `ACCENT_BLUE` | `#58A6FF` | UHI hardware registry highlights |
| `ACCENT_GREEN` | `#3FB950` | Active status (`[OK]`, `oCap Active`) |
| Error / Denied | `#F85149` | Faults, `[ERR]`, and `[DENIED]` capability checks |

## 3. Typography & Layout (Phase 1 -> Phase 4)

- **Phase 1:** Crisp built-in `8x16` monochrome bitmap font (`0x20..=0x7E`, [`font.rs`](../crates/tigos-kernel/src/ui/font.rs)) driving a two-column split dashboard:
  - **Left Panel (38% width):** System telemetry, UHI discovered devices, and 9-pillar platform status.
  - **Right Panel (62% width):** Live scrolling interactive kernel console mirrored with PL011 UART0.
- **Phase 4 Evolution:** Vector font rasterization, hardware-accelerated compositor over `virtio-gpu` / Vulkan / DRM, adaptive workspace tiling, and unified **Tig Intelligence** command palette.
