# DESIGN.md — Sistema de Diseño Visual de DeskDeck

> **Claro Ivory (*Ivory Light*) & Oscuro OLED (*OLED Obsidian*) · Estética Editorial Violeta-Lavanda sobre Vidrio Esmerilado**
>
> **Portada:** [DeskDeck README](README.md) · **Protocolo:** [Contrato v1.2](docs/BRIDGE_PROTOCOL.md) · **Arquitectura:** [Arquitectura y Rendimiento](docs/ARCHITECTURE.md)

Este documento define el lenguaje visual, la arquitectura cromática dual, la escala tipográfica, el ritmo espacial adaptable, la gramática de movimiento a 60 fps y los patrones de componentes de **DeskDeck (Android)**. Cada token aquí especificado corresponde directamente a `com.luixiang.deskdeck.ui.theme` y `com.luixiang.deskdeck.ui.components`.

---

## 1. Filosofía de Diseño

DeskDeck permanece durante horas en un soporte junto al monitor de escritorio. Su interfaz combina claridad editorial, contraste reposado y lectura periférica inmediata en dos temas cuidadosamente calibrados:

- **Sistema Dual Calibrado (*Claro Ivory* + *Oscuro OLED*):** El usuario puede elegir entre **Claro**, **Oscuro** o **Sistema** desde la barra de navegación rápida o *Ajustes del Puente*. Se omite intencionalmente *Material You Dynamic Color* para preservar el equilibrio cromático entre el fondo ambiental violeta-melocotón, el vidrio esmerilado y los indicadores de telemetría.
- **Malla Ambiental Dúo en Banda Superior:** Un gradiente radial multicapa **Violeta-Melocotón** en caché GPU (`OledAmbientCanvas.kt`) ilumina el 42–48 % superior del lienzo y se funde suavemente hacia marfil cálido (`#F7F6F2`) en modo Claro o negro OLED puro (`#000000`) en modo Oscuro.
- **Armonía Violeta Editorial y Lavanda Suave:** Los controles activos, pestañas, selecciones y estados de navegación adoptan **Violeta Editorial (`#6D4CD4`)** en modo Claro y **Lavanda Suave (`#C7B2FF`)** en modo Oscuro, reemplazando por completo paletas estridentes o multicolores.
- **Disciplina Semántica de Estados:**
  - **Menta sutil** (`#1F7A68` claro / `#7CE0C3` oscuro) se reserva exclusivamente para estados positivos (*OK*, puente conectado, verificaciones válidas y latencia óptima).
  - **Ámbar** comunica carga elevada (`≥ 75 %`) o reconexión en curso.
  - **Coral** (`#DC2626` claro / `#EF4444` oscuro) se reserva estrictamente para alertas críticas, picos `> 85 %`, exceso térmico (°C), errores y acciones destructivas confirmadas.
- **Diseño Adaptable Primero:** Las vistas escalan con `BoxWithConstraints` y espaciado sensible a la altura desde teléfonos compactos hasta modo escritorio horizontal, plegables y tablets.

---

## 2. Sistema de Color y Tokens Semánticos

Todos los composables consumen tokens semánticos mediante `LocalDeskColors` (`Color.kt`) y `MaterialTheme.colorScheme`. **Quedan prohibidos los colores hexadecimales escritos directamente en composables.**

### Lienzo, Vidrio Esmerilado en 3 Niveles y Tipografía

| Token Semántico | Rol Visual | Oscuro OLED (`OLED Obsidian`) | Claro Ivory (`Ivory Light`) |
| :--- | :--- | :---: | :---: |
| `DeskBackground` | Lienzo raíz del viewport | `#000000` | `#F7F6F2` |
| `OledGlassSurfaceHero` | Tarjetas principales de nivel *Hero* | `#D412141B` | `#E6FAF9F6` |
| `OledGlassSurface` | Tarjetas estándar esmeriladas | `#CC0E1016` | `#D9F7F5F1` |
| `OledGlassSurfaceSubtle` | Contenedores secundarios ligeros | `#A60A0B10` | `#A6EFECE6` |
| `DeskSurface` | Modales, hojas y paneles sólidos | `#0E0F14` | `#FFFFFF` |
| `DeskSurfaceElevated` | Campos de entrada, controles internos, chips | `#181A22` | `#EFEDE8` |
| `DeskSurfacePill` | Pistas de deslizadores y píldoras secundarias | `#222530` | `#E7E4DD` |
| `OledGlassBorder` | Borde fino (`0.75.dp`) de tarjetas esmeriladas | `#14FFFFFF` | `#1514161D` |
| `OledGlassControl` | Botones circulares y píldoras traslúcidas | `#16FFFFFF` | `#0F14161D` |
| `DeskBorder` | Divisores sutiles y marcos base | `#252834` | `#1F14161D` |
| `DeskTextPrimary` | Titulares y lecturas numéricas principales | `#F7F8FA` | `#111216` |
| `DeskTextSecondary` | Subtítulos, encabezados y etiquetas | `#9A9EAB` | `#565A66` |
| `DeskTextMuted` | Metadatos terciarios, marcas de tiempo y unidades | `#636878` | `#7D8290` |

