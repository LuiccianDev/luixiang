# DESIGN.md — DeskDeck Visual Design System

> **Ivory Light (*Ivory Light*) & OLED Dark (*OLED Obsidian*) · Editorial Violet-Lavender Aesthetic on Frosted Glass**
>
> **Home:** [DeskDeck README](README.md) · **Protocol:** [v1.2 Contract](docs/BRIDGE_PROTOCOL.md) · **Architecture:** [Architecture & Performance](docs/ARCHITECTURE.md)

This document defines the visual language, dual color architecture, typographic scale, adaptive spacing rhythm, 60 fps motion grammar, and component patterns for **DeskDeck (Android)**. Every token specified here maps directly to `com.luixiang.deskdeck.ui.theme` and `com.luixiang.deskdeck.ui.components`.

---

## 1. Design Philosophy

DeskDeck stays on a desk stand next to the primary monitor for hours. Its interface balances editorial clarity, calm contrast, and instant peripheral legibility across two carefully calibrated themes:

- **Calibrated Dual System (*Ivory Light* + *OLED Obsidian*):** Users can pick **Light**, **Dark**, or **System** from the quick navigation bar or *Bridge Settings*. *Material You Dynamic Color* is intentionally disabled to preserve the chromatic balance between the violet-peach ambient backdrop, frosted glass surfaces, and telemetry indicators.
- **Upper-Band Duotone Ambient Mesh:** A multi-layer GPU-cached **Violet-Peach** radial gradient (`OledAmbientCanvas.kt`) illuminates the upper 42–48 % of the viewport and melts smoothly into warm ivory (`#F7F6F2`) in Light mode or pure OLED black (`#000000`) in Dark mode.
- **Editorial Violet and Soft Lavender Harmony:** Active controls, tabs, selections, and navigation states use **Editorial Violet (`#6D4CD4`)** in Light mode and **Soft Lavender (`#C7B2FF`)** in Dark mode, replacing harsh or multicolored palettes.
- **Semantic State Discipline:**
  - **Subtle mint** (`#1F7A68` light / `#7CE0C3` dark) is reserved exclusively for positive states (*OK*, bridge connected, valid checks, and optimal latency).
  - **Amber** signals elevated load (`≥ 75 %`) or ongoing reconnection.
  - **Coral** (`#DC2626` light / `#EF4444` dark) is reserved strictly for critical alerts, peaks `> 85 %`, thermal excess (°C), errors, and confirmed destructive actions.
- **Adaptive-First Layout:** Views scale with `BoxWithConstraints` and height-aware spacing from compact phones to landscape desk stands, foldables, and tablets.

---

## 2. Color System and Semantic Tokens

All composables consume semantic tokens through `LocalDeskColors` (`Color.kt`) and `MaterialTheme.colorScheme`. **Hardcoded hex colors inside composables are prohibited.**

### Canvas, 3-Tier Frosted Glass, and Typography

| Semantic Token | Visual Role | OLED Dark (`OLED Obsidian`) | Ivory Light (`Ivory Light`) |
| :--- | :--- | :---: | :---: |
| `DeskBackground` | Root viewport canvas | `#000000` | `#F7F6F2` |
| `OledGlassSurfaceHero` | Primary *Hero*-tier cards | `#D412141B` | `#E6FAF9F6` |
| `OledGlassSurface` | Standard frosted cards | `#CC0E1016` | `#D9F7F5F1` |
| `OledGlassSurfaceSubtle` | Lightweight secondary containers | `#A60A0B10` | `#A6EFECE6` |
| `DeskSurface` | Modals, sheets, and solid panels | `#0E0F14` | `#FFFFFF` |
| `DeskSurfaceElevated` | Inputs, internal controls, chips | `#181A22` | `#EFEDE8` |
| `DeskSurfacePill` | Slider tracks and secondary pills | `#222530` | `#E7E4DD` |
| `OledGlassBorder` | Fine (`0.75.dp`) border on frosted cards | `#14FFFFFF` | `#1514161D` |
| `OledGlassControl` | Circular buttons and translucent pills | `#16FFFFFF` | `#0F14161D` |
| `DeskBorder` | Subtle dividers and base frames | `#252834` | `#1F14161D` |
| `DeskTextPrimary` | Headings and primary numeric readouts | `#F7F8FA` | `#111216` |
| `DeskTextSecondary` | Subtitles, headers, and labels | `#9A9EAB` | `#565A66` |
| `DeskTextMuted` | Tertiary metadata, timestamps, and units | `#636878` | `#7D8290` |

