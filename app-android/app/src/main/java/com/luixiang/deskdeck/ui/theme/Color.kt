package com.luixiang.deskdeck.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color

// --- OLED Obsidian & Ambient Duotone Mesh Palette (Dark Mode) ---
val DarkDeskBg = Color(0xFF000000)
val DarkDeskSurface = Color(0xFF0C0D12)
val DarkDeskSurfaceTinted = Color(0xFF12141B)
val DarkDeskSurfaceElevated = Color(0xFF161922)
val DarkDeskSurfacePill = Color(0xFF202430)
val DarkDeskBorder = Color(0x24FFFFFF)
val DarkDeskBorderBright = Color(0x3DFFFFFF)
val DarkDeskTextPrimary = Color(0xFFF7F8FC)
val DarkDeskTextSecondary = Color(0xFFA2A6B8)
val DarkDeskTextMuted = Color(0xFF6B7082)
val DarkDeskOnAccent = Color(0xFF140D18)
val DarkDeskOnDanger = Color(0xFFFFFFFF)

// Signature OLED Editorial Luminous Blush-Rose Pearl Lobes (Dark — Bright Almost-Rosy Ivory fading into #000000)
val OledAmbientViolet = Color(0xFFFDF0F3)
val OledAmbientVioletDeep = Color(0xFFE6C2CC)
val OledAmbientMidBlend = Color(0xFFF9E0E7)
val OledAmbientPeach = Color(0xFFF4D5DE)
val OledAmbientPeachDeep = Color(0xFFCFA5B2)

// Raw Dark Control & 3-Tier Glassmorphism Constants (Refined Smoked Glass + Crisp Hairline)
val DarkOledGlassSurfaceHero = Color(0xD811121A)
val DarkOledGlassSurface = Color(0xCC0D0E16)
val DarkOledGlassSurfaceSubtle = Color(0xB0090A10)
val DarkOledGlassBorder = Color(0x1EFFFFFF)
val DarkOledGlassBorderTopHero = Color(0x2CFFFFFF)
val DarkOledGlassBorderTopStandard = Color(0x1EFFFFFF)
val DarkOledGlassBorderTopSubtle = Color(0x14FFFFFF)
val DarkOledGlassSpecularHero = Color(0x10FFFFFF)
val DarkOledGlassSpecularStandard = Color(0x06FFFFFF)
val DarkOledGlassSpecularSubtle = Color(0x00FFFFFF)
val DarkOledGlassShadowTint = Color.Transparent
val DarkOledGlassControl = Color(0x1AFFFFFF)
val DarkOledCtaWhite = Color(0xFFF7F6FC)
val DarkOledOnCtaWhite = Color(0xFF12101A)
val DarkOledActiveLime = Color(0xFFF3D9E6)
val DarkOledOnActiveLime = Color(0xFF1B1019)
val DarkOledTelemetryPlatinum = Color(0xFFF7F7FC)
val DarkOledTelemetryLavender = Color(0xFFFF9EC7)
val DarkOledTelemetryOrchid = Color(0xFFB5A4FF)
val DarkOledTelemetryChampagne = Color(0xFF86E2FF)
val DarkActionPillFill = Color(0xA80C0C12)
val DarkActionPillBorder = Color(0x2EFFFFFF)
val DarkActionPillContent = Color(0xFFFAFAFF)

// Harmonized Dark Semantic Accents — Pearlescent Blush Primary, Botanical Mint Strictly for OK, Red Strictly for Alerts
val DarkAccentCyan = Color(0xFF9BE6FF)
val DarkAccentLime = DarkOledActiveLime
val DarkAccentGreen = Color(0xFF7BE3C1)
val DarkAccentEmerald = Color(0xFF5DD1AE)
val DarkAccentViolet = DarkOledTelemetryOrchid
val DarkAccentMagenta = Color(0xFFFFA3CB)
val DarkAccentAmber = Color(0xFFF2C17A)
val DarkAccentOrange = Color(0xFFFFA686)
val DarkAccentTerracotta = Color(0xFFEA9C8B)
val DarkAccentCoral = Color(0xFFEF4444)
val DarkAccentRedSoft = Color(0xFFF87171)
val DarkAccentBlue = Color(0xFFDCE4F5)
val DarkAccentSky = Color(0xFF9CD9FF)
val DarkAccentTeal = Color(0xFF70D6F0)
val DarkAccentGold = Color(0xFFEED3B5)

