package com.example.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color

// --- OLED Obsidian & Ambient Duotone Mesh Palette (Dark Mode) ---
val DarkDeskBg = Color(0xFF000000)
val DarkDeskSurface = Color(0xFF0E0F14)
val DarkDeskSurfaceTinted = Color(0xFF13151C)
val DarkDeskSurfaceElevated = Color(0xFF181A22)
val DarkDeskSurfacePill = Color(0xFF222530)
val DarkDeskBorder = Color(0xFF252834)
val DarkDeskBorderBright = Color(0xFF3E4252)
val DarkDeskTextPrimary = Color(0xFFF7F8FA)
val DarkDeskTextSecondary = Color(0xFF9A9EAB)
val DarkDeskTextMuted = Color(0xFF636878)
val DarkDeskOnAccent = Color(0xFF0C0A14)
val DarkDeskOnDanger = Color(0xFFFFFFFF)

// Signature OLED Ambient Mesh Lobes (Dark — rich luminous indigo-violet & warm coral-peach)
val OledAmbientViolet = Color(0xFF744EC9)
val OledAmbientVioletDeep = Color(0xFF34225E)
val OledAmbientMidBlend = Color(0xFFA65D91)
val OledAmbientPeach = Color(0xFFE98A64)
val OledAmbientPeachDeep = Color(0xFF6B392E)

// Raw Dark Control & 3-Tier Glassmorphism Constants (Natural Matte Smoked Glass + Uniform Hairline)
val DarkOledGlassSurfaceHero = Color(0xD412141B)
val DarkOledGlassSurface = Color(0xCC0E1016)
val DarkOledGlassSurfaceSubtle = Color(0xA60A0B10)
val DarkOledGlassBorder = Color(0x14FFFFFF)
val DarkOledGlassBorderTopHero = Color(0x1CFFFFFF)
val DarkOledGlassBorderTopStandard = Color(0x14FFFFFF)
val DarkOledGlassBorderTopSubtle = Color(0x0EFFFFFF)
val DarkOledGlassSpecularHero = Color(0x06FFFFFF)
val DarkOledGlassSpecularStandard = Color(0x03FFFFFF)
val DarkOledGlassSpecularSubtle = Color(0x00FFFFFF)
val DarkOledGlassShadowTint = Color.Transparent
val DarkOledGlassControl = Color(0x16FFFFFF)
val DarkOledCtaWhite = Color(0xFFFFFFFF)
val DarkOledOnCtaWhite = Color(0xFF050507)
val DarkOledActiveLime = Color(0xFFC7B2FF)
val DarkOledOnActiveLime = Color(0xFF0C0A14)
val DarkOledTelemetryPlatinum = Color(0xFFF2F4F8)
val DarkOledTelemetryLavender = Color(0xFFB7A6E8)
val DarkOledTelemetryOrchid = Color(0xFFE6A2D0)
val DarkOledTelemetryChampagne = Color(0xFFE0B094)
val DarkActionPillFill = Color(0xA30B0C10)
val DarkActionPillBorder = Color(0x29FFFFFF)
val DarkActionPillContent = Color(0xFFF7F8FA)

// Harmonized Dark Semantic Accents — Editorial Soft Lavender Primary, Cool Mint Strictly for OK, Red Strictly for Alerts
val DarkAccentCyan = DarkOledActiveLime
val DarkAccentLime = DarkOledActiveLime
val DarkAccentGreen = Color(0xFF7CE0C3)
val DarkAccentEmerald = Color(0xFF5FD4B6)
val DarkAccentViolet = DarkOledTelemetryLavender
val DarkAccentMagenta = Color(0xFFCBB2E8)
val DarkAccentAmber = Color(0xFFE8B776)
val DarkAccentOrange = Color(0xFFE09F76)
val DarkAccentTerracotta = Color(0xFFD4927B)
val DarkAccentCoral = Color(0xFFEF4444)
val DarkAccentRedSoft = Color(0xFFF87171)
val DarkAccentBlue = Color(0xFFDCE1EC)
val DarkAccentSky = Color(0xFFC8D0E0)
val DarkAccentTeal = Color(0xFF38BDF8)
val DarkAccentGold = DarkOledTelemetryChampagne