### Duotone Ambient Mesh (Upper Band)

| Ambient Layer | OLED Dark | Ivory Light |
| :--- | :---: | :---: |
| Top-left lobe (Violet) | `#744EC9` (`#34225E` base) | `#8F6CEB` (`#C2AEF5` soft) |
| Center bridge (Mauve / Rose) | `#A65D91` | `#E082BA` |
| Top-right lobe (Peach) | `#E98A64` (`#6B392E` base) | `#F58E66` (`#F9C1A7` soft) |

### Interactive Accents, Hardware Series, and States

| Token | Domain & Meaning | OLED Dark (Ink) | Ivory Light (Ink) |
| :--- | :--- | :---: | :---: |
| `OledCtaWhite` | Primary actions (*Play/Pause*, *Save & Connect*, *Allow*) | `#FFFFFF` (`#050507`) | `#141417` (`#FFFFFF`) |
| `OledActiveLime` | Primary active accent (tabs, filters, toggles, active pill) | `#C7B2FF` (`#0C0A14`) | `#6D4CD4` (`#FFFFFF`) |
| `OledActiveLimeInk` | Accent ink on light or dark surfaces | `#C7B2FF` | `#5B3CC4` |
| `OledTelemetryPlatinum` | **CPU** series, monochrome icons, and audio sliders | `#F2F4F8` | `#1F2430` |
| `OledTelemetryLavender` | **RAM** series and memory pressure | `#B7A6E8` | `#6D4CD4` |
| `OledTelemetryOrchid` | **GPU** series on arcs and charts | `#E6A2D0` | `#B84C8A` |
| `OledTelemetryChampagne` | **Network** series and ambient climate accents | `#E0B094` | `#C46F52` |
| `AccentGreen` | **OK only:** active connection, verified signature, `ack`, optimal ping | `#7CE0C3` | `#1F7A68` |
| `AccentAmber` | Elevated load (`≥ 75 %`), automatic reconnection | `#E8B776` | `#B46910` |
| `AccentCoral` | **Alerts only:** peaks `> 85 %`, thermal limit, errors, power | `#EF4444` (`#FFFFFF`) | `#DC2626` (`#FFFFFF`) |

> **Technical note:** The internal names of some tokens (`OledActiveLime`, `OledCtaWhite`) are retained for internal API stability, while their semantic values always resolve to the **Editorial Violet / Soft Lavender** palette in both modes.

---

## 3. Typography and Hierarchy

DeskDeck bundles two typefaces locally under `app/src/main/res/font/` (zero downloadable network fonts):

- **`PlusJakartaSans`**: humanist geometric sans-serif for headings, labels, cards, and interface copy.
- **`JetBrainsMono`**: monospaced face for live percentages, temperatures, clocks, ports, `requestId`, and 1 s metrics, preventing horizontal jitter as digits change.

| Style (`DeskTypography`) | Family | Weight | Size / Line Height | Tracking | Usage |
| :--- | :--- | :--- | :---: | :---: | :--- |
| `displayLarge` | PlusJakartaSans | Light | `68sp / 72sp` | `-2.0sp` | Primary digital clock |
| `displayMedium` | PlusJakartaSans | Regular | `40sp / 44sp` | `-1.0sp` | Ambient clock and dials |
| `headlineMedium` | PlusJakartaSans | SemiBold | `26sp / 32sp` | `-0.5sp` | Primary telemetry readouts |
| `titleLarge` | PlusJakartaSans | SemiBold | `20sp / 26sp` | `0sp` | Page and modal titles |
| `titleMedium` | PlusJakartaSans | SemiBold | `16sp / 22sp` | `0sp` | Section and card headers |
| `bodyLarge` | PlusJakartaSans | Regular | `15sp / 20sp` | `0sp` | Interactive rows and notes |
| `bodyMedium` | PlusJakartaSans | Regular | `13sp / 18sp` | `0sp` | Descriptions and subtitles |
| `labelLarge` | PlusJakartaSans | SemiBold | `13sp / 18sp` | `+0.4sp` | Buttons, tabs, and selectors |
| `labelMedium` | PlusJakartaSans | Bold | `11sp / 14sp` | `+1.4sp` | Uppercase micro-headers |
| `labelSmall` | JetBrainsMono | Medium | `11sp / 14sp` | `0sp` | Live badges, timers, and `ack` |

