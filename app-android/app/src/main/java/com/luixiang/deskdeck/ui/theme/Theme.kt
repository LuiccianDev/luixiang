package com.luixiang.deskdeck.ui.theme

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
 * Dual curated editorial theme for Luixiang Android:
 * - OLED Obsidian Dark (pure #000000 canvas, AGSL pearlescent silk mesh with blush-rose, iris & glacial-cyan)
 * - Editorial Light (#F8F7F4 alabaster-ivory canvas, vibrant silk mesh wash, crisp charcoal ink & rose-berry active)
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