// --- Crisp Editorial Ivory Glass & Luminous Silk Mesh Palette (Light Mode) ---
val LightDeskBg = Color(0xFFF4F2EE)
val LightDeskSurface = Color(0xFFF6F4F0)
val LightDeskSurfaceTinted = Color(0xFFEFEDE8)
val LightDeskSurfaceElevated = Color(0xFFF0EDE8)
val LightDeskSurfacePill = Color(0xFFE6E3DD)
val LightDeskBorder = Color(0x1A141219)
val LightDeskBorderBright = Color(0x2E141219)
val LightDeskTextPrimary = Color(0xFF141219)
val LightDeskTextSecondary = Color(0xFF524D59)
val LightDeskTextMuted = Color(0xFF7B7583)
val LightDeskOnAccent = Color(0xFFFFFFFF)
val LightDeskOnDanger = Color(0xFFFFFFFF)

// Signature Editorial Light Icon-Matched Mesh Lobes (Light — Blush Rose #CF5C69, Petal Hair Pink & Sage-Emerald Iris #87A863)
val LightAmbientViolet = Color(0xFFE86A7F)
val LightAmbientVioletSoft = Color(0xFFF6C2CE)
val LightAmbientMidBlend = Color(0xFFF796B3)
val LightAmbientPeach = Color(0xFF8CC370)
val LightAmbientPeachSoft = Color(0xFFCDE6BE)

// Raw Light Control & 3-Tier Glassmorphism Constants (Crisp Frosted White + Uniform Hairline)
val LightGlassSurfaceHero = Color(0xFAFFFFFF)
val LightGlassSurface = Color(0xF2FFFFFF)
val LightGlassSurfaceSubtle = Color(0xE0F6F4F0)
val LightGlassBorder = Color(0x16141219)
val LightGlassBorderTopHero = Color(0x22141219)
val LightGlassBorderTopStandard = Color(0x18141219)
val LightGlassBorderTopSubtle = Color(0x10141219)
val LightGlassSpecularHero = Color(0x45FFFFFF)
val LightGlassSpecularStandard = Color(0x28FFFFFF)
val LightGlassSpecularSubtle = Color(0x00FFFFFF)
val LightGlassShadowTint = Color(0x16141219)
val LightGlassControl = Color(0x10141219)
val LightCtaCarbon = Color(0xFF16131C)
val LightOnCtaCarbon = Color(0xFFFFFFFF)
val LightActiveLime = Color(0xFFC63B6E)
val LightOnActiveLime = Color(0xFFFFFFFF)
val LightActiveLimeInk = Color(0xFF9E2452)
val LightTelemetryPlatinum = Color(0xFF1A1722)
val LightTelemetryLavender = Color(0xFFC63B6E)
val LightTelemetryOrchid = Color(0xFF5E4AE3)
val LightTelemetryChampagne = Color(0xFF0F7EA3)
val LightActionPillFill = Color(0xDC16131C)
val LightActionPillBorder = Color(0x28141219)
val LightActionPillContent = Color(0xFFFFFFFF)

// Harmonized Light Semantic Accents — Vivid Rose-Berry Primary, Iris & Sky Contrast, Emerald OK, Crimson Alert
val LightAccentCyan = LightTelemetryChampagne
val LightAccentLime = LightActiveLimeInk
val LightAccentGreen = Color(0xFF1F7558)
val LightAccentEmerald = Color(0xFF19614B)
val LightAccentViolet = LightTelemetryOrchid
val LightAccentMagenta = LightActiveLime
val LightAccentAmber = Color(0xFFB56A14)
val LightAccentOrange = Color(0xFFC95A31)
val LightAccentTerracotta = Color(0xFFB45340)
val LightAccentCoral = Color(0xFFC92C40)
val LightAccentRedSoft = Color(0xFFC92C40)
val LightAccentBlue = Color(0xFF2855A8)
val LightAccentSky = Color(0xFF0F7EA3)
val LightAccentTeal = Color(0xFF0F7EA3)
val LightAccentGold = Color(0xFF9E6B24)

