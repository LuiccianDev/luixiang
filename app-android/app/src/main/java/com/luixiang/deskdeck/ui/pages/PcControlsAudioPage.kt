package com.luixiang.deskdeck.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Brightness6
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.RestartAlt
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.subtitleRes
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.VolumeMixerCard
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskOnDanger
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledTelemetryChampagne
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.DeskUiState
import kotlin.math.roundToInt

@Composable
fun PcControlsAudioPage(
    state: DeskUiState,
    onAppVolumeChange: (String, Int) -> Unit,
    onToggleAppMute: (String) -> Unit,
    onMicVolumeChange: (Int) -> Unit,
    onToggleMicMute: () -> Unit,
    onBrightnessChange: (Int) -> Unit,
    onTriggerPowerAction: (PcPowerAction) -> Unit,
    modifier: Modifier = Modifier,
    onMasterVolumeChange: (Int) -> Unit = {},
    onToggleMasterMute: () -> Unit = {}
) {
    val space = DeskSpace
    var pendingPowerAction by remember { mutableStateOf<PcPowerAction?>(null) }

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("pc_controls_audio_page")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                horizontalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                VolumeMixerCard(
                    mixer = state.audioMixer,
                    pcName = state.config.pcName,
                    onAppVolumeChange = onAppVolumeChange,
                    onToggleAppMute = onToggleAppMute,
                    onMicVolumeChange = onMicVolumeChange,
                    onToggleMicMute = onToggleMicMute,
                    scrollable = true,
                    masterVolumePercent = state.media.volume,
                    isMasterMuted = state.media.isMuted,
                    onMasterVolumeChange = onMasterVolumeChange,
                    onToggleMasterMute = onToggleMasterMute,
                    modifier = Modifier
                        .weight(1.12f)
                        .fillMaxHeight()
                )
                DisplayAndPowerCard(
                    brightnessPercent = state.pcControls.brightnessPercent,
                    pcName = state.config.pcName,
                    onBrightnessChange = onBrightnessChange,
                    onRequestPowerAction = { action ->
                        if (action.requiresConfirmation) {
                            pendingPowerAction = action
                        } else {
                            onTriggerPowerAction(action)
                        }
                    },
                    scrollable = true,
                    modifier = Modifier
                        .weight(0.88f)
                        .fillMaxHeight()
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                VolumeMixerCard(
                    mixer = state.audioMixer,
                    pcName = state.config.pcName,
                    onAppVolumeChange = onAppVolumeChange,
                    onToggleAppMute = onToggleAppMute,
                    onMicVolumeChange = onMicVolumeChange,
                    onToggleMicMute = onToggleMicMute,
                    scrollable = false,
                    masterVolumePercent = state.media.volume,
                    isMasterMuted = state.media.isMuted,
                    onMasterVolumeChange = onMasterVolumeChange,
                    onToggleMasterMute = onToggleMasterMute,
                    modifier = Modifier.fillMaxWidth()
                )
                DisplayAndPowerCard(
                    brightnessPercent = state.pcControls.brightnessPercent,
                    pcName = state.config.pcName,
                    onBrightnessChange = onBrightnessChange,
                    onRequestPowerAction = { action ->
                        if (action.requiresConfirmation) {
                            pendingPowerAction = action
                        } else {
                            onTriggerPowerAction(action)
                        }
                    },
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }

    pendingPowerAction?.let { action ->
        AlertDialog(
            onDismissRequest = { pendingPowerAction = null },
            containerColor = DeskSurfaceElevated,
            title = {
                Text(
                    text = "${stringResource(action.labelRes())} ${state.config.pcName}?",
                    color = DeskTextPrimary,
                    style = MaterialTheme.typography.titleMedium
                )
            },
            text = {
                Text(
                    text = stringResource(
                        R.string.pc_power_confirm_body,
                        stringResource(action.labelRes()).lowercase(),
                        state.config.pcName
                    ),
                    color = DeskTextSecondary,
                    style = MaterialTheme.typography.bodyMedium
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        onTriggerPowerAction(action)
                        pendingPowerAction = null
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = AccentCoral,
                        contentColor = DeskOnDanger
                    ),
                    shape = CircleShape,
                    modifier = Modifier.testTag("power_confirm_btn")
                ) {
                    Text(stringResource(R.string.action_confirm), fontWeight = FontWeight.SemiBold)
                }
            },
            dismissButton = {
                TextButton(
                    onClick = { pendingPowerAction = null },
                    modifier = Modifier.testTag("power_cancel_btn")
                ) {
                    Text(stringResource(R.string.action_cancel), color = DeskTextSecondary)
                }
            },
            modifier = Modifier.testTag("power_confirm_dialog")
        )
    }
}

