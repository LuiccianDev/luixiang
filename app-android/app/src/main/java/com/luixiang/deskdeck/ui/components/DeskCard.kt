package com.luixiang.deskdeck.ui.components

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
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeviceBatteryInfo
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassBorderTopHero
import com.luixiang.deskdeck.ui.theme.OledGlassBorderTopStandard
import com.luixiang.deskdeck.ui.theme.OledGlassBorderTopSubtle
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledGlassShadowTint
import com.luixiang.deskdeck.ui.theme.OledGlassSpecularHero
import com.luixiang.deskdeck.ui.theme.OledGlassSpecularStandard
import com.luixiang.deskdeck.ui.theme.OledGlassSpecularSubtle
import com.luixiang.deskdeck.ui.theme.OledGlassSurface
import com.luixiang.deskdeck.ui.theme.OledGlassSurfaceHero
import com.luixiang.deskdeck.ui.theme.OledGlassSurfaceSubtle
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime

enum class DeskCardElevation {
    HERO,
    STANDARD,
    SUBTLE
}

/**
 * Crisp Porcelain Light card surface with clear 1.dp hairline border (#E6E6EC / #E2E2EA)
 * and soft ambient shadow so every card separates cleanly over #F5F5F7.
 */
@Composable
fun Modifier.deskGlassSurface(
    shape: Shape,
    elevation: DeskCardElevation = DeskCardElevation.STANDARD,
    containerColorOverride: Color? = null,
    borderColorOverride: Color? = null
): Modifier {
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
        DeskCardElevation.HERO -> 1.dp
        DeskCardElevation.STANDARD -> 1.dp
        DeskCardElevation.SUBTLE -> 0.75.dp
    }
    val shadowDp = when (elevation) {
        DeskCardElevation.HERO -> 5.dp
        DeskCardElevation.STANDARD -> 2.5.dp
        DeskCardElevation.SUBTLE -> 0.dp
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
                    0.40f to Color.Transparent,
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
 * Clean top status strip on Home: brand title + discreet connection pill + battery.
 * Settings lives exclusively in the global 6-icon floating dock / left rail.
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
        ConnectionStatus.CONNECTED -> AccentGreen
        ConnectionStatus.CONNECTING -> AccentAmber
        ConnectionStatus.PREVIEW -> AccentAmber
        ConnectionStatus.ERROR -> AccentCoral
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
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.weight(1f)
        ) {
            Text(
                text = stringResource(R.string.app_name),
                style = MaterialTheme.typography.titleMedium.copy(
                    fontSize = if (compactHeight) 16.sp else 17.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = (-0.3).sp
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )

            Surface(
                color = Color(0xFFFFFFFF),
                shape = CircleShape,
                border = BorderStroke(0.75.dp, OledGlassBorder)
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(5.5.dp)
                            .clip(CircleShape)
                            .background(dotColor)
                    )
                    Text(
                        text = modeLabel,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 10.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }

        Spacer(modifier = Modifier.width(8.dp))

        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(3.dp)
        ) {
            Icon(
                imageVector = Icons.Rounded.PhoneAndroid,
                contentDescription = null,
                tint = DeskTextSecondary,
                modifier = Modifier.size(12.dp)
            )
            Text(
                text = "${battery.percent}%",
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontSize = 11.sp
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
    }
}