@Immutable
data class DeskColorPalette(
    val isDark: Boolean,
    val background: Color,
    val surface: Color,
    val surfaceElevated: Color,
    val surfacePill: Color,
    val border: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val onAccent: Color,
    val onDanger: Color,
    val glassSurfaceHero: Color,
    val glassSurface: Color,
    val glassSurfaceSubtle: Color,
    val glassBorder: Color,
    val glassBorderTopHero: Color,
    val glassBorderTopStandard: Color,
    val glassBorderTopSubtle: Color,
    val glassSpecularHero: Color,
    val glassSpecularStandard: Color,
    val glassSpecularSubtle: Color,
    val glassShadowTint: Color,
    val glassControl: Color,
    val ctaBackground: Color,
    val onCtaBackground: Color,
    val activeLime: Color,
    val onActiveLime: Color,
    val activeLimeInk: Color,
    val telemetryPlatinum: Color,
    val telemetryLavender: Color,
    val telemetryOrchid: Color,
    val telemetryChampagne: Color,
    val actionPillFill: Color,
    val actionPillBorder: Color,
    val actionPillContent: Color,
    val accentCyan: Color,
    val accentLime: Color,
    val accentGreen: Color,
    val accentEmerald: Color,
    val accentViolet: Color,
    val accentMagenta: Color,
    val accentAmber: Color,
    val accentOrange: Color,
    val accentTerracotta: Color,
    val accentCoral: Color,
    val accentRedSoft: Color,
    val accentBlue: Color,
    val accentSky: Color,
    val accentTeal: Color,
    val accentGold: Color
)

val FallbackDarkDeskPalette = DeskColorPalette(
    isDark = true,
    background = DarkDeskBg,
    surface = DarkDeskSurface,
    surfaceElevated = DarkDeskSurfaceElevated,
    surfacePill = DarkDeskSurfacePill,
    border = DarkDeskBorder,
    textPrimary = DarkDeskTextPrimary,
    textSecondary = DarkDeskTextSecondary,
    textMuted = DarkDeskTextMuted,
    onAccent = DarkDeskOnAccent,
    onDanger = DarkDeskOnDanger,
    glassSurfaceHero = DarkOledGlassSurfaceHero,
    glassSurface = DarkOledGlassSurface,
    glassSurfaceSubtle = DarkOledGlassSurfaceSubtle,
    glassBorder = DarkOledGlassBorder,
    glassBorderTopHero = DarkOledGlassBorderTopHero,
    glassBorderTopStandard = DarkOledGlassBorderTopStandard,
    glassBorderTopSubtle = DarkOledGlassBorderTopSubtle,
    glassSpecularHero = DarkOledGlassSpecularHero,
    glassSpecularStandard = DarkOledGlassSpecularStandard,
    glassSpecularSubtle = DarkOledGlassSpecularSubtle,
    glassShadowTint = DarkOledGlassShadowTint,
    glassControl = DarkOledGlassControl,
    ctaBackground = DarkOledCtaWhite,
    onCtaBackground = DarkOledOnCtaWhite,
    activeLime = DarkOledActiveLime,
    onActiveLime = DarkOledOnActiveLime,
    activeLimeInk = DarkOledActiveLime,
    telemetryPlatinum = DarkOledTelemetryPlatinum,
    telemetryLavender = DarkOledTelemetryLavender,
    telemetryOrchid = DarkOledTelemetryOrchid,
    telemetryChampagne = DarkOledTelemetryChampagne,
    actionPillFill = DarkActionPillFill,
    actionPillBorder = DarkActionPillBorder,
    actionPillContent = DarkActionPillContent,
    accentCyan = DarkAccentCyan,
    accentLime = DarkAccentLime,
    accentGreen = DarkAccentGreen,
    accentEmerald = DarkAccentEmerald,
    accentViolet = DarkAccentViolet,
    accentMagenta = DarkAccentMagenta,
    accentAmber = DarkAccentAmber,
    accentOrange = DarkAccentOrange,
    accentTerracotta = DarkAccentTerracotta,
    accentCoral = DarkAccentCoral,
    accentRedSoft = DarkAccentRedSoft,
    accentBlue = DarkAccentBlue,
    accentSky = DarkAccentSky,
    accentTeal = DarkAccentTeal,
    accentGold = DarkAccentGold
)

