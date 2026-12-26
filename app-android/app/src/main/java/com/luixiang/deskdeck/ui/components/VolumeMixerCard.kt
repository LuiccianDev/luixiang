package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MicOff
import androidx.compose.material.icons.rounded.Speaker
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.PcAudioMixerState
import com.luixiang.deskdeck.ui.components.IosHairlineDivider
import com.luixiang.deskdeck.ui.components.IosSlider
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import kotlin.math.roundToInt

/**
 * Reusable borderless tonal Volume Mixer card displaying individual volume sliders
 * for active PC applications and the PC microphone, adapting smoothly between
 * light and dark themes with generous internal padding.
 */
@Composable
fun VolumeMixerCard(
    mixer: PcAudioMixerState,
    pcName: String,
    onAppVolumeChange: (String, Int) -> Unit,
    onToggleAppMute: (String) -> Unit,
    onMicVolumeChange: (Int) -> Unit,
    onToggleMicMute: () -> Unit,
    modifier: Modifier = Modifier,
    scrollable: Boolean = false,
    masterVolumePercent: Int? = null,
    isMasterMuted: Boolean = false,
    onMasterVolumeChange: ((Int) -> Unit)? = null,
    onToggleMasterMute: (() -> Unit)? = null
) {
    val space = DeskSpace
    val haptic = LocalHapticFeedback.current
    val activeAppsCount = mixer.channels.count { !it.isMuted && it.volumePercent > 0 }

    DeskCard(
        modifier = modifier.testTag("volume_mixer_card"),
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = (if (scrollable) Modifier.fillMaxSize() else Modifier.fillMaxWidth())
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.volume_mixer_title),
                titleColor = DeskTextSecondary,
                trailingContent = {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Surface(
                            color = OledGlassControl,
                            shape = CircleShape
                        ) {
                            Text(
                                text = "$activeAppsCount/${mixer.channels.size}",
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontFamily = JetBrainsMono,
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = OledActiveLimeInk,
                                modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp)
                            )
                        }
                        if (pcName.isNotBlank()) {
                            Text(
                                text = pcName,
                                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                                color = DeskTextMuted,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }
            )

            if (masterVolumePercent != null && onMasterVolumeChange != null && onToggleMasterMute != null) {
                MasterOutputMixerRow(
                    volumePercent = masterVolumePercent,
                    isMuted = isMasterMuted,
                    onVolumeChange = onMasterVolumeChange,
                    onToggleMute = {
                        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                        onToggleMasterMute()
                    }
                )
            }

            // Microphone Channel Strip
            MicrophoneMixerRow(
                volumePercent = mixer.micVolumePercent,
                isMuted = mixer.isMicMuted,
                onVolumeChange = onMicVolumeChange,
                onToggleMute = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onToggleMicMute()
                }
            )

            // Active Applications Section Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = stringResource(R.string.volume_mixer_active_apps).uppercase(),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 11.sp,
                        letterSpacing = 0.8.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextSecondary
                )
                Text(
                    text = stringResource(R.string.volume_mixer_apps_count, mixer.channels.size),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 11.sp
                    ),
                    color = DeskTextMuted
                )
            }

            // Active Applications Sliders List
            val listModifier = if (scrollable) {
                Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .verticalScroll(rememberScrollState())
            } else {
                Modifier.fillMaxWidth()
            }

            if (mixer.channels.isEmpty()) {
                Box(
                    modifier = listModifier
                        .clip(RoundedCornerShape(16.dp))
                        .background(DeskSurfaceElevated)
                        .padding(horizontal = 18.dp, vertical = 24.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.GraphicEq,
                            contentDescription = null,
                            tint = DeskTextMuted,
                            modifier = Modifier.size(24.dp)
                        )
                        Text(
                            text = stringResource(R.string.volume_mixer_empty_apps),
                            style = MaterialTheme.typography.bodyMedium,
                            color = DeskTextMuted
                        )
                    }
                }
            } else {
                Column(
                    modifier = listModifier,
                    verticalArrangement = Arrangement.spacedBy(0.dp)
                ) {
                    mixer.channels.forEachIndexed { idx, channel ->
                        if (idx > 0) {
                            IosHairlineDivider(startIndent = 48.dp)
                        }
                        AppVolumeChannelRow(
                            channel = channel,
                            onVolumeChange = { onAppVolumeChange(channel.id, it) },
                            onToggleMute = {
                                haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                onToggleAppMute(channel.id)
                            }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MasterOutputMixerRow(
    volumePercent: Int,
    isMuted: Boolean,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit
) {
    val accent = if (isMuted) AccentCoral else OledTelemetryPlatinum
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 2.dp, vertical = 6.dp)
            .testTag("volume_mixer_master_section"),
        verticalArrangement = Arrangement.spacedBy(6.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .background(if (isMuted) AccentCoral.copy(alpha = 0.16f) else OledGlassControl)
                    .clickable(onClick = onToggleMute)
                    .testTag("pc_master_mute_btn"),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    painter = painterResource(
                        if (isMuted) LucideR.drawable.lucide_ic_volume_x
                        else LucideR.drawable.lucide_ic_speaker
                    ),
                    contentDescription = stringResource(R.string.cd_volume_icon),
                    tint = accent,
                    modifier = Modifier.size(19.dp)
                )
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = stringResource(R.string.control_deck_master_audio_title),
                    style = MaterialTheme.typography.titleMedium.copy(fontSize = 14.sp, fontWeight = FontWeight.SemiBold),
                    color = DeskTextPrimary
                )
                Text(
                    text = if (isMuted) stringResource(R.string.pc_mic_muted) else "$volumePercent%",
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                    color = if (isMuted) AccentCoral else DeskTextSecondary
                )
            }
        }
        IosSlider(
            value = if (isMuted) 0f else volumePercent.toFloat(),
            onValueChange = { onVolumeChange(it.roundToInt()) },
            valueRange = 0f..100f,
            activeColor = accent,
            modifier = Modifier
                .fillMaxWidth()
                .testTag("pc_master_volume_slider")
        )
    }
    IosHairlineDivider(startIndent = 60.dp)
}

