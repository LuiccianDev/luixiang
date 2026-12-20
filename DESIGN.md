# DESIGN.md — Luixiang Desktop Notch Studio

Sistema de diseño oficial de **Luixiang Desktop Notch Studio** (**v0.1.0**). Define la constitución visual, identidad de marca, tokens de color, escala tipográfica, geometría concéntrica de carcasas, componentes de producción, física de movimiento y disciplina de interfaz tanto para el estudio web (React 19 + Tailwind v4 + WebGL) como para el runtime nativo de Windows (`/rust-windows` · DirectComposition + Direct2D + `wgpu`).

---

## 1. Filosofía Estética y Orden de Prioridad

Cuando dos decisiones de interfaz compiten, se resuelven siempre en este orden estricto:

1. **Función real:** Todo control visible ejecuta una acción o transición real; nunca botones decorativos, simuladores de pruebas expuestos en producción, contadores inventados ni cajas vacías.
2. **Legibilidad y accesibilidad:** Contraste WCAG AA (`≥ 4.5:1` texto normal, `≥ 3:1` texto grande y elementos gráficos), foco visible (`focus-visible:outline-2 focus-visible:outline-white/60`) y respeto absoluto a `prefers-reduced-motion`.
3. **Integridad geométrica:** Contención interior estricta dentro del notch (`overflow: clip`), cero sangrado WebGL fuera de esquinas y controles de una sola línea (`whitespace-nowrap shrink-0`).
4. **Matemática espacial y concentricidad:** El padding exterior del contenedor es siempre mayor o igual que el espacio entre hijos, y todo radio interior obedece `r_inner = r_outer - inset`.
5. **Restricción visual OLED:** Superficies sobrias, escritorio despejado al arrancar (`settingsModalOpen = false`), silencio visual en reposo y luz concentrada únicamente donde comunica actividad o estado.

### 1.1 Identidad de Marca (`PrismaticFoxLogo`)

- **Símbolo oficial:** Mascota minimalista **Prismatic Fox** construida a partir de **6 facetas geométricas sólidas** separadas por cortes prismáticos de espacio negativo uniforme que forman sutilmente los ojos y la silueta del zorro (`src/components/settings/BrandLogo.tsx`, `viewBox="0 0 48 48"`).
- **Presentación sin caja:** Se muestra en **blanco puro (`#FFFFFF`) sin contenedor, borde ni fondo detrás** en la cabecera de *Acerca de* (`AboutTab.tsx`) y sobre superficies oscuras.
- **Assets vectoriales adaptativos:** `public/assets/logo-prismatic-fox.svg` (blanco puro para modo oscuro / OLED) y `public/assets/logo-prismatic-fox-dark.svg` (obsidiana `#090B10` para documentos Markdown en modo claro).

---

## 2. Sistema de Temas y Tokens de Color (`src/index.css`)

Distribución **60-30-10**:
- **60% lienzo neutral profundo** (escritorio `#111319` o carcasa OLED `#000000`).
- **30% superficies estructurales y texto secundario** (bordes hairline `6%–11%` blanco, texto `#9498A3`).
- **10% acento funcional** (controles activos blanco puro `#FFFFFF` o estado semántico estrictamente acompañado de etiqueta de texto).

### 2.1 Tema `oled` (Negro Puro — Predeterminado)

