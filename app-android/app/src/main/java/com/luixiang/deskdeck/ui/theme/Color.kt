package com.luixiang.deskdeck.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color

// --- Authentic iOS / iPhone Light Grouped Palette (Light-Only — Crisp Porcelain + Vivid Jewel Rose) ---
val LightDeskBg = Color(0xFFF5F5F7)
val LightDeskSurface = Color(0xFFFFFFFF)
val LightDeskSurfaceTinted = Color(0xFFF7F7FA)
val LightDeskSurfaceElevated = Color(0xFFEBEBF0)
val LightDeskSurfacePill = Color(0xFFE5E5EA)
val LightDeskBorder = Color(0xFFE6E6EC)
val LightDeskBorderBright = Color(0xFFDCDCE4)
val LightDeskTextPrimary = Color(0xFF111113)
val LightDeskTextSecondary = Color(0xFF6C6C70)
val LightDeskTextMuted = Color(0xFF8E8E93)
val LightDeskOnAccent = Color(0xFFFFFFFF)
val LightDeskOnDanger = Color(0xFFFFFFFF)

// Neutral Pearl Top Sheen (zero green, zero heavy rose wash for crisp iOS depth)
val LightAmbientViolet = Color(0xFFFBFBFD)
val LightAmbientVioletSoft = Color(0xFFF5F5F8)
val LightAmbientMidBlend = Color(0xFFFFFFFF)
val LightAmbientPeach = Color(0xFFF5F5F7)
val LightAmbientPeachSoft = Color(0xFFF5F5F8)

// Raw Light Control & 3-Tier iOS Surface Constants (Pure White Depth + Crisp Hairline)
val LightGlassSurfaceHero = Color(0xFFFFFFFF)
val LightGlassSurface = Color(0xFFFFFFFF)
val LightGlassSurfaceSubtle = Color(0xFFEFEFF4)
val LightGlassBorder = Color(0xFFE6E6EC)
val LightGlassBorderTopHero = Color(0xFFE2E2EA)
val LightGlassBorderTopStandard = Color(0xFFE6E6EC)
val LightGlassBorderTopSubtle = Color(0xFFEAEAF0)
val LightGlassSpecularHero = Color(0x28FFFFFF)
val LightGlassSpecularStandard = Color(0x14FFFFFF)
val LightGlassSpecularSubtle = Color(0x00FFFFFF)
val LightGlassShadowTint = Color(0x14111113)
val LightGlassControl = Color(0x0F111113)
val LightCtaCarbon = Color(0xFF111113)
val LightOnCtaCarbon = Color(0xFFFFFFFF)
val LightActiveLime = Color(0xFFD6336C)
val LightOnActiveLime = Color(0xFFFFFFFF)
val LightActiveLimeInk = Color(0xFFB82558)
val LightActiveSoftTint = Color(0xFFFDECF2)
val LightTelemetryPlatinum = Color(0xFF111113)
val LightTelemetryLavender = Color(0xFFD6336C)
val LightTelemetryOrchid = Color(0xFF6E6E73)
val LightTelemetryChampagne = Color(0xFF48484A)
val LightActionPillFill = Color(0xFAFFFFFF)
val LightActionPillBorder = Color(0xFFE2E2EA)
val LightActionPillContent = Color(0xFF111113)

// Floating Frosted Porcelain Dock & Left Rail Tokens (Light-Only — NO heavy dark bar)
val LightFloatingDockSurface = Color(0xFAFFFFFF)
val LightFloatingDockBorder = Color(0xFFE2E2EA)
val LightFloatingDockActiveBubble = Color(0xFFFDECF2)
val LightFloatingDockActiveIcon = Color(0xFFD6336C)
val LightFloatingDockInactiveIcon = Color(0xFF6C6C70)

// Restrained iOS Light Semantic Accents — Single Editorial Rose Brand Accent, Neutral Slates, OK Green Only for Dots/Checks
val LightAccentCyan = Color(0xFF48484A)
val LightAccentLime = LightActiveLimeInk
val LightAccentGreen = Color(0xFF1E7037)
val LightAccentEmerald = Color(0xFF185A2C)
val LightAccentViolet = Color(0xFF6E6E73)
val LightAccentMagenta = LightActiveLime
val LightAccentAmber = Color(0xFFB25E09)
val LightAccentOrange = Color(0xFFB85C2A)
val LightAccentTerracotta = Color(0xFF8E555B)
val LightAccentCoral = Color(0xFFD92D20)
val LightAccentRedSoft = Color(0xFFD92D20)
val LightAccentBlue = Color(0xFF3A3A3C)
val LightAccentSky = Color(0xFF636366)
val LightAccentTeal = Color(0xFF48484A)
val LightAccentGold = Color(0xFF8E6D3F)

@Immutable
data class DeskColorPalette(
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
    val activeSoftTint: Color,
    val floatingDockSurface: Color,
    val floatingDockBorder: Color,
    val floatingDockActiveBubble: Color,
    val floatingDockActiveIcon: Color,
    val floatingDockInactiveIcon: Color,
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

val FallbackLightDeskPalette = DeskColorPalette(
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
    activeSoftTint = LightActiveSoftTint,
    floatingDockSurface = LightFloatingDockSurface,
    floatingDockBorder = LightFloatingDockBorder,
    floatingDockActiveBubble = LightFloatingDockActiveBubble,
    floatingDockActiveIcon = LightFloatingDockActiveIcon,
    floatingDockInactiveIcon = LightFloatingDockInactiveIcon,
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

val LocalDeskColors = compositionLocalOf { FallbackLightDeskPalette }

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

val OledActiveSoftTint: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.activeSoftTint

val FloatingDockSurface: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.floatingDockSurface

val FloatingDockBorder: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.floatingDockBorder

val FloatingDockActiveBubble: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.floatingDockActiveBubble

val FloatingDockActiveIcon: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.floatingDockActiveIcon

val FloatingDockInactiveIcon: Color
    @Composable @ReadOnlyComposable get() = LocalDeskColors.current.floatingDockInactiveIcon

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
