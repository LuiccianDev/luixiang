# DESIGN.md — DeskDeck Visual Design System

> **Light-Only (*Porcelain & Jewel Rose*) · Crisp Hairline Cards, 6-Icon Frosted Dock/Rail & Portrait/Landscape Symmetry**
>
> **Home:** [DeskDeck README](README.md) · **Protocol:** [v1.2 Contract](docs/BRIDGE_PROTOCOL.md) · **Architecture:** [Architecture & Performance](docs/ARCHITECTURE.md)

This document defines the visual language, color palette, typographic scale, adaptive spacing rhythm, and component patterns for **DeskDeck (Android)**. Every token maps directly to `com.luixiang.deskdeck.ui.theme` and `com.luixiang.deskdeck.ui.components`.

---

## 1. Design Philosophy

- **Light-Only Porcelain Canvas:** A single uniform **`#F5F5F7`** edge-to-edge porcelain canvas with pure **`#FFFFFF`** cards framed by **`1.dp` `#E6E6EC`** hairline borders and whisper-soft diffuse shadows. Dark mode is removed to keep a single calm, high-legibility visual system with zero duplicated theme state.
- **Single Vivid Brand Accent:** Active controls, switches, music waveform, sliders, active dock bubble, and hero chart curves use **Jewel Rose (`#D6336C`, ink `#B82558`, soft tint `#FDECF2`)**.
- **Semantic State Discipline:**
  - **OK green (`#1E7037`):** positive connection status dots, verified signatures, optimal ping.
  - **Amber (`#B25E09`):** elevated load (`>= 75%`) or reconnection.
  - **Coral / Red (`#D92D20`):** critical alerts (`> 85%`), thermal limits, errors, destructive confirmations.
- **Zero Heavy Dark Navigation Bars:** Navigation uses a **Frosted Porcelain 6-icon dock (`#FAFFFFFF` + `#E2E2EA` border)** exposing `Home · Music · Charts · Deck | Pages · Settings`. Settings is reachable in one tap from every page and no longer duplicated inside `Home` or `Pages`.
- **Portrait (`412x915 dp`) and Landscape (`915x412 dp`) Symmetry:** Both orientations represent the same phone rotated 90 degrees. Portrait renders a bottom horizontal pill (`48.dp` height); landscape moves the exact same 6 icons into a left vertical rail (`52.dp` width), dedicating full vertical height to content.

---

## 2. Color System (`Color.kt`)

| Semantic Token | Visual Role | Value |
| :--- | :--- | :---: |
| `LightDeskBg` | Root viewport canvas | `#F5F5F7` |
| `LightDeskSurface` | Cards, dialogs, sheets | `#FFFFFF` |
| `LightGlassBorder` | Crisp hairline card border (`1.dp`) | `#E6E6EC` |
| `LightDeskSurfaceElevated` | Inputs, segmented tracks, slider tracks | `#EBEBF0` |
| `LightDeskTextPrimary` | Headings and numeric readouts | `#111113` |
| `LightDeskTextSecondary` | Subtitles, labels, inactive dock icons | `#6C6C70` |
| `LightDeskTextMuted` | Tertiary metadata and units | `#8E8E93` |
| `LightFloatingDockSurface` | Frosted Porcelain dock & left rail | `#FAFFFFFF` |
| `LightFloatingDockBorder` | Dock & rail hairline border | `#E2E2EA` |
| `LightFloatingDockActiveBubble` | Active slot background | `#FDECF2` |
| `LightFloatingDockActiveIcon` | Active slot icon tint | `#D6336C` |
| `LightCtaCarbon` | Primary action buttons (`Play/Pause`, `Save`) | `#111113` |
| `LightActiveLime` | Brand accent (`Jewel Rose`) | `#D6336C` |
| `LightActiveLimeInk` | WCAG AA brand ink | `#B82558` |
| `LightActiveSoftTint` | Soft rose active tint | `#FDECF2` |
| `LightAccentGreen` | OK status only | `#1E7037` |
| `LightAccentAmber` | Elevated / reconnecting | `#B25E09` |
| `LightAccentCoral` | Alert / destructive only | `#D92D20` |

---

## 3. Adaptive Breakpoints & Navigation

| Surface | Portrait (`412x915 dp`) | Landscape (`915x412 dp`) |
| :--- | :--- | :--- |
| Spacing (`DeskSpacing.kt`) | `AiryDeskSpacing` (`22.dp` margin, `16.dp` gap) | `AiryLandscapeDeskSpacing` (`14.dp` margin, `9.dp` gap) |
| Navigation (`PagerBottomDock`) | Centered bottom pill (`48.dp` height, 6 icons) | Left vertical rail (`52.dp` width, 5 top + Settings bottom) |
| `Pages` (`QuickDeckNavigatorDialog`) | 2-column pure 9-page grid | 3-column pure 9-page grid |
| `Settings` (`BridgeSettingsDialog`) | Single column + 3-tab segmented header (`Connection`, `Workspace`, `Preferences`) | 2-column master-detail (`210.dp` sidebar + active module panel) |
| `Home` (`HomeOverviewPage`) | Centered clock, hero media card, grouped health list | 2-column top (clock/media) + 4-column bottom metric strip |
| `Music` (`MusicFocusOverlay`) | Square editorial vinyl/art, waveform, transport, volume, 2 pills | Left square vinyl/art (`44%`) + right waveform/transport/volume/pills (`56%`) |
| `Control Deck` (`ControlDeckDashboard`) | 2-column adaptive grid + stacked Workspace & Power | 4-column adaptive grid + single-row Workspace & Power |

---

## 4. Accessibility & Verification

- Enforces `1:1` EN/ES parity in `res/values/strings.xml` and `res/values-es/strings.xml` (`StringResourcesParityTest`).
- Exposes deterministic `snake_case` `testTag` identifiers (`dock_open_settings`, `quick_navigator_dialog`, `bridge_settings_dialog`, `settings_tab_0..2`).
- Verifies all JVM/Robolectric tests with `npm run android:test` and APK builds with `npm run android:build`.