// --- Ivory Glass & Subtle Ambient Duotone Mesh Palette (Light Mode) ---
val LightDeskBg = Color(0xFFF7F6F2)
val LightDeskSurface = Color(0xFFFFFFFF)
val LightDeskSurfaceTinted = Color(0xFFF2F0EC)
val LightDeskSurfaceElevated = Color(0xFFEFEDE8)
val LightDeskSurfacePill = Color(0xFFE7E4DD)
val LightDeskBorder = Color(0x1F14161D)
val LightDeskBorderBright = Color(0x3314161D)
val LightDeskTextPrimary = Color(0xFF111216)
val LightDeskTextSecondary = Color(0xFF565A66)
val LightDeskTextMuted = Color(0xFF7D8290)
val LightDeskOnAccent = Color(0xFFFFFFFF)
val LightDeskOnDanger = Color(0xFFFFFFFF)

// Signature Ivory Ambient Mesh Lobes (Light — vibrant editorial violet-peach upper wash over Warm Ivory)
val LightAmbientViolet = Color(0xFF8F6CEB)
val LightAmbientVioletSoft = Color(0xFFC2AEF5)
val LightAmbientMidBlend = Color(0xFFE082BA)
val LightAmbientPeach = Color(0xFFF58E66)
val LightAmbientPeachSoft = Color(0xFFF9C1A7)

// Raw Light Control & 3-Tier Glassmorphism Constants (Natural Frosted Ivory + Uniform Hairline)
val LightGlassSurfaceHero = Color(0xE6FAF9F6)
val LightGlassSurface = Color(0xD9F7F5F1)
val LightGlassSurfaceSubtle = Color(0xA6EFECE6)
val LightGlassBorder = Color(0x1514161D)
val LightGlassBorderTopHero = Color(0x1D14161D)
val LightGlassBorderTopStandard = Color(0x1514161D)
val LightGlassBorderTopSubtle = Color(0x0F14161D)
val LightGlassSpecularHero = Color(0x24FFFFFF)
val LightGlassSpecularStandard = Color(0x14FFFFFF)
val LightGlassSpecularSubtle = Color(0x00FFFFFF)
val LightGlassShadowTint = Color(0x1214161D)
val LightGlassControl = Color(0x0F14161D)
val LightCtaCarbon = Color(0xFF141417)
val LightOnCtaCarbon = Color(0xFFFFFFFF)
val LightActiveLime = Color(0xFF6D4CD4)
val LightOnActiveLime = Color(0xFFFFFFFF)
val LightActiveLimeInk = Color(0xFF5B3CC4)
val LightTelemetryPlatinum = Color(0xFF1F2430)
val LightTelemetryLavender = Color(0xFF6D4CD4)
val LightTelemetryOrchid = Color(0xFFB84C8A)
val LightTelemetryChampagne = Color(0xFFC46F52)
val LightActionPillFill = Color(0xD114151A)
val LightActionPillBorder = Color(0x2414161D)
val LightActionPillContent = Color(0xFFFFFFFF)

// Harmonized Light Semantic Accents — Editorial Royal Violet Primary, Cool Jade-Mint Strictly for OK, Red Strictly for Alerts
val LightAccentCyan = LightActiveLimeInk
val LightAccentLime = LightActiveLimeInk
val LightAccentGreen = Color(0xFF1F7A68)
val LightAccentEmerald = Color(0xFF1B6E63)
val LightAccentViolet = LightTelemetryLavender
val LightAccentMagenta = Color(0xFF8B4F9E)
val LightAccentAmber = Color(0xFFB46910)
val LightAccentOrange = Color(0xFFC25E28)
val LightAccentTerracotta = Color(0xFFB65F43)
val LightAccentCoral = Color(0xFFDC2626)
val LightAccentRedSoft = Color(0xFFDC2626)
val LightAccentBlue = Color(0xFF2B4162)
val LightAccentSky = Color(0xFF3B5A7D)
val LightAccentTeal = Color(0xFF0284C7)
val LightAccentGold = LightTelemetryChampagne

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
