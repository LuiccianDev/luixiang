package com.luixiang.deskdeck.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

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
 * Curated Light-Only editorial theme for Luixiang Android:
 * Porcelain #F5F5F7 canvas, pure #FFFFFF cards with crisp #E6E6EC hairline borders,
 * frosted porcelain floating dock/rail, and Jewel Rose (#D6336C) brand accent.
 */
@Composable
fun DeskDeckTheme(
    content: @Composable () -> Unit
) {
    CompositionLocalProvider(
        LocalDeskColors provides FallbackLightDeskPalette,
        LocalDeskSpacing provides AiryDeskSpacing
    ) {
        MaterialTheme(
            colorScheme = DeskIvoryLightColorScheme,
            typography = DeskTypography,
            content = content
        )
    }
}
