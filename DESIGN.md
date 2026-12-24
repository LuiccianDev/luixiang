# DESIGN.md — Luixiang Desktop Notch Studio

Official design system for **Luixiang Desktop Notch Studio** (**v0.1.0**). Defines the visual constitution, brand identity, color tokens, typographic scale, concentric shell geometry, production components, motion physics, and interface discipline for both the web studio (React 19 + Tailwind v4 + WebGL) and the native Windows runtime (`/rust-windows` · DirectComposition + Direct2D + `wgpu`).

---

## 1. Aesthetic Philosophy and Priority Order

When two interface decisions compete, they are always resolved in this strict order:

1. **Real function:** Every visible control executes a real action or transition; never decorative buttons, test simulators exposed in production, invented counters, or empty boxes.
2. **Legibility and accessibility:** WCAG AA contrast (`≥ 4.5:1` normal text, `≥ 3:1` large text and graphical elements), visible focus (`focus-visible:outline-2 focus-visible:outline-white/60`), and strict adherence to `prefers-reduced-motion`.
3. **Geometric integrity:** Strict inner containment within the notch (`overflow: clip`), zero WebGL bleed outside corners, and single-line controls (`whitespace-nowrap shrink-0`).
4. **Spatial math and concentricity:** Outer container padding is always greater than or equal to the spacing between children, and every inner radius obeys `r_inner = r_outer - inset`.
5. **OLED visual restraint:** Sober surfaces, uncluttered desktop on startup (`settingsModalOpen = false`), visual silence at rest, and light concentrated strictly where it communicates activity or state.

### 1.1 Brand Identity (`Luixiang`)

- **Official icon:** Rounded-square editorial portrait (`public/assets/luixiang-icon.png` and `docs/assets/luixiang-logo-editorial.png`), packaged as the application icon on Windows/Tauri (`rust-windows/icons/`) and Android (`app-android/app/src/main/res/mipmap-*/` and `drawable-nodpi/ic_launcher_luixiang_fg.png`, including Splash Screen API 31+).
- **UI rendering (`src/components/settings/BrandLogo.tsx`):** `PrismaticFoxLogo` (name retained for compatibility with `SettingsPanel.tsx` and `AboutTab.tsx`) renders `/assets/luixiang-icon.png` with `rounded-[22%] object-cover`.

---

## 2. Theme System and Color Tokens (`src/index.css`)

**60-30-10** distribution:
- **60% deep neutral canvas** (desktop `#111319` or OLED shell `#000000`).
- **30% structural surfaces and secondary text** (hairline borders `6%–11%` white, text `#9498A3`).
- **10% functional accent** (pure white `#FFFFFF` active controls or semantic status strictly paired with a text label).

### 2.1 `oled` Theme (Pure Black — Default)

| CSS Token | Value | Usage |
| :--- | :--- | :--- |
| `--desktop-dark` | `#111319` | Desktop canvas in dark stage |
| `--desktop-light` | `#E2E7F0` | Desktop canvas in light stage |
| `--notch-bg` | `#000000` | Primary OLED shell surface |
| `--notch-ear` | `#000000` | Top concave ears in docked Notch mode |
| `--notch-border` | `rgba(255, 255, 255, 0.11)` | Perimeter hairline (Floating Island only) |
| `--text-1` | `#FFFFFF` | Headings, active values, and primary controls |
| `--text-2` | `#9498A3` | Descriptions and secondary labels |
| `--text-3` | `#646976` | Low-hierarchy metadata and separators |
| `--pill-bg` | `rgba(255, 255, 255, 0.085)` | Inner card surface and segmented controls |
| `--pill-hover` | `rgba(255, 255, 255, 0.16)` | Hover state for interactive controls inside the notch |
| `--row-hover` | `rgba(255, 255, 255, 0.055)` | Subtle highlight for dense rows |
| `--track-bg` | `rgba(255, 255, 255, 0.14)` | Progress bar and slider tracks |
| `--accent-solid` | `#818CF8` | Technical accent for AI cursor and alerts |
| `--accent-pos` | `#34D399` | Nominal / connected / completed state |
| `--accent-water` | `#38BDF8` | Hydration / cool accent |

### 2.2 `liquid_glass` Theme (Single Layer — Anti-Stacking Rule)

