package com.example.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.PhoneAndroid
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.data.model.ConnectionStatus
import com.example.data.model.DeviceBatteryInfo
import com.example.ui.theme.AccentAmber
import com.example.ui.theme.AccentCoral
import com.example.ui.theme.AccentRedSoft
import com.example.ui.theme.DeskActionPillBorder
import com.example.ui.theme.DeskActionPillContent
import com.example.ui.theme.DeskActionPillFill
import com.example.ui.theme.DeskSpace
import com.example.ui.theme.DeskTextMuted
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.IsDeskDarkTheme
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassBorderTopHero
import com.example.ui.theme.OledGlassBorderTopStandard
import com.example.ui.theme.OledGlassBorderTopSubtle
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledGlassShadowTint
import com.example.ui.theme.OledGlassSpecularHero
import com.example.ui.theme.OledGlassSpecularStandard
import com.example.ui.theme.OledGlassSpecularSubtle
import com.example.ui.theme.OledGlassSurface
import com.example.ui.theme.OledGlassSurfaceHero
import com.example.ui.theme.OledGlassSurfaceSubtle
import com.example.ui.theme.OledOnActiveLime
import com.example.ui.theme.OledTelemetryPlatinum

/**
 * Three-tier architectural glassmorphism elevation hierarchy:
 * - [HERO]: Spotlight cards (Media hero, Weather pill, primary telemetry gauges, headers).
 * - [STANDARD]: Primary interactive cards and standard page sections.
 * - [SUBTLE]: Recessed rails, switchers, and nested sub-containers.
 */
enum class DeskCardElevation {
    HERO,
    STANDARD,
    SUBTLE
}

/**
 * Shared GPU-cached glassmorphism surface modifier featuring:
 * - Balanced smoked obsidian (Dark) or luminous frosted ivory (Light) translucency.
 * - Subtle vertical specular top sheen catching ambient upper light.
 * - Directional top-lit gradient hairline rim for clean 3D glass edge separation.
 * - Ultra-soft diffuse ambient shadow on elevated Light Mode tiers.
 */
@Composable
fun Modifier.deskGlassSurface(
    shape: Shape,
    elevation: DeskCardElevation = DeskCardElevation.STANDARD,
    containerColorOverride: Color? = null,
    borderColorOverride: Color? = null
): Modifier {
    val isDark = IsDeskDarkTheme
    val tierFill = when (elevation) {
        DeskCardElevation.HERO -> OledGlassSurfaceHero
        DeskCardElevation.STANDARD -> OledGlassSurface
        DeskCardElevation.SUBTLE -> OledGlassSurfaceSubtle
    }
    val specularTop = when (elevation) {
        DeskCardElevation.HERO -> OledGlassSpecularHero
        DeskCardElevation.STANDARD -> OledGlassSpecularStandard
        DeskCardElevation.SUBTLE -> OledGlassSpecularSubtle
    }
    val borderColor = borderColorOverride ?: when (elevation) {
        DeskCardElevation.HERO -> OledGlassBorderTopHero
        DeskCardElevation.STANDARD -> OledGlassBorderTopStandard
        DeskCardElevation.SUBTLE -> OledGlassBorderTopSubtle
    }
    val shadowTint = OledGlassShadowTint

    val baseFill = containerColorOverride ?: tierFill
    val borderWidth = when (elevation) {
        DeskCardElevation.HERO -> 0.75.dp
        DeskCardElevation.STANDARD -> 0.65.dp
        DeskCardElevation.SUBTLE -> 0.55.dp
    }
    val shadowDp = if (isDark) {
        0.dp
    } else {
        when (elevation) {
            DeskCardElevation.HERO -> 2.5.dp
            DeskCardElevation.STANDARD -> 1.dp
            DeskCardElevation.SUBTLE -> 0.dp
        }
    }

    return this
        .then(
            if (shadowDp > 0.dp) {
                Modifier.shadow(
                    elevation = shadowDp,
                    shape = shape,
                    clip = false,
                    ambientColor = shadowTint,
                    spotColor = shadowTint
                )
            } else {
                Modifier
            }
        )
        .clip(shape)
        .drawWithCache {
            val specularBrush = if (specularTop.alpha > 0f) {
                Brush.verticalGradient(
                    0.00f to specularTop,
                    0.45f to Color.Transparent,
                    1.00f to Color.Transparent
                )
            } else {
                null
            }
            onDrawBehind {
                drawRect(color = baseFill)
                if (specularBrush != null) {
                    drawRect(brush = specularBrush)
                }
            }
        }
        .border(width = borderWidth, color = borderColor, shape = shape)
}

/**
 * Unified tiered glassmorphism card used across every DeskDeck screen and widget.
 * Translucent fill lets the upper violet-peach aurora breathe softly behind upper cards
 * while rendering crisp top-lit architectural separation across Dark and Light themes.
 */
@Composable
fun DeskCard(
    modifier: Modifier = Modifier,
    cornerRadius: Dp = DeskSpace.cardCornerRadius,
    elevation: DeskCardElevation = DeskCardElevation.STANDARD,
    onClick: (() -> Unit)? = null,
    content: @Composable BoxScope.() -> Unit
) {
    val shape = remember(cornerRadius) { RoundedCornerShape(cornerRadius) }
    Box(
        modifier = modifier
            .deskGlassSurface(shape = shape, elevation = elevation)
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier),
        content = content
    )
}