| Token CSS | Valor | Uso |
| :--- | :--- | :--- |
| `--desktop-dark` | `#111319` | Lienzo de escritorio en escenario oscuro |
| `--desktop-light` | `#E2E7F0` | Lienzo de escritorio en escenario claro |
| `--notch-bg` | `#000000` | Superficie principal de la carcasa OLED |
| `--notch-ear` | `#000000` | Orejas cóncavas superiores en modo Notch anclado |
| `--notch-border` | `rgba(255, 255, 255, 0.11)` | Hairline perimetral (exclusivo de Isla Flotante) |
| `--text-1` | `#FFFFFF` | Títulos, valores activos y controles primarios |
| `--text-2` | `#9498A3` | Descripciones y etiquetas secundarias |
| `--text-3` | `#646976` | Metadatos de baja jerarquía y separadores |
| `--pill-bg` | `rgba(255, 255, 255, 0.085)` | Superficie de tarjetas internas y controles segmentados |
| `--pill-hover` | `rgba(255, 255, 255, 0.16)` | Hover de controles interactivos dentro del notch |
| `--row-hover` | `rgba(255, 255, 255, 0.055)` | Resaltado sutil de filas densas |
| `--track-bg` | `rgba(255, 255, 255, 0.14)` | Carriles de barras de progreso y sliders |
| `--accent-solid` | `#818CF8` | Acento técnico para cursor IA y alertas |
| `--accent-pos` | `#34D399` | Estado nominal / conectado / completado |
| `--accent-water` | `#38BDF8` | Hidratación / acento frío |

### 2.2 Tema `liquid_glass` (Una Sola Capa — Regla Anti-Apilamiento)

| Token CSS | Valor base | Regla de implementación |
| :--- | :--- | :--- |
| `--notch-bg` | `rgba(14, 14, 18, 0.62)` | Ajustado dinámicamente por luminancia del fondo HD (`wallpaper.ts`) |
| `--notch-blur` | `22px` | Aplicado **únicamente** en la carcasa exterior |
| `--notch-sat` | `145%` | Saturación óptica del vidrio exterior |
| `--pill-bg` | `rgba(24, 24, 30, 0.72)` | Superficie opaca/semiopaca interna **sin** `backdrop-filter` apilado |

> **Regla obligatoria de vidrio monocapa:** Ninguna tarjeta interna dentro de `.notch-inner-clip` puede aplicar `backdrop-blur` adicional (`src/index.css` fuerza `backdrop-filter: none` en hijos internos). Esto evita pérdida de contraste y caídas de FPS en DirectComposition / WebGL.

### 2.3 Colores Semánticos (Nunca Solo por Tono)

Todo estado crítico combina icono o etiqueta textual explícita con uno de tres tonos semánticos:
- **Nominal / Activo / Vinculado:** `#34D399` (`text-emerald-400`)
- **Advertencia / Pendiente / Script Runner:** `#FBBF24` / `#D97706` (`text-amber-400`)
- **Error / Revocado / Crítico:** `#F87171` / `#DC2626` (`text-red-400`)

---

## 3. Tipografía y Jerarquía

Regla **2 + 1** (una familia UI geométrica y una monospace técnica):

| Rol | Familia (`src/index.css`) | Tamaños y pesos | Reglas |
| :--- | :--- | :--- | :--- |
| **Interfaz y encabezados** | `Plus Jakarta Sans`, fallback nativo `Segoe UI Variable` | Títulos panel: `17px` SemiBold (`-0.015em`) · Secciones: `14.5px` SemiBold (`-0.012em`) · Filas: `13.5px` Medium · Cuerpo/ayuda: `12px` Regular (`leading-[1.6]`, `max-w-[58ch]–62ch`) | Sin abusar de mayúsculas; solo títulos de grupo en sidebar a `10px` (`tracking-[0.06em]`) |
| **Datos, atajos, FPS, IPC** | `JetBrains Mono` (`.font-mono-tech`) | `10px`–`12.5px` Medium/SemiBold | Siempre con `font-variant-numeric: tabular-nums` para evitar saltos horizontales |

---

## 4. Geometría de Carcasas, Concentricidad y Escala

### 4.1 Modos de Carcasa Superior (`src/engine/scale.ts`, `rust-windows/src/shell_metrics.rs`)