| CSS Token | Base Value | Implementation Rule |
| :--- | :--- | :--- |
| `--notch-bg` | `rgba(14, 14, 18, 0.62)` | Dynamically adjusted by HD wallpaper luminance (`wallpaper.ts`) |
| `--notch-blur` | `22px` | Applied **only** to the outer shell |
| `--notch-sat` | `145%` | Optical saturation of the outer glass |
| `--pill-bg` | `rgba(24, 24, 30, 0.72)` | Inner opaque/semi-opaque surface **without** stacked `backdrop-filter` |

> **Mandatory single-layer glass rule:** No inner card inside `.notch-inner-clip` may apply an additional `backdrop-blur` (`src/index.css` enforces `backdrop-filter: none` on inner children). This prevents contrast loss and FPS drops in DirectComposition / WebGL.

### 2.3 Semantic Colors (Never by Hue Alone)

Every critical state pairs an explicit icon or text label with one of three semantic hues:
- **Nominal / Active / Paired:** `#34D399` (`text-emerald-400`)
- **Warning / Pending / Script Runner:** `#FBBF24` / `#D97706` (`text-amber-400`)
- **Error / Revoked / Critical:** `#F87171` / `#DC2626` (`text-red-400`)

---

## 3. Typography and Hierarchy

**2 + 1** rule (one geometric UI family and one technical monospace):

| Role | Family (`src/index.css`) | Sizes and Weights | Rules |
| :--- | :--- | :--- | :--- |
| **UI and headings** | `Plus Jakarta Sans`, native fallback `Segoe UI Variable` | Panel titles: `17px` SemiBold (`-0.015em`) · Sections: `14.5px` SemiBold (`-0.012em`) · Rows: `13.5px` Medium · Body/help: `12px` Regular (`leading-[1.6]`, `max-w-[58ch]–62ch`) | Avoid overusing uppercase; only sidebar group titles at `10px` (`tracking-[0.06em]`) |
| **Data, shortcuts, FPS, IPC** | `JetBrains Mono` (`.font-mono-tech`) | `10px`–`12.5px` Medium/SemiBold | Always use `font-variant-numeric: tabular-nums` to prevent horizontal jitter |

---

## 4. Shell Geometry, Concentricity, and Scale

### 4.1 Top Shell Modes (`src/engine/scale.ts`, `rust-windows/src/shell_metrics.rs`)

| Parameter | `Notch` Mode (Docked) | `Floating Island` Mode |
| :--- | :--- | :--- |
| **Top margin** | `0 DIP` flush with the top edge of the monitor | `10 DIP` detached from the top edge |
| **Outer perimeter border** | **Forbidden (`false`)** — never draws an outer line, even on light backgrounds | Subtle hairline (`rgba(255,255,255,0.11)`–`0.16`) |
| **Compact size (idle)** | `144×30 DIP` (eyes) / `200×36 DIP` (media) | `144×30 DIP` / `200×36 DIP` with `r = 18 DIP` |
| **Expanded outer radius** | `0` top (+ `20 DIP` concave ears) and `30–40 DIP` bottom | Continuous `30–34 DIP` on all 4 corners |
| **Inner card radius** | `r_outer - inset` (`16–24 DIP`) | `r_outer - 14` (`16–20 DIP`) |
| **Multi-monitor scale levels** | 5 levels: `100%`, `105%`, `110%`, `115%`, `120%` | 5 levels: `100%`, `105%`, `110%`, `115%`, `120%` |
| **Concurrent bubbles** | `36×36 DIP` OLED to the left/right of the notch | `36×36 DIP` OLED to the left/right of the notch |

### 4.2 Bottom Floating Dock and Hit-Testing Bridge (`src/components/Dock.tsx`)

- Visual gap below the expanded notch: `10 DIP` (`pt-2.5` when floating).
- Dock capsule height: `40 DIP`, centered compact width.
- **Primary bar and `"Más" / "More"` popover:** Includes `Home`, `File Tray`, `Más` (`More`), `Ask AI` (sober monochrome with its own indicator), and `Clipboard`. The secondary popover arranges 7 modules in a symmetric 2-column grid (`Face Camera`, `Music`, `Audio`, `Pomodoro`, `System Stats`, `Todo`, `Water` spanning `col-span-2`) plus the `Settings` button.
- **Anti-collapse rule:** The `10 DIP` vertical gap between the top notch and the Floating Dock includes an invisible interactive bridge (without blocking the rest of the desktop to the sides) and a grace delay on pointer leave, preventing the notch from collapsing as the cursor moves to Dock buttons.