@Composable
fun CardHeaderRow(
    title: String,
    titleColor: Color = DeskTextSecondary,
    trailingText: String? = null,
    trailingContent: (@Composable () -> Unit)? = null,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Text(
            text = title.uppercase(),
            style = MaterialTheme.typography.labelMedium,
            color = titleColor,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f)
        )
        if (trailingContent != null) {
            trailingContent()
        } else if (!trailingText.isNullOrBlank()) {
            Text(
                text = trailingText,
                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                color = DeskTextMuted,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
fun SmallPillButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    active: Boolean = false,
    leadingIcon: (@Composable () -> Unit)? = null
) {
    Surface(
        onClick = onClick,
        shape = CircleShape,
        color = if (active) OledActiveLime else OledGlassControl,
        border = if (active) null else BorderStroke(0.75.dp, OledGlassBorder),
        modifier = modifier
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 11.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            if (leadingIcon != null) leadingIcon()
            Text(
                text = text,
                style = MaterialTheme.typography.bodyMedium.copy(
                    fontSize = 11.sp,
                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium
                ),
                color = if (active) OledOnActiveLime else DeskTextPrimary,
                maxLines = 1
            )
        }
    }
}

/**
 * Borderless floating top status bar with minimalist platinum/amber indicators,
 * understated telemetry, and a crisp dark translucent Bridge pill button.
 */
@Composable
fun DeskStatusStrip(
    pcName: String,
    transportBadge: String,
    connectionStatus: ConnectionStatus,
    battery: DeviceBatteryInfo,
    waitingSessions: Int,
    onOpenBridgeSettings: () -> Unit,
    modifier: Modifier = Modifier
) {
    val compactHeight = DeskSpace.isCompactHeight

    val dotColor = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> OledTelemetryPlatinum
        ConnectionStatus.CONNECTING -> AccentAmber
        ConnectionStatus.PREVIEW -> AccentAmber
        ConnectionStatus.ERROR -> AccentCoral
    }
    val statusTextColor = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> DeskTextSecondary
        ConnectionStatus.CONNECTING -> AccentAmber
        ConnectionStatus.PREVIEW -> AccentAmber.copy(alpha = 0.92f)
        ConnectionStatus.ERROR -> AccentRedSoft
    }
    val modeLabel = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> "$transportBadge · ${stringResource(R.string.quick_hub_live)}"
        ConnectionStatus.CONNECTING -> stringResource(R.string.status_sync)
        ConnectionStatus.PREVIEW -> stringResource(R.string.status_preview)
        ConnectionStatus.ERROR -> stringResource(R.string.status_offline)
    }

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clickable(onClick = onOpenBridgeSettings)
            .padding(
                horizontal = 2.dp,
                vertical = if (compactHeight) 2.dp else 4.dp
            )
            .testTag("status_bridge_strip"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        // Left cluster: Floating status dot + Host name + clean inline mode label
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            modifier = Modifier.weight(1f)
        ) {
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(dotColor)
            )
            Text(
                text = pcName,
                style = MaterialTheme.typography.labelMedium.copy(
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false)
            )
            Text(
                text = "·",
                style = MaterialTheme.typography.labelSmall,
                color = DeskTextMuted
            )
            Text(
                text = modeLabel,
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontSize = 9.5.sp,
                    fontWeight = FontWeight.Medium,
                    letterSpacing = 0.4.sp
                ),
                color = statusTextColor,
                maxLines = 1
            )
        }

        Spacer(modifier = Modifier.width(8.dp))

        // Right cluster: Floating session count + battery + crisp dark translucent Bridge pill
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(9.dp)
        ) {
            if (waitingSessions > 0) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(5.dp)
                            .clip(CircleShape)
                            .background(AccentCoral)
                    )
                    Text(
                        text = "$waitingSessions",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 10.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary.copy(alpha = 0.85f)
                    )
                }
            }

            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(3.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.PhoneAndroid,
                    contentDescription = null,
                    tint = DeskTextMuted,
                    modifier = Modifier.size(11.5.dp)
                )
                Text(
                    text = "${battery.percent}%",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.5.sp
                    ),
                    color = DeskTextSecondary
                )
                if (battery.isCharging) {
                    Icon(
                        imageVector = Icons.Rounded.Bolt,
                        contentDescription = null,
                        tint = AccentAmber,
                        modifier = Modifier.size(11.5.dp)
                    )
                }
            }

            Surface(
                onClick = onOpenBridgeSettings,
                shape = CircleShape,
                color = DeskActionPillFill,
                border = BorderStroke(0.75.dp, DeskActionPillBorder)
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Tune,
                        contentDescription = stringResource(R.string.cd_open_bridge_settings),
                        tint = DeskActionPillContent,
                        modifier = Modifier.size(12.5.dp)
                    )
                    Text(
                        text = "Bridge",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskActionPillContent,
                        maxLines = 1
                    )
                }
            }
        }
    }
}
