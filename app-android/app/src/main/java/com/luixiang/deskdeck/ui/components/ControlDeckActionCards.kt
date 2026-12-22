package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledGlassSurface
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum

@Composable
internal fun DynamicToggleControlCard(
    card: DeskControlCardItem.LiveToggleCard,
    wasRecentlyTriggered: Boolean,
    onClick: () -> Unit
) {
    val haptic = LocalHapticFeedback.current
    val space = DeskSpace
    val isAlertToggle = card.accent == MacroAccent.CRIMSON
    val activeAccent = if (isAlertToggle) AccentCoral else OledActiveLime
    val activeInk = if (isAlertToggle) Color.White else OledOnActiveLime

    val targetContainer = when {
        wasRecentlyTriggered -> activeAccent.copy(alpha = 0.20f)
        card.isActive -> activeAccent.copy(alpha = 0.12f)
        else -> OledGlassSurface
    }
    val animatedContainer by animateColorAsState(
        targetValue = targetContainer,
        animationSpec = tween(durationMillis = 220),
        label = "toggle_card_bg_${card.id}"
    )

    val activeBorderOverride = if (card.isActive) activeAccent.copy(alpha = 0.42f) else null
    val iconBadgeColor = if (card.isActive) activeAccent else OledGlassControl
    val iconTint = if (card.isActive) activeInk else OledTelemetryPlatinum
    val badgeBgColor = if (card.isActive) activeAccent else OledGlassControl
    val badgeTextColor = if (card.isActive) activeInk else DeskTextSecondary

    val cardShape = RoundedCornerShape(space.cardCornerRadius)
    val minHeight = if (space.isCompactHeight) 92.dp else 124.dp
    val iconBadgeSize = if (space.isCompactHeight) 34.dp else 38.dp
    val iconGlyphSize = if (space.isCompactHeight) 17.dp else 19.dp

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = minHeight)
            .deskGlassSurface(
                shape = cardShape,
                elevation = DeskCardElevation.STANDARD,
                containerColorOverride = animatedContainer,
                borderColorOverride = activeBorderOverride
            )
            .clickable {
                haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                onClick()
            }
            .padding(space.cardPadding)
            .testTag("control_card_${card.id}")
    ) {
        Column(
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                DynamicControlCardIcon(
                    iconSpec = card.iconSpec,
                    iconTint = iconTint,
                    badgeContainerColor = iconBadgeColor,
                    contentDescription = card.title,
                    badgeSize = iconBadgeSize,
                    iconSize = iconGlyphSize
                )

                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(badgeBgColor)
                        .padding(horizontal = 8.dp, vertical = 3.dp)
                        .testTag("control_badge_${card.id}")
                ) {
                    Text(
                        text = card.statusBadge,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 9.5.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = badgeTextColor,
                        maxLines = 1
                    )
                }
            }

            Spacer(modifier = Modifier.height(if (space.isCompactHeight) 8.dp else 12.dp))

            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = card.title,
                    style = MaterialTheme.typography.titleSmall.copy(
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = card.subtitle,
                    style = MaterialTheme.typography.bodySmall.copy(fontSize = 11.sp),
                    color = DeskTextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
internal fun DynamicMacroControlCard(
    macro: MacroButton,
    wasRecentlyTriggered: Boolean,
    onClick: () -> Unit,
    onLongPress: () -> Unit
) {
    val haptic = LocalHapticFeedback.current
    val space = DeskSpace
    val style = macroAccentStyle(macro.accent)

    val animatedContainer by animateColorAsState(
        targetValue = if (wasRecentlyTriggered) OledActiveLime.copy(alpha = 0.16f) else style.containerColor,
        animationSpec = tween(durationMillis = 200),
        label = "macro_card_bg_${macro.id}"
    )

    val cardShape = RoundedCornerShape(space.cardCornerRadius)
    val minHeight = if (space.isCompactHeight) 92.dp else 122.dp
    val iconBadgeSize = if (space.isCompactHeight) 34.dp else 38.dp
    val iconGlyphSize = if (space.isCompactHeight) 17.dp else 19.dp

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = minHeight)
            .deskGlassSurface(
                shape = cardShape,
                elevation = DeskCardElevation.STANDARD,
                containerColorOverride = animatedContainer,
                borderColorOverride = if (wasRecentlyTriggered) OledActiveLime.copy(alpha = 0.48f) else null
            )
            .combinedClickable(
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onClick()
                },
                onLongClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onLongPress()
                }
            )
            .padding(space.cardPadding)
            .testTag("macro_btn_${macro.id}")
    ) {
        Column(
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                DynamicControlCardIcon(
                    iconKey = macro.iconKey,
                    customImageUri = macro.customImageUri,
                    iconTint = if (wasRecentlyTriggered) OledOnActiveLime else style.iconColor,
                    badgeContainerColor = if (wasRecentlyTriggered) OledActiveLime else style.iconBadgeColor,
                    contentDescription = macro.label,
                    badgeSize = iconBadgeSize,
                    iconSize = iconGlyphSize
                )

                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(OledGlassControl)
                        .padding(horizontal = 8.dp, vertical = 3.dp)
                ) {
                    Text(
                        text = macro.actionType.name.replace('_', ' '),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 9.sp
                        ),
                        color = DeskTextMuted,
                        maxLines = 1
                    )
                }
            }

            Spacer(modifier = Modifier.height(if (space.isCompactHeight) 8.dp else 12.dp))

            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = macro.label,
                    style = MaterialTheme.typography.titleSmall.copy(
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = macro.payload.ifBlank { stringResource(R.string.control_deck_long_press_hint) },
                    style = MaterialTheme.typography.bodySmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.sp
                    ),
                    color = DeskTextMuted,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}

@Composable
internal fun ControlDeckEmptyFilterCard(
    onResetFilter: () -> Unit
) {
    val space = DeskSpace
    DeskCard(
        modifier = Modifier
            .fillMaxWidth()
            .testTag("control_deck_empty_card"),
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Icon(
                imageVector = Icons.Rounded.GridView,
                contentDescription = null,
                tint = DeskTextMuted,
                modifier = Modifier.size(26.dp)
            )
            Text(
                text = stringResource(R.string.control_deck_empty_title),
                style = MaterialTheme.typography.bodyMedium,
                color = DeskTextSecondary
            )
            Button(
                onClick = onResetFilter,
                shape = CircleShape,
                colors = ButtonDefaults.buttonColors(
                    containerColor = OledCtaWhite,
                    contentColor = OledOnCtaWhite
                ),
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                modifier = Modifier
                    .height(34.dp)
                    .testTag("control_deck_empty_reset_btn")
            ) {
                Text(
                    text = stringResource(R.string.control_deck_empty_reset),
                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold)
                )
            }
        }
    }
}
