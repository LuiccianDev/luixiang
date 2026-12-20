package com.example.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

private val DeskOledDarkColorScheme = darkColorScheme(
    primary = DarkOledCtaWhite,
    onPrimary = DarkOledOnCtaWhite,
    primaryContainer = DarkDeskSurfaceElevated,
    onPrimaryContainer = DarkDeskTextPrimary,
    secondary = DarkOledActiveLime,
    onSecondary = DarkOledOnActiveLime,
    tertiary = DarkOledTelemetryLavender,
    onTertiary = DarkDeskOnAccent,
    background = DarkDeskBg,
    onBackground = DarkDeskTextPrimary,
    surface = DarkDeskSurface,
    onSurface = DarkDeskTextPrimary,
    surfaceVariant = DarkDeskSurfaceElevated,
    onSurfaceVariant = DarkDeskTextSecondary,
    surfaceContainerLowest = DarkDeskBg,
    surfaceContainerLow = DarkDeskSurface,
    surfaceContainer = DarkDeskSurfaceElevated,
    surfaceContainerHigh = DarkDeskSurfacePill,
    surfaceContainerHighest = DarkDeskBorder,
    outline = DarkDeskBorderBright,
    outlineVariant = DarkDeskBorder,
    error = DarkAccentCoral,
    onError = DarkDeskOnDanger
)

private val DeskIvoryLightColorScheme = lightColorScheme(
    primary = LightCtaCarbon,
    onPrimary = LightOnCtaCarbon,
    primaryContainer = LightDeskSurfaceElevated,
    onPrimaryContainer = LightDeskTextPrimary,
    secondary = LightActiveLime,
    onSecondary = LightOnActiveLime,
    tertiary = LightTelemetryLavender,
    onTertiary = LightOnCtaCarbon,
    background = LightDeskBg,
    onBackground = LightDeskTextPrimary,
    surface = LightDeskSurface,
    onSurface = LightDeskTextPrimary,
    surfaceVariant = LightDeskSurfaceElevated,
    onSurfaceVariant = LightDeskTextSecondary,
    surfaceContainerLowest = LightDeskSurface,
    surfaceContainerLow = LightDeskBg,
    surfaceContainer = LightDeskSurfaceTinted,
    surfaceContainerHigh = LightDeskSurfaceElevated,
    surfaceContainerHighest = LightDeskSurfacePill,
    outline = LightDeskBorderBright,
    outlineVariant = LightDeskBorder,
    error = LightAccentCoral,
    onError = LightDeskOnDanger
)

/**
 * Dual curated theme for DeskDeck:
 * - OLED Obsidian Dark (pure #000000 canvas, Violet-Peach upper mesh, Pure White CTAs, Soft Luminous Lavender active)
 * - Ivory Glass Light (warm #F7F6F2 ivory canvas, subtle Violet-Peach upper mesh, Carbon Black CTAs, Editorial Violet active)
 */
@Composable
fun DeskDeckTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val colorScheme = if (darkTheme) DeskOledDarkColorScheme else DeskIvoryLightColorScheme
    val deskPalette = if (darkTheme) FallbackDarkDeskPalette else FallbackLightDeskPalette

    CompositionLocalProvider(
        LocalDeskColors provides deskPalette,
        LocalDeskSpacing provides AiryDeskSpacing
    ) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = DeskTypography,
            content = content
        )
    }
}