### Malla Ambiental Dúo (Banda Superior)

| Capa Ambiental | Oscuro OLED | Claro Ivory |
| :--- | :---: | :---: |
| Lóbulo superior izquierdo (Violeta) | `#744EC9` (`#34225E` base) | `#8F6CEB` (`#C2AEF5` suave) |
| Puente central (Malva / Rosa) | `#A65D91` | `#E082BA` |
| Lóbulo superior derecho (Melocotón) | `#E98A64` (`#6B392E` base) | `#F58E66` (`#F9C1A7` suave) |

### Acentos Interactivos, Series de Hardware y Estados

| Token | Dominio y Significado | Oscuro OLED (Tinta) | Claro Ivory (Tinta) |
| :--- | :--- | :---: | :---: |
| `OledCtaWhite` | Acciones primarias (*Play/Pause*, *Save & Connect*, *Allow*) | `#FFFFFF` (`#050507`) | `#141417` (`#FFFFFF`) |
| `OledActiveLime` | Acento activo principal (pestañas, filtros, toggles, píldora activa) | `#C7B2FF` (`#0C0A14`) | `#6D4CD4` (`#FFFFFF`) |
| `OledActiveLimeInk` | Tinta de acento sobre superficies claras u oscuras | `#C7B2FF` | `#5B3CC4` |
| `OledTelemetryPlatinum` | Serie **CPU**, iconos monocromos y deslizadores de audio | `#F2F4F8` | `#1F2430` |
| `OledTelemetryLavender` | Serie **RAM** y presión de memoria | `#B7A6E8` | `#6D4CD4` |
| `OledTelemetryOrchid` | Serie **GPU** en arcos y gráficas | `#E6A2D0` | `#B84C8A` |
| `OledTelemetryChampagne` | Serie **Red** y acentos de clima ambiental | `#E0B094` | `#C46F52` |
| `AccentGreen` | **Solo OK:** conexión activa, firma verificada, `ack`, ping óptimo | `#7CE0C3` | `#1F7A68` |
| `AccentAmber` | Carga elevada (`≥ 75 %`), reconexión automática | `#E8B776` | `#B46910` |
| `AccentCoral` | **Solo alertas:** picos `> 85 %`, límite térmico, errores, energía | `#EF4444` (`#FFFFFF`) | `#DC2626` (`#FFFFFF`) |

> **Nota técnica:** El nombre interno de algunos tokens (`OledActiveLime`, `OledCtaWhite`) se conserva por estabilidad de API interna, pero sus valores semánticos resuelven siempre la paleta **Violeta Editorial / Lavanda Suave** en ambos modos.

---

## 3. Tipografía y Jerarquía

DeskDeck empaqueta localmente dos tipografías en `app/src/main/res/font/` (sin fuentes descargables en red):

- **`PlusJakartaSans`**: sans-serif geométrica humanista para encabezados, etiquetas, tarjetas y textos de interfaz.
- **`JetBrainsMono`**: monoespaciada para porcentajes en vivo, temperaturas, relojes, puertos, `requestId` y métricas de 1 s, evitando vibración horizontal al cambiar los dígitos.

| Estilo (`DeskTypography`) | Familia | Peso | Tamaño / Interlineado | Tracking | Uso |
| :--- | :--- | :--- | :---: | :---: | :--- |
| `displayLarge` | PlusJakartaSans | Light | `68sp / 72sp` | `-2.0sp` | Reloj digital principal |
| `displayMedium` | PlusJakartaSans | Regular | `40sp / 44sp` | `-1.0sp` | Reloj ambiental y diales |
| `headlineMedium` | PlusJakartaSans | SemiBold | `26sp / 32sp` | `-0.5sp` | Lecturas primarias de telemetría |
| `titleLarge` | PlusJakartaSans | SemiBold | `20sp / 26sp` | `0sp` | Títulos de página y modales |
| `titleMedium` | PlusJakartaSans | SemiBold | `16sp / 22sp` | `0sp` | Encabezados de sección y tarjeta |
| `bodyLarge` | PlusJakartaSans | Regular | `15sp / 20sp` | `0sp` | Filas interactivas y notas |
| `bodyMedium` | PlusJakartaSans | Regular | `13sp / 18sp` | `0sp` | Descripciones y subtítulos |
| `labelLarge` | PlusJakartaSans | SemiBold | `13sp / 18sp` | `+0.4sp` | Botones, pestañas y selectores |
| `labelMedium` | PlusJakartaSans | Bold | `11sp / 14sp` | `+1.4sp` | Micro-encabezados en mayúsculas |
| `labelSmall` | JetBrainsMono | Medium | `11sp / 14sp` | `0sp` | Insignias en vivo, temporizadores y `ack` |