@Composable
private fun MicrophoneMixerRow(
    volumePercent: Int,
    isMuted: Boolean,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit
) {
    val micAccent by animateColorAsState(
        targetValue = if (isMuted) AccentCoral else OledActiveLimeInk,
        animationSpec = tween(durationMillis = 220),
        label = "micAccent"
    )
    val containerBg by animateColorAsState(
        targetValue = if (isMuted) AccentCoral.copy(alpha = 0.14f) else OledGlassControl,
        animationSpec = tween(durationMillis = 220),
        label = "micContainerBg"
    )

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 2.dp, vertical = 6.dp)
            .testTag("volume_mixer_mic_section"),
        verticalArrangement = Arrangement.spacedBy(6.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .background(if (isMuted) AccentCoral.copy(alpha = 0.14f) else OledActiveSoftTint)
                    .clickable(onClick = onToggleMute)
                    .testTag("pc_mic_mute_btn"),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    painter = painterResource(
                        if (isMuted) LucideR.drawable.lucide_ic_mic_off
                        else LucideR.drawable.lucide_ic_mic
                    ),
                    contentDescription = stringResource(R.string.cd_toggle_mic),
                    tint = micAccent,
                    modifier = Modifier.size(19.dp)
                )
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(
                    text = stringResource(R.string.volume_mixer_mic_label),
                    style = MaterialTheme.typography.titleMedium.copy(
                        fontSize = 15.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = if (isMuted) {
                        stringResource(R.string.volume_mixer_mic_muted)
                    } else {
                        stringResource(R.string.volume_mixer_mic_active)
                    },
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = micAccent
                )
            }

            Surface(
                color = DeskSurfacePill,
                shape = RoundedCornerShape(10.dp)
            ) {
                Text(
                    text = if (isMuted) stringResource(R.string.control_deck_muted_badge) else "$volumePercent%",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold
                    ),
                    color = if (isMuted) AccentRedSoft else DeskTextPrimary,
                    modifier = Modifier
                        .padding(horizontal = 11.dp, vertical = 5.dp)
                        .testTag("pc_mic_status_label")
                )
            }
        }

        IosSlider(
            value = if (isMuted) 0f else volumePercent.toFloat(),
            onValueChange = { onVolumeChange(it.roundToInt()) },
            valueRange = 0f..100f,
            activeColor = micAccent,
            modifier = Modifier
                .fillMaxWidth()
                .testTag("pc_mic_slider")
        )
    }
}

@Composable
private fun AppVolumeChannelRow(
    channel: AppAudioChannel,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit
) {
    val isEffectivelySilent = channel.isMuted || channel.volumePercent == 0
    val effectiveTint by animateColorAsState(
        targetValue = if (isEffectivelySilent) DeskTextMuted else OledTelemetryPlatinum,
        animationSpec = tween(durationMillis = 200),
        label = "appChannelTint"
    )

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 2.dp, vertical = 10.dp)
            .testTag("app_channel_row_${channel.id}"),
        verticalArrangement = Arrangement.spacedBy(6.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            val lucideRes = androidx.compose.runtime.remember(channel.iconKey, channel.appName) {
                lucideDrawableForKey(channel.iconKey, channel.appName)
            }
            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(CircleShape)
                    .background(OledGlassControl),
                contentAlignment = Alignment.Center
            ) {
                if (lucideRes != null) {
                    Icon(
                        painter = painterResource(lucideRes),
                        contentDescription = null,
                        tint = effectiveTint,
                        modifier = Modifier.size(17.dp)
                    )
                } else {
                    Icon(
                        imageVector = iconForKey(channel.iconKey),
                        contentDescription = null,
                        tint = effectiveTint,
                        modifier = Modifier.size(17.dp)
                    )
                }
            }

            Text(
                text = channel.appName,
                style = MaterialTheme.typography.bodyLarge.copy(
                    fontWeight = FontWeight.Medium,
                    fontSize = 14.sp
                ),
                color = if (channel.isMuted) DeskTextMuted else DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f)
            )

            Surface(
                color = DeskSurfacePill,
                shape = RoundedCornerShape(8.dp)
            ) {
                Text(
                    text = if (channel.isMuted) "0%" else "${channel.volumePercent}%",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = if (channel.isMuted) AccentRedSoft else DeskTextSecondary,
                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                )
            }

            Box(
                modifier = Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onToggleMute)
                    .testTag("app_mute_${channel.id}"),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    painter = painterResource(
                        if (isEffectivelySilent) LucideR.drawable.lucide_ic_volume_x
                        else LucideR.drawable.lucide_ic_volume_2
                    ),
                    contentDescription = stringResource(R.string.cd_toggle_app_mute),
                    tint = if (channel.isMuted) AccentCoral else DeskTextSecondary,
                    modifier = Modifier.size(18.dp)
                )
            }
        }

        IosSlider(
            value = if (channel.isMuted) 0f else channel.volumePercent.toFloat(),
            onValueChange = { onVolumeChange(it.roundToInt()) },
            valueRange = 0f..100f,
            activeColor = effectiveTint,
            modifier = Modifier
                .fillMaxWidth()
                .testTag("app_volume_${channel.id}")
        )
    }
}