| Parámetro | Modo `Notch` (Anclado) | Modo `Floating Island` |
| :--- | :--- | :--- |
| **Margen superior** | `0 DIP` pegado al borde superior del monitor | `10 DIP` despegado del borde superior |
| **Borde perimetral exterior** | **Prohibido (`false`)** — nunca dibuja línea exterior, incluso sobre fondos claros | Hairline sutil (`rgba(255,255,255,0.11)`–`0.16`) |
| **Tamaño compacto (reposo)** | `144×30 DIP` (ojos) / `200×36 DIP` (media) | `144×30 DIP` / `200×36 DIP` con `r = 18 DIP` |
| **Radio exterior expandido** | `0` arriba (+ orejas cóncavas `20 DIP`) y `30–40 DIP` abajo | `30–34 DIP` continuo en las 4 esquinas |
| **Radio interno de tarjetas** | `r_outer - inset` (`16–24 DIP`) | `r_outer - 14` (`16–20 DIP`) |
| **Niveles de escala multimonitor** | 5 niveles: `100%`, `105%`, `110%`, `115%`, `120%` | 5 niveles: `100%`, `105%`, `110%`, `115%`, `120%` |
| **Burbujas concurrentes** | `36×36 DIP` OLED a izquierda/derecha del notch | `36×36 DIP` OLED a izquierda/derecha |

### 4.2 Dock Flotante Inferior y Puente de Hit-Testing (`src/components/Dock.tsx`)

- Separación visual debajo del notch expandido: `10 DIP` (`pt-2.5` cuando está en modo flotante).
- Altura de cápsula del Dock: `40 DIP`, ancho compacto centrado.
- **Barra principal y popover `"Más" / "More"`:** Incluye `Home`, `File Tray`, `Más` (`More`), `Ask AI` (monocromático sobrio con indicador propio) y `Portapapeles`. El popover secundario organiza 7 módulos en grilla simétrica de 2 columnas (`Face Camera`, `Música`, `Audio`, `Pomodoro`, `System Stats`, `Todo`, `Agua` en `col-span-2`) más el botón `Configuración`.
- **Regla anti-colapso:** El hueco vertical de `10 DIP` entre el notch superior y el Dock Flotante incorpora un puente invisible interactivo (sin bloquear el resto del escritorio a los lados) y retardo de gracia al salir con el puntero, evitando que el notch se cierre al desplazar el cursor hacia los botones del Dock.

### 4.3 Notch Lateral y Tarjeta de Aprobación de Agentes

- **Notch Lateral (`SideNotch.tsx`):** Anclaje izquierdo o derecho para HUD vertical de volumen/brillo (16 segmentos), toggles reales en nativo de **No molestar del Notch** (`Bell` con tinte ámbar discreto) + **Stay Awake** (`Coffee`), y píldora de dictado escalable (`80%`, `90%`, `100%`) con captura aislada del Notch superior.
- **Face Camera WYSIWYG (`Camera.tsx`, `src/engine/cameraFrame.ts`):** Selector limpio `1:1`, `4:3` y `16:9` con recorte centrado libre de barras negras simétricas del driver y captura real PNG al portapapeles (`ClipboardItem` `image/png` con descarga `.png` de respaldo).
- **Tarjeta de Aprobación de Agentes (`AgentApprovalCard.tsx`):** Vista interactiva dentro del Notch superior para solicitudes de permisos MCP/hooks y decisiones multi-opción:
  - **Cabecera:** Icono semántico (`ShieldCheck` esmeralda para binario firmado con Authenticode vs. `AlertTriangle` ámbar para *script runners* como `node.exe` / `python.exe`), nombre del cliente + título truncable, etiqueta de espejo **DeskDeck** cuando está activo, contador regresivo `tabular-nums` de `120 s` (cambia a ámbar con `≤ 30 s`) y controles compactos de bloqueo de sesión y rechazo.
  - **Cuerpo:** Descripción en máximo 2 líneas (`line-clamp-2`) y bloque monospace hairline opcional para vista previa del comando.
  - **Acciones:** En modo permiso: `Denegar` (tinte rojo sutil a la izquierda), `Permitir siempre` (hairline neutro) y `Permitir` (botón primario blanco puro `#FFFFFF` con texto negro). En modo selección (*choice*): grilla uniforme de 3 columnas con la primera opción destacada como acción primaria.

---

## 5. Ventana de Configuración (`SettingsModal.tsx` y `src/components/settings/`)