### 4.3 Side Notch and Agent Approval Card

- **Side Notch (`SideNotch.tsx`):** Left or right docking for a vertical volume/brightness HUD (16 segments), real native toggles for **Notch Do Not Disturb** (`Bell` with subtle amber tint) + **Stay Awake** (`Coffee`), and a scalable dictation pill (`80%`, `90%`, `100%`) with capture isolated from the top Notch.
- **Face Camera WYSIWYG (`Camera.tsx`, `src/engine/cameraFrame.ts`):** Clean `1:1`, `4:3`, and `16:9` selector with centered cropping free of symmetrical driver black bars and real PNG capture to the clipboard (`ClipboardItem` `image/png` with `.png` download fallback).
- **Agent Approval Card (`AgentApprovalCard.tsx`):** Interactive view inside the top Notch for MCP/hook permission requests and multi-choice decisions:
  - **Header:** Semantic icon (emerald `ShieldCheck` for an Authenticode-signed binary vs. amber `AlertTriangle` for *script runners* such as `node.exe` / `python.exe`), client name + truncatable title, **DeskDeck** mirror label when active, `tabular-nums` `120 s` countdown (turns amber at `≤ 30 s`), and compact session-lock and dismiss controls.
  - **Body:** Description capped at 2 lines (`line-clamp-2`) and optional hairline monospace block for command preview.
  - **Actions:** In permission mode: `Denegar` / `Deny` (subtle red tint on the left), `Permitir siempre` / `Always Allow` (neutral hairline), and `Permitir` / `Allow` (pure white `#FFFFFF` primary button with black text). In choice mode: uniform 3-column grid with the first option highlighted as the primary action.

---

## 5. Settings Window (`SettingsModal.tsx` and `src/components/settings/`)

- **Clean start:** `SettingsModal` starts closed (`settingsModalOpen = false`) and is lazy-loaded (`React.lazy` + `Suspense` with a first-open latch to preserve its exit animation in `AnimatePresence`).
- **Container dimensions:** Web modal `max-w-[940px]`, height `min(680px, 90vh)`, `rounded-[22px]`; native Tauri v2 desktop standalone window `960×680`, base background `#06070A`, single elevation shadow `0 32px 90px rgba(0,0,0,0.72)`.
- **Left sidebar:** `238px` on desktop (`sm:w-[238px]`), `#07080C/88`, `border-r border-white/[0.07]`, organized into **4 groups** and **11 bilingual tabs** (`EN`/`ES`):
  - **System:** `General`, `Security`
  - **Notch:** `Top Notch`, `Side Notch`, `Appearance & Glow`, `Eyes & Gestures`
  - **Voice & Controls:** `Audio & SFX`, `Dictation`, `Shortcuts`
  - **Integrations:** `Connections`, `About`
- **Mandatory primitives (`src/components/settings/ui.tsx`):**
  - `SectionGroup`: Heading with bottom border `border-white/[0.08]`, subtitle capped at `62ch`, optional right-side action, and rows separated by `divide-y divide-white/[0.06]`.
  - `SettingRow`: Minimum height `76px`, vertical padding `py-5`, title + description on the left and control on the right.
  - `ToggleSwitch`: `36×20px`, pure white when active with black knob, `role="switch"` and `aria-checked`.
  - `SegmentedControl`: `30px` height, `rounded-[9px]`, `white/[0.06]` track, active option `bg-white text-black` always on a single line.
  - `SliderRow`: Thin `3px` track (`.studio-range`) + fixed-width tabular numeric readout (`w-12`).
- **Minimalist production Connections (`ConnectionsTab.tsx` + `connections/`):**
  - Exactly **4 sub-tabs** in a clean segmented control: **AI Vault**, **Android Bridge**, **MCP & Agents**, and **Activity** (zero-payload `0 B` audit) — reintroducing *Sandbox* tabs or simulators in production is forbidden.
  - **Zero-payload audit table (`0 B`):** Uses `table-fixed` with explicit column widths (`Time`, `Channel`, `Client`, `Action`, `Result`) and safe truncation (`truncate`) to prevent any text overlap or horizontal overflow.