---

## 4. Spatial Rhythm and Adaptive Layout

Spacing is provided through `LocalDeskSpacing` (`DeskSpace`) and tightens automatically on short landscape screens (`maxHeight < 500.dp`) to avoid clipping inside bento grids, centering wide tablet layouts up to `widthIn(max = 1120.dp)`.

| Token | Standard (`AiryDeskSpacing`) | Compact Landscape (`< 500.dp`) | Purpose |
| :--- | :---: | :---: | :--- |
| `screenHorizontal` | `24.dp` | `20.dp` | Outer horizontal page margin |
| `screenVertical` | `18.dp` | `14.dp` | Outer vertical page padding |
| `cardGap` | `18.dp` | `14.dp` | Spacing between sibling cards |
| `cardPadding` | `20.dp` | `16.dp` | Inner card padding |
| `sectionGap` | `16.dp` | `12.dp` | Vertical rhythm between sections |
| `itemGap` | `12.dp` | `8.dp` | Compact spacing inside lists/rows |
| `cardCornerRadius` | `24.dp` | `20.dp` | Unified outer corner radius |
| `bottomScrollPadding` | `16.dp` | `12.dp` | Clearance above the floating bottom dock |

### Adaptive Breakpoints

```text
Móvil compacto (< 600.dp ancho)      Tablet / Soporte horizontal (≥ 600.dp ancho)
┌────────────────────────────┐       ┌──────────────────────────┬──────────────────────┐
│ Tira de estado (píldora)   │       │ Estado + Reloj principal │ Medios + Letras vivo │
│ Reloj + Medios (3 líneas)  │       ├──────┬──────┬──────┬─────┴──────────────────────┤
│ Bento telemetría 2×2       │       │ CPU  │ GPU  │ RAM  │ Red (tira de 4 columnas)   │
└────────────────────────────┘       └──────┴──────┴──────┴────────────────────────────┘
```

- **Adaptive Control Deck grid:** `LazyVerticalGrid(columns = GridCells.Adaptive(minSize = 156.dp))` with macro cards, live toggles, power profile selector, and top band of 240° gauges + network chart.
- **Floating pager dock (`pager_floating_dock`):** Navigation dots centered inside a frosted pill (`CircleShape`, `0.75.dp` border) with an elongated indicator in **Editorial Violet / Soft Lavender**.
- **Ergonomic modals:** `fillMaxWidth(0.92f).widthIn(max = 680.dp).fillMaxHeight(0.88f)` to prevent over-stretching on tablets, with backdrop dimming and blur (API 31+) applied inside `graphicsLayer` without recomposing the root screen.
- **Edge-to-Edge safe insets:** `enableEdgeToEdge` synced with the active theme; the ambient backdrop renders behind `WindowInsets.safeDrawing` while interactive content respects safe areas.

---

## 5. Signature Components

### `Modifier.oledAmbientDuotoneBackground()`
- Uses `drawWithCache` to allocate radial brushes and gradients only when viewport dimensions change (zero per-frame allocations during 1 s ticks or scrolling).

### `DeskCard` (3-Tier Frosted Container)
- Supports `Hero`, `Standard`, and `Subtle` visual elevations with a fine `0.75.dp` border and restrained top specular highlight, adapting smoothly between **Ivory Light** and **OLED Obsidian**.
- Interactive cards integrate Material 3 touch ripples (`Surface(onClick = ...)`) and subtle haptic feedback.