@Composable
private fun DisplayAndPowerCard(
    brightnessPercent: Int,
    pcName: String,
    onBrightnessChange: (Int) -> Unit,
    onRequestPowerAction: (PcPowerAction) -> Unit,
    scrollable: Boolean = false,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val compactHeight = space.isCompactHeight
    val haptic = LocalHapticFeedback.current

    DeskCard(modifier = modifier, cornerRadius = space.cardCornerRadius) {
        val contentMod = if (scrollable) {
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(space.cardPadding)
        } else {
            Modifier
                .fillMaxWidth()
                .padding(space.cardPadding)
        }
        Column(
            modifier = contentMod,
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.display_power_header),
                titleColor = DeskTextSecondary,
                trailingText = pcName
            )

            // Display Brightness Control
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(16.dp))
                    .background(OledGlassControl)
                    .border(0.75.dp, OledGlassBorder, RoundedCornerShape(16.dp))
                    .padding(horizontal = 13.dp, vertical = if (compactHeight) 10.dp else 13.dp),
                verticalArrangement = Arrangement.spacedBy(if (compactHeight) 8.dp else 10.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Brightness6,
                            contentDescription = stringResource(R.string.cd_brightness),
                            tint = OledTelemetryChampagne,
                            modifier = Modifier.size(20.dp)
                        )
                        Text(
                            text = stringResource(R.string.display_brightness_label),
                            style = MaterialTheme.typography.bodyLarge.copy(
                                fontWeight = FontWeight.Medium,
                                fontSize = 14.sp
                            ),
                            color = DeskTextPrimary
                        )
                    }
                    Text(
                        text = "$brightnessPercent%",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Bold
                        ),
                        color = DeskTextPrimary,
                        modifier = Modifier.testTag("pc_brightness_value")
                    )
                }

                Slider(
                    value = brightnessPercent.toFloat(),
                    onValueChange = { onBrightnessChange(it.roundToInt()) },
                    valueRange = 10f..100f,
                    colors = SliderDefaults.colors(
                        thumbColor = OledTelemetryPlatinum,
                        activeTrackColor = OledTelemetryPlatinum,
                        inactiveTrackColor = OledGlassBorder
                    ),
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(28.dp)
                        .testTag("pc_brightness_slider")
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    listOf(
                        stringResource(R.string.brightness_preset_night) to 30,
                        stringResource(R.string.brightness_preset_day) to 75,
                        stringResource(R.string.brightness_preset_max) to 100
                    ).forEach { (label, pct) ->
                        val active = brightnessPercent == pct
                        Surface(
                            onClick = { onBrightnessChange(pct) },
                            color = if (active) OledActiveLime else OledGlassControl,
                            border = if (active) null else BorderStroke(0.75.dp, OledGlassBorder),
                            shape = CircleShape,
                            modifier = Modifier
                                .weight(1f)
                                .height(32.dp)
                                .testTag("brightness_preset_$pct")
                        ) {
                            Box(contentAlignment = Alignment.Center, modifier = Modifier.padding(horizontal = 6.dp)) {
                                Text(
                                    text = "$label · $pct%",
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontSize = 10.5.sp,
                                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium
                                    ),
                                    color = if (active) OledOnActiveLime else DeskTextSecondary,
                                    maxLines = 1
                                )
                            }
                        }
                    }
                }
            }

            // Quick PC System & Power Actions (2x2 Grid)
            val powerRows = PcPowerAction.entries.chunked(2)
            Column(verticalArrangement = Arrangement.spacedBy(space.itemGap)) {
                powerRows.forEach { rowActions ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(space.itemGap)
                    ) {
                        rowActions.forEach { action ->
                            val (icon, tint) = powerActionVisual(action)
                            PowerActionTile(
                                action = action,
                                icon = icon,
                                accent = tint,
                                isDestructive = action == PcPowerAction.RESTART,
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    onRequestPowerAction(action)
                                },
                                modifier = Modifier.weight(1f)
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PowerActionTile(
    action: PcPowerAction,
    icon: ImageVector,
    accent: Color,
    isDestructive: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val compactHeight = DeskSpace.isCompactHeight
    val tileShape = RoundedCornerShape(15.dp)
    Column(
        modifier = modifier
            .heightIn(min = if (compactHeight) 74.dp else 88.dp)
            .clip(tileShape)
            .background(OledGlassControl)
            .border(
                0.75.dp,
                if (isDestructive) AccentCoral.copy(alpha = 0.28f) else OledGlassBorder,
                tileShape
            )
            .clickable(onClick = onClick)
            .padding(if (compactHeight) 11.dp else 13.dp)
            .testTag("power_action_${action.name}"),
        verticalArrangement = Arrangement.SpaceBetween
    ) {
        Box(
            modifier = Modifier
                .size(if (compactHeight) 28.dp else 32.dp)
                .clip(CircleShape)
                .background(if (isDestructive) AccentCoral.copy(alpha = 0.16f) else OledGlassControl),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = stringResource(action.labelRes()),
                tint = accent,
                modifier = Modifier.size(if (compactHeight) 15.dp else 17.dp)
            )
        }
        Spacer(modifier = Modifier.height(6.dp))
        Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text(
                text = stringResource(action.labelRes()),
                style = MaterialTheme.typography.bodyLarge.copy(
                    fontWeight = FontWeight.SemiBold,
                    fontSize = if (compactHeight) 12.5.sp else 13.5.sp
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                text = stringResource(action.subtitleRes()),
                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 10.5.sp),
                color = DeskTextMuted,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
private fun powerActionVisual(action: PcPowerAction): Pair<ImageVector, Color> = when (action) {
    PcPowerAction.LOCK -> Icons.Rounded.Lock to OledTelemetryPlatinum
    PcPowerAction.DISPLAY_OFF -> Icons.Rounded.DarkMode to OledTelemetryPlatinum
    PcPowerAction.SLEEP -> Icons.Rounded.Bedtime to OledTelemetryPlatinum
    PcPowerAction.RESTART -> Icons.Rounded.RestartAlt to AccentCoral
}