---

## 4. Ritmo Espacial y Diseño Adaptable

El espaciado se distribuye vía `LocalDeskSpacing` (`DeskSpace`) y se compacta automáticamente en pantallas horizontales bajas (`maxHeight < 500.dp`) para evitar recortes en cuadrículas bento, centrando la interfaz en tablets anchas hasta `widthIn(max = 1120.dp)`.

| Token | Estándar (`AiryDeskSpacing`) | Horizontal compacto (`< 500.dp`) | Propósito |
| :--- | :---: | :---: | :--- |
| `screenHorizontal` | `24.dp` | `20.dp` | Margen horizontal exterior de página |
| `screenVertical` | `18.dp` | `14.dp` | Relleno vertical exterior de página |
| `cardGap` | `18.dp` | `14.dp` | Separación entre tarjetas hermanas |
| `cardPadding` | `20.dp` | `16.dp` | Relleno interno de tarjetas |
| `sectionGap` | `16.dp` | `12.dp` | Ritmo vertical entre secciones |
| `itemGap` | `12.dp` | `8.dp` | Separación compacta en listas/filas |
| `cardCornerRadius` | `24.dp` | `20.dp` | Radio unificado de esquinas exteriores |
| `bottomScrollPadding` | `16.dp` | `12.dp` | Espacio libre sobre la cápsula flotante inferior |

### Puntos de Ruptura Adaptables

```text
Móvil compacto (< 600.dp ancho)      Tablet / Soporte horizontal (≥ 600.dp ancho)
┌────────────────────────────┐       ┌──────────────────────────┬──────────────────────┐
│ Tira de estado (píldora)   │       │ Estado + Reloj principal │ Medios + Letras vivo │
│ Reloj + Medios (3 líneas)  │       ├──────┬──────┬──────┬─────┴──────────────────────┤
│ Bento telemetría 2×2       │       │ CPU  │ GPU  │ RAM  │ Red (tira de 4 columnas)   │
└────────────────────────────┘       └──────┴──────┴──────┴────────────────────────────┘
```

- **Cuadrícula adaptable de Control Deck:** `LazyVerticalGrid(columns = GridCells.Adaptive(minSize = 156.dp))` con tarjetas de macros, interruptores en vivo, perfil de energía y banda superior de medidores de 240° + gráfica de red.
- **Cápsula flotante del carrusel (`pager_floating_dock`):** Puntos de navegación centrados dentro de una píldora esmerilada (`CircleShape`, borde `0.75.dp`) con indicador alargado en tono **Violeta Editorial / Lavanda Suave**.
- **Modales ergonómicos:** `fillMaxWidth(0.92f).widthIn(max = 680.dp).fillMaxHeight(0.88f)` para evitar estiramiento en tablets, con oscurecimiento y desenfoque de fondo (API 31+) aplicados en `graphicsLayer` sin recomponer la pantalla raíz.
- **Bordes seguros (*Edge-to-Edge*):** `enableEdgeToEdge` sincronizado con el tema activo; el fondo ambiental se dibuja bajo `WindowInsets.safeDrawing` mientras el contenido interactivo respeta las áreas seguras.

---

## 5. Componentes Característicos

### `Modifier.oledAmbientDuotoneBackground()`
- Utiliza `drawWithCache` para asignar pinceles radiales y degradados únicamente cuando cambian las dimensiones del viewport (cero asignaciones por fotograma durante pulsos de 1 s o desplazamientos).

### `DeskCard` (Contenedor Esmerilado en 3 Niveles)
- Soporta elevaciones visuales `Hero`, `Standard` y `Subtle` con borde fino de `0.75.dp` y brillo especular superior contenido, adaptándose suavemente entre **Ivory Light** y **OLED Obsidian**.
- Las tarjetas interactivas integran ondas táctiles Material 3 (`Surface(onClick = ...)`) y respuesta háptica discreta.