- **Inicio limpio:** `SettingsModal` arranca cerrado (`settingsModalOpen = false`) y se carga de forma diferida (`React.lazy` + `Suspense` con enganche de primera apertura para preservar su animación de salida en `AnimatePresence`).
- **Dimensiones del contenedor:** En modal web `max-w-[940px]`, altura `min(680px, 90vh)`, `rounded-[22px]`; en escritorio nativo Tauri v2 ventana standalone `960×680`, fondo base `#06070A`, sombra única de elevación `0 32px 90px rgba(0,0,0,0.72)`.
- **Sidebar izquierdo:** `238px` en escritorio (`sm:w-[238px]`), `#07080C/88`, `border-r border-white/[0.07]`, organizado en **4 grupos** y **11 pestañas** bilingües (`EN`/`ES`):
  - **Sistema / System:** `General`, `Seguridad` (`Security`)
  - **Notch:** `Notch Superior` (`Top Notch`), `Notch Lateral` (`Side Notch`), `Apariencia y Luz` (`Appearance & Glow`), `Ojos y Gestos` (`Eyes & Gestures`)
  - **Voz y Controles / Voice & Controls:** `Audio y SFX` (`Audio & SFX`), `Dictado` (`Dictation`), `Atajos` (`Shortcuts`)
  - **Integraciones / Integrations:** `Conexiones` (`Connections`), `Acerca de` (`About`)
- **Primitivas obligatorias (`src/components/settings/ui.tsx`):**
  - `SectionGroup`: Encabezado con borde inferior `border-white/[0.08]`, subtítulo limitado a `62ch`, acción opcional derecha y filas separadas con `divide-y divide-white/[0.06]`.
  - `SettingRow`: Altura mínima `76px`, espaciado vertical `py-5`, título + descripción a la izquierda y control a la derecha.
  - `ToggleSwitch`: `36×20px`, blanco puro activo con perilla negra, `role="switch"` y `aria-checked`.
  - `SegmentedControl`: `30px` de alto, `rounded-[9px]`, fondo `white/[0.06]`, opción activa `bg-white text-black` siempre en una sola línea.
  - `SliderRow`: Carril fino de `3px` (`.studio-range`) + lectura numérica tabular de ancho fijo (`w-12`).
- **Conexiones minimalistas de producción (`ConnectionsTab.tsx` + `connections/`):**
  - Exactamente **3 sub-pestañas** en control segmentado limpio: **Bóveda IA**, **Android Bridge** y **MCP y Agentes** (prohibido reintroducir pestañas *Sandbox* o simuladores en producción).
  - **Tabla de auditoría sin payloads (`0 B`):** Usa `table-fixed` con anchos explícitos de columna (`Hora`, `Canal`, `Cliente`, `Acción`, `Resultado`) y truncado seguro (`truncate`) para evitar cualquier solapamiento de texto o desbordamiento horizontal.
- **Vistas previas fieles al escritorio real:**
  - **Ojos y Gestos (`EyesTab.tsx` + `EyesPreviewWebGLAura.tsx`):** Renderiza el fondo de escritorio activo real (`top center / cover`), scrim oscuro inferior (`from-black/90 via-black/58 to-transparent`), silueta OLED de Notch (con orejas cóncavas) o Isla Flotante y el aura fluida WebGL reactiva en vivo detrás de `<ExpressiveNotchEyes />`.
  - **Audio y SFX (`AudioSfxTab.tsx`) y Dictado (`DictationTab.tsx`):** Separan limpiamente el selector de micrófono, los filtros DSP (`AGC`/`NS`/`AEC`), la calibración ambiental de 2 s y los SFX Glass Marimba en `AudioSfxTab.tsx`, dejando en `DictationTab.tsx` el modo Gemini SMART, estilo visual (`Dictation Pill`, `Dictation Card`, `Notch Lateral`), escala lateral y scratchpad.

---

## 6. Motor Óptico, Ojos del Notch y Movimiento