### `TelemetryUtilizationGaugeStrip` and `UtilizationArcGauge`
- **Geometry:** Open **240°** arc (`startAngle = 150°`, `sweepAngle = 240°`, `StrokeCap.Round`) with inner radial ticks and a fixed **85 %** threshold tick computed exclusively from `DrawScope.size`.
- **Visual states:**
  - *Normal:* Series accent (Platinum/Slate CPU, Lavender/Violet RAM, Quartz Rose/Orchid GPU) with a soft 4 % top veil.
  - *Elevated (`≥ 75 %`):* Smooth transition to `AccentAmber` with a compact `HIGH` badge.
  - *Alert / Peak (`> 85 %` or thermal threshold °C):* Transition to `AccentCoral`, subtle pulse halo, glowing 85 % tick, and `ALERT` badge.
- **Interaction:** Tapping any gauge triggers haptic feedback and jumps directly to **Live Charts**.

### `SparklineAreaChart`, `CircularRingGauge`, and `RealtimeTelemetryLineChartCard`
- Smooth Bézier curves with memoized `Path`, `Stroke`, and gradient lists (`remember` + `LocalDensity.current`) to eliminate GC pauses on 1 s updates.
- `CircularRingGauge` reads animated state strictly inside the `Canvas` draw block so its centered content never recomposes.
- `RealtimeTelemetryLineChartCard` supports horizontal touch scrubbing over historical samples and switches to `AccentCoral` on active alerts.

### `MediaControllerCard`
- Clean album art, progress bar, and active lyric line in **Editorial Violet / Soft Lavender**, frosted circular buttons, and a high-contrast primary CTA (*Play/Pause*).

---

## 6. Motion Grammar (60 fps)

Animations communicate real state transitions, stay responsive, and respect system accessibility settings:

| Transition | Specification | Trigger & Optimization |
| :--- | :--- | :--- |
| **240° arc sweep** | `spring(DampingRatioNoBouncy, stiffness)` with no bounce | 1 s telemetry updates; read in draw phase (*Canvas*) with 0 container recompositions |
| **Severity color shift** | `animateColorAsState` with damped spring | Crossing Normal / Elevated / Alert (`> 85 %` or °C) |
| **Light ↔ Dark transition** | Single on-demand `Animatable(1f)` (`240 ms`) | Theme switch in `DeskDeckTheme` (avoids multiple permanent `animateColorAsState` instances) |
| **Modal blur & scale** | `animateFloatAsState` read inside `graphicsLayer` | Dialog open/close (scale + `BlurEffect` on API 31+ with zero root recomposition) |
| **Pager dock pill** | `animateDpAsState` (`7.dp` ↔ `22.dp`) | Page swipe or indicator tap |
| **`ack` and alert banners** | `AnimatedVisibility(fadeIn/fadeOut + expandVertically)` | Bridge acknowledgments, thermal alerts, and reconnect bar |

> **Smart pausing:** Animations snap cleanly without lag when the page is off-screen, a modal is open, the app is backgrounded, or `ANIMATOR_DURATION_SCALE == 0f` (reduced motion).

---

## 7. Accessibility and Quality Control

- **Touch targets:** Every button, clickable card, icon, and toggle enforces a minimum `48.dp × 48.dp` size (`minimumInteractiveComponentSize()`).
- **Screen readers and i18n (`EN` / `ES`):** All visible icons, gauges, controls, and errors live in `res/values/strings.xml` (EN) and `res/values-es/strings.xml` (ES) with 1:1 parity across `527` keys validated by `StringResourcesParityTest`, plus `contentDescription` on cards/icons (`semantics(mergeDescendants = true)` on composite cards).
- **Contrast and font scaling:** Primary pairings in **Ivory Light** and **OLED Obsidian** exceed WCAG AA/AAA ratios and honor system font scaling (`sp`).
- **Automated verification:** Every primary control exposes a deterministic `Modifier.testTag("snake_case")` validated by Compose UI tests under Robolectric.