### `TelemetryUtilizationGaugeStrip` y `UtilizationArcGauge`
- **Geometría:** Arco abierto de **240°** (`startAngle = 150°`, `sweepAngle = 240°`, `StrokeCap.Round`) con marcas radiales interiores y marca fija de umbral al **85 %** trazadas exclusivamente desde `DrawScope.size`.
- **Estados visuales:**
  - *Normal:* Acento de serie (Platino/Pizarra CPU, Lavanda/Violeta RAM, Rosa Cuarzo/Orquídea GPU) con un velo superior suave del 4 %.
  - *Elevado (`≥ 75 %`):* Transición suave a `AccentAmber` con insignia compacta `HIGH`.
  - *Alerta / Pico (`> 85 %` o umbral térmico °C):* Transición a `AccentCoral`, halo de pulso sutil, marca luminosa al 85 % e insignia `ALERT`.
- **Interacción:** Un toque en cualquier medidor ofrece respuesta háptica y navega directamente a **Live Charts**.

### `SparklineAreaChart`, `CircularRingGauge` y `RealtimeTelemetryLineChartCard`
- Curvas Bézier suaves con objetos `Path`, `Stroke` y listas de gradiente memorizados (`remember` + `LocalDensity.current`) para eliminar pausas de GC en actualizaciones de 1 s.
- `CircularRingGauge` lee el estado animado estrictamente dentro del bloque `Canvas` de dibujo para no recomponer su contenido central.
- `RealtimeTelemetryLineChartCard` permite inspección táctil horizontal (*touch scrub*) sobre muestras históricas y cambia a `AccentCoral` ante alertas activas.

### `MediaControllerCard`
- Carátula limpia, barra de progreso y línea activa de letra en tono **Violeta Editorial / Lavanda Suave**, botones circulares esmerilados y CTA principal de alto contraste (*Play/Pause*).

---

## 6. Gramática de Movimiento (60 fps)

Las animaciones comunican cambios de estado reales, permanecen ágiles y respetan la accesibilidad del sistema:

| Transición | Especificación | Disparo y Optimización |
| :--- | :--- | :--- |
| **Barrido de arcos 240°** | `spring(DampingRatioNoBouncy, stiffness)` sin rebote | Actualizaciones de telemetría 1 s; lectura en fase de dibujo (*Canvas*) con 0 recomposiciones del contenedor |
| **Cambio de color de severidad** | `animateColorAsState` con resorte amortiguado | Cruce entre Normal / Elevado / Alerta (`> 85 %` o °C) |
| **Transición Claro ↔ Oscuro** | Un único `Animatable(1f)` bajo demanda (`240 ms`) | Cambio de tema en `DeskDeckTheme` (sin múltiples `animateColorAsState` permanentes) |
| **Desenfoque y escala modal** | `animateFloatAsState` leído en `graphicsLayer` | Apertura/cierre de diálogos (escala + `BlurEffect` en API 31+ sin recomposición raíz) |
| **Píldora del carrusel** | `animateDpAsState` (`7.dp` ↔ `22.dp`) | Deslizamiento de página o toque en indicador |
| **Banners de `ack` y alertas** | `AnimatedVisibility(fadeIn/fadeOut + expandVertically)` | Confirmaciones del puente, alertas térmicas y barra de reconexión |

> **Pausa inteligente:** Las animaciones se ajustan instantáneamente sin lag cuando la página está fuera de pantalla, hay un modal abierto, la app pasa a segundo plano o `ANIMATOR_DURATION_SCALE == 0f` (reducción de movimiento).

---

## 7. Accesibilidad y Control de Calidad

- **Áreas táctiles:** Todo botón, tarjeta clicable, icono e interruptor garantiza un tamaño mínimo de `48.dp × 48.dp` (`minimumInteractiveComponentSize()`).
- **Lectores de pantalla e i18n (`EN` / `ES`):** Todos los iconos, medidores, controles y errores visibles residen en `res/values/strings.xml` (EN) y `res/values-es/strings.xml` (ES) con paridad 1:1 de `527` claves validada por `StringResourcesParityTest`, y `contentDescription` en tarjetas/iconos (`semantics(mergeDescendants = true)` en tarjetas compuestas).
- **Contraste y escalado tipográfico:** Las combinaciones primarias en **Ivory Light** y **OLED Obsidian** superan ratios WCAG AA/AAA y respetan la escala de fuente (`sp`) del sistema.
- **Verificación automatizada:** Cada control principal expone un `Modifier.testTag("snake_case")` determinista validado por pruebas Compose UI con Robolectric.