### 6.1 Living Glow WebGL y WGSL 60 FPS (`src/engine/fluid.ts`, `src/engine/glow.ts`, `rust-windows/src/living_glow.wgsl`)
- Renderizado WebGL en dos pasadas sobre FBO a **1/4 de resolución** (`resolveFixedQuarterFboSize`) con dispersión cromática RGB en **un solo paso** (**3 planos de profundidad por píxel** frente a los 7 previos, sin `pow()`, usando `exp2()` compatible con GLSL ES 1.0) y medidor de FPS en tiempo real (`src/engine/telemetry.ts`) para certificar **60 FPS estables** durante la expansión del notch.
- Shader nativo `living_glow.wgsl` optimizado con elevación de trigonometría a `vs_main` (`@interpolate(flat)`), evaluación SIMD `vec4` + `exp2()` y alpha perceptual sin `sqrt()` (**~58% menos ALU/px** manteniendo intacto el buffer `WgpuPackedGlowUniforms` de 160 B).
- **Contención total:** Ningún halo o brillo del Living Glow puede sobresalir de los límites de `.notch-shell`.
- **Modo Alta Frecuencia y BPM Sync:** Realce sutil interior en bordes (`src/engine/rim.ts`) sincronizado al BPM de la pista activa (`src/engine/rhythm.ts`).
- **Disciplina GPU y cero reflows por frame:** Todo canvas WebGL/2D (incluido `SettingsAmbientCanvas`) obtiene sus dimensiones mediante `ResizeObserver` en lugar de consultar `getBoundingClientRect()` dentro de `requestAnimationFrame`, y pausa su renderizado cuando la pestaña/ventana entra en estado oculto (`document.hidden`).

### 6.2 Ojos Expresivos del Notch en Reposo (`src/engine/eyes.ts`, `src/components/MiniNotch.tsx`, `src/components/ExpressiveEyes.tsx`)
- 5 gestos configurables individualmente: **Guiño y parpadeo doble** (`wink`), **Felices arqueados `^ ^`** (`happy`), **Mirada curiosa con inclinación** (`curious`), **Somnolientos tras inactividad** (`sleepy`) y **Brillo estelar `✦`** (`starry`).
- 3 perfiles de personalidad (`calm`, `balanced`, `playful`) + seguimiento sutil al puntero + modo silencioso automático cuando el Notch Lateral está en enfoque `silent` o `sleep`.

### 6.3 Ciclo de Vida de Animaciones (`LiveActivityPresentationPhase`)
1. **`Entering` (~180 ms):** Interpolación spring (`--spring: cubic-bezier(0.22, 1, 0.36, 1)`) solo sobre geometría/transform.
2. **`Steady`:** Fase estable donde corren shaders WebGL, pulso BPM y lecturas periódicas (en capas memoizadas con `React.memo`).
3. **`Leaving` (~100 ms):** Atenuación rápida de opacidad antes de colapsar, conservada también en los overlays cargados con `React.lazy`.
4. **Presupuesto de feedback:** Toda micro-interacción (hover, toggle, botones, copiado) responde en `≤ 200 ms` animando únicamente `transform` y `opacity`.

---

## 7. Prohibiciones Anti-Slop (Checklist Visual)

- **Cero píldoras estáticas** para metadatos, estados o etiquetas informativas; usar texto limpio separado por `·`.
- **Cero puntos pulsantes decorativos** (`animate-pulse`) junto a encabezados o títulos.
- **Cero tarjetas dentro de tarjetas** con múltiples bordes anidados.
- **Cero bordes izquierdos gruesos** (`border-l-4`, `border-l-2` de color).
- **Cero paneles de prueba o sandbox en producción** dentro de la ventana de Configuración.
- **Cero campos de texto para API keys crudas** en la interfaz del navegador; las credenciales se representan mediante slots de bóveda (`luixiang/gemini_api`) y acciones IPC hacia Windows DPAPI o secretos de servidor.
- **Cero barras de telemetría ornamental** o puntajes ficticios fuera de herramientas explícitas solicitadas por el usuario (como el medidor real de FPS WebGL en Studio).