- **Desktop-accurate previews:**
  - **Eyes & Gestures (`EyesTab.tsx` + `EyesPreviewWebGLAura.tsx`):** Renders the real active desktop wallpaper (`top center / cover`), bottom dark scrim (`from-black/90 via-black/58 to-transparent`), OLED Notch silhouette (with concave ears) or Floating Island, and the live reactive WebGL fluid aura behind `<ExpressiveNotchEyes />`.
  - **Audio & SFX (`AudioSfxTab.tsx`) and Dictation (`DictationTab.tsx`):** Cleanly separate microphone selection, DSP filters (`AGC`/`NS`/`AEC`), 2 s ambient calibration, and Glass Marimba SFX in `AudioSfxTab.tsx`, keeping Gemini SMART mode, visual style (`Dictation Pill`, `Dictation Card`, `Side Notch`), side scale, and scratchpad in `DictationTab.tsx`.

---

## 6. Optical Engine, Notch Eyes, and Motion

### 6.1 Living Glow WebGL and WGSL 60 FPS (`src/engine/fluid.ts`, `src/engine/glow.ts`, `rust-windows/src/living_glow.wgsl`)
- Two-pass WebGL rendering onto a **1/4-resolution** FBO (`resolveFixedQuarterFboSize`) with **single-pass** RGB chromatic dispersion (**3 depth planes per pixel** vs. 7 previously, without `pow()`, using GLSL ES 1.0-compatible `exp2()`) and a real-time FPS meter (`src/engine/telemetry.ts`) to certify **stable 60 FPS** during notch expansion.
- Native `living_glow.wgsl` shader optimized with trigonometry hoisted to `vs_main` (`@interpolate(flat)`), SIMD `vec4` + `exp2()` evaluation, and `sqrt()`-free perceptual alpha (**~58% fewer ALU/px** while preserving the 160 B `WgpuPackedGlowUniforms` buffer intact).
- **Total containment:** No halo or glow from Living Glow may bleed outside `.notch-shell` bounds.
- **High-Frequency Mode and BPM Sync:** Subtle inner edge enhancement (`src/engine/rim.ts`) synced to the active track's BPM (`src/engine/rhythm.ts`).
- **GPU discipline and zero per-frame reflows:** Every WebGL/2D canvas (including `SettingsAmbientCanvas`) obtains its dimensions via `ResizeObserver` instead of calling `getBoundingClientRect()` inside `requestAnimationFrame`, and pauses rendering when the tab/window is hidden (`document.hidden`).

### 6.2 Expressive Idle Notch Eyes (`src/engine/eyes.ts`, `src/components/MiniNotch.tsx`, `src/components/ExpressiveEyes.tsx`)
- 5 individually configurable gestures: **Wink & double blink** (`wink`), **Arched happy `^ ^`** (`happy`), **Curious tilt** (`curious`), **Sleepy after inactivity** (`sleepy`), and **Starry sparkle** (`starry`).
- 3 personality profiles (`calm`, `balanced`, `playful`) + subtle pointer tracking + automatic quiet mode when the Side Notch is in `silent` or `sleep` focus.

### 6.3 Animation Lifecycle (`LiveActivityPresentationPhase`)
1. **`Entering` (~180 ms):** Spring interpolation (`--spring: cubic-bezier(0.22, 1, 0.36, 1)`) on geometry/transform only.
2. **`Steady`:** Stable phase where WebGL shaders, BPM pulse, and periodic readouts run (in `React.memo`-ized layers).
3. **`Leaving` (~100 ms):** Fast opacity fade before collapsing, also preserved in `React.lazy`-loaded overlays.
4. **Feedback budget:** Every micro-interaction (hover, toggle, button, copy) responds in `≤ 200 ms`, animating only `transform` and `opacity`.

---

## 7. Anti-Slop Prohibitions (Visual Checklist)

- **Zero static pills** for metadata, states, or informational labels; use clean text separated by `·`.
- **Zero decorative pulsing dots** (`animate-pulse`) next to headings or titles.
- **Zero cards inside cards** with multiple nested borders.
- **Zero thick left borders** (colored `border-l-4`, `border-l-2`).
- **Zero test or sandbox panels in production** inside the Settings window.
- **Zero raw API key text fields** in the browser UI; credentials are represented by vault slots (`luixiang/gemini_api`) and IPC actions into Windows DPAPI or server secrets.
- **Zero ornamental telemetry bars** or fake scores outside explicit user-requested tools (such as the real WebGL FPS meter in Studio).