val FallbackLightDeskPalette = DeskColorPalette(
    isDark = false,
    background = LightDeskBg,
    surface = LightDeskSurface,
    surfaceElevated = LightDeskSurfaceElevated,
    surfacePill = LightDeskSurfacePill,
    border = LightDeskBorder,
    textPrimary = LightDeskTextPrimary,
    textSecondary = LightDeskTextSecondary,
    textMuted = LightDeskTextMuted,
    onAccent = LightDeskOnAccent,
    onDanger = LightDeskOnDanger,
    glassSurfaceHero = LightGlassSurfaceHero,
    glassSurface = LightGlassSurface,
    glassSurfaceSubtle = LightGlassSurfaceSubtle,
    glassBorder = LightGlassBorder,
    glassBorderTopHero = LightGlassBorderTopHero,
    glassBorderTopStandard = LightGlassBorderTopStandard,
    glassBorderTopSubtle = LightGlassBorderTopSubtle,
    glassSpecularHero = LightGlassSpecularHero,
    glassSpecularStandard = LightGlassSpecularStandard,
    glassSpecularSubtle = LightGlassSpecularSubtle,
    glassShadowTint = LightGlassShadowTint,
    glassControl = LightGlassControl,
    ctaBackground = LightCtaCarbon,
    onCtaBackground = LightOnCtaCarbon,
    activeLime = LightActiveLime,
    onActiveLime = LightOnActiveLime,
    activeLimeInk = LightActiveLimeInk,
    telemetryPlatinum = LightTelemetryPlatinum,
    telemetryLavender = LightTelemetryLavender,
    telemetryOrchid = LightTelemetryOrchid,
    telemetryChampagne = LightTelemetryChampagne,
    actionPillFill = LightActionPillFill,
    actionPillBorder = LightActionPillBorder,
    actionPillContent = LightActionPillContent,
    accentCyan = LightAccentCyan,
    accentLime = LightAccentLime,
    accentGreen = LightAccentGreen,
    accentEmerald = LightAccentEmerald,
    accentViolet = LightAccentViolet,
    accentMagenta = LightAccentMagenta,
    accentAmber = LightAccentAmber,
    accentOrange = LightAccentOrange,
    accentTerracotta = LightAccentTerracotta,
    accentCoral = LightAccentCoral,
    accentRedSoft = LightAccentRedSoft,
    accentBlue = LightAccentBlue,
    accentSky = LightAccentSky,
    accentTeal = LightAccentTeal,
    accentGold = LightAccentGold
)

val LocalDeskColors = compositionLocalOf { FallbackDarkDeskPalette }

val IsDeskDarkTheme: Boolean
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.isDark

val DeskBackground: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.background

val DeskSurface: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.surface

val DeskSurfaceElevated: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.surfaceElevated

val DeskSurfacePill: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.surfacePill

val DeskBorder: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.border

val DeskTextPrimary: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.textPrimary

val DeskTextSecondary: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.textSecondary

val DeskTextMuted: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.textMuted

val DeskOnAccent: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.onAccent

val DeskOnDanger: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.onDanger

// Adaptive Reactive 3-Tier Glass, CTA, Active Lime & Telemetry Series Tokens
val OledGlassSurfaceHero: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSurfaceHero

val OledGlassSurface: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSurface

val OledGlassSurfaceSubtle: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSurfaceSubtle

val OledGlassBorder: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassBorder

val OledGlassBorderTopHero: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassBorderTopHero

val OledGlassBorderTopStandard: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassBorderTopStandard

val OledGlassBorderTopSubtle: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassBorderTopSubtle

val OledGlassSpecularHero: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSpecularHero

val OledGlassSpecularStandard: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSpecularStandard

val OledGlassSpecularSubtle: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassSpecularSubtle

val OledGlassShadowTint: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassShadowTint

val OledGlassControl: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.glassControl

val OledCtaWhite: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.ctaBackground

val OledOnCtaWhite: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.onCtaBackground

val OledActiveLime: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.activeLime

val OledOnActiveLime: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.onActiveLime

val OledActiveLimeInk: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.activeLimeInk

val OledTelemetryPlatinum: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.telemetryPlatinum

val OledTelemetryLavender: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.telemetryLavender

val OledTelemetryOrchid: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.telemetryOrchid

val OledTelemetryChampagne: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.telemetryChampagne

val DeskActionPillFill: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.actionPillFill

val DeskActionPillBorder: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.actionPillBorder

val DeskActionPillContent: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.actionPillContent

val AccentCyan: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentCyan

val AccentLime: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentLime

val AccentGreen: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentGreen

val AccentEmerald: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentEmerald

val AccentViolet: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentViolet

val AccentMagenta: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentMagenta

val AccentAmber: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentAmber

val AccentOrange: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentOrange

val AccentTerracotta: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentTerracotta

val AccentCoral: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentCoral

val AccentRedSoft: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentRedSoft

val AccentBlue: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentBlue

val AccentSky: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentSky

val AccentTeal: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentTeal

val AccentGold: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.accentGold
