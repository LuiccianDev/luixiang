package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Podcasts
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.SportsEsports
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Work
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.bridge.BridgeCommandAck
import com.luixiang.deskdeck.data.bridge.ReconnectState
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.AccentTeal
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledGlassSurface
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import java.util.Locale

@Composable
internal fun ControlDeckStatusHeaderCard(
    pcName: String,
    transportBadge: String,
    connectionStatus: ConnectionStatus,
    reconnectState: ReconnectState,
    lastCommandAck: BridgeCommandAck?,
    onOpenBridgeSettings: () -> Unit,
    onRetryReconnect: () -> Unit
) {
    val space = DeskSpace
    val statusDotColor = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> OledTelemetryPlatinum
        ConnectionStatus.CONNECTING -> AccentAmber
        ConnectionStatus.PREVIEW -> AccentAmber
        ConnectionStatus.ERROR -> AccentCoral
    }
    val statusLabel = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> "$transportBadge · ${stringResource(R.string.quick_hub_live)}"
        ConnectionStatus.CONNECTING -> stringResource(R.string.status_syncing)
        ConnectionStatus.PREVIEW -> "$transportBadge · ${stringResource(R.string.status_preview)}"
        ConnectionStatus.ERROR -> if (reconnectState.isReconnecting) {
            stringResource(R.string.status_retry_attempt, reconnectState.attempt)
        } else {
            stringResource(R.string.status_offline)
        }
    }

    DeskCard(
        modifier = Modifier
            .fillMaxWidth()
            .testTag("control_deck_status_banner"),
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.HERO
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(
                    horizontal = if (space.isCompactHeight) 12.dp else space.cardPadding,
                    vertical = if (space.isCompactHeight) 10.dp else 13.dp
                ),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    modifier = Modifier.weight(1f)
                ) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(statusDotColor)
                    )
                    Column {
                        Text(
                            text = stringResource(R.string.control_deck_title),
                            style = MaterialTheme.typography.titleSmall.copy(
                                fontSize = if (space.isCompactHeight) 14.sp else 16.sp,
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = DeskTextPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Text(
                            text = "$pcName · $statusLabel",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 10.sp
                            ),
                            color = DeskTextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }

                Spacer(modifier = Modifier.width(8.dp))

                Row(
                    modifier = Modifier
                        .height(30.dp)
                        .clip(CircleShape)
                        .background(OledGlassControl)
                        .border(0.75.dp, OledGlassBorder, CircleShape)
                        .clickable(onClick = onOpenBridgeSettings)
                        .padding(horizontal = 10.dp)
                        .testTag("control_deck_bridge_btn"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Tune,
                        contentDescription = stringResource(R.string.cd_open_bridge_settings),
                        tint = OledTelemetryPlatinum,
                        modifier = Modifier.size(13.dp)
                    )
                    Text(
                        text = transportBadge,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 10.5.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary
                    )
                }
            }

            // Inline Command Acknowledgment badge
            AnimatedVisibility(
                visible = lastCommandAck != null,
                enter = fadeIn() + expandVertically(),
                exit = fadeOut() + shrinkVertically()
            ) {
                lastCommandAck?.let { ack ->
                    val ackColor = if (ack.ok) AccentGreen else AccentCoral
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(ackColor.copy(alpha = 0.12f))
                            .padding(horizontal = 12.dp, vertical = 8.dp)
                            .testTag("control_deck_ack_badge"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Icon(
                            imageVector = if (ack.ok) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline,
                            contentDescription = null,
                            tint = ackColor,
                            modifier = Modifier.size(16.dp)
                        )
                        Text(
                            text = ack.commandType.uppercase(Locale.US),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = ackColor
                        )
                        Text(
                            text = ack.message,
                            style = MaterialTheme.typography.bodySmall,
                            color = DeskTextPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f)
                        )
                    }
                }
            }

            // Active Exponential-Backoff Reconnect Recovery strip
            AnimatedVisibility(
                visible = reconnectState.isReconnecting,
                enter = fadeIn() + expandVertically(),
                exit = fadeOut() + shrinkVertically()
            ) {
                val delaySec = String.format(Locale.US, "%.1f", reconnectState.nextDelayMs / 1000.0)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(AccentAmber.copy(alpha = 0.14f))
                        .padding(horizontal = 12.dp, vertical = 8.dp)
                        .testTag("control_deck_reconnect_strip"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = stringResource(R.string.status_reconnecting_in, reconnectState.attempt, delaySec),
                        style = MaterialTheme.typography.labelMedium.copy(fontFamily = JetBrainsMono),
                        color = AccentAmber,
                        modifier = Modifier.weight(1f)
                    )
                    Surface(
                        onClick = onRetryReconnect,
                        shape = RoundedCornerShape(10.dp),
                        color = AccentAmber.copy(alpha = 0.22f),
                        modifier = Modifier.testTag("control_deck_retry_btn")
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Refresh,
                                contentDescription = stringResource(R.string.cd_retry_bridge),
                                tint = AccentAmber,
                                modifier = Modifier.size(14.dp)
                            )
                            Text(
                                text = stringResource(R.string.control_deck_retry_now),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = AccentAmber
                            )
                        }
                    }
                }
            }
        }
    }
}

/**
 * Clean, minimal Control Deck header: title + compact active workspace/power pill + filter chips.
 * Workspace & Power switchers live cleanly below the card grid in [ControlDeckWorkspacePowerCard].
 */
@Composable
internal fun ControlDeckTopFilterBar(
    activeProfileLabel: String,
    activePowerProfile: PowerProfilePreset,
    activeFilter: ControlCardCategory,
    onSelectFilter: (ControlCardCategory) -> Unit
) {
    val space = DeskSpace
    val filterChipHeight = if (space.isCompactHeight) 28.dp else 32.dp
    val powerLabel = when (activePowerProfile) {
        PowerProfilePreset.GAMING -> stringResource(R.string.power_profile_gaming)
        PowerProfilePreset.SILENT -> stringResource(R.string.power_profile_silent)
        PowerProfilePreset.PERFORMANCE -> stringResource(R.string.power_profile_performance)
    }

    Column(
        modifier = Modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(if (space.isCompactHeight) 6.dp else 10.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = stringResource(R.string.control_deck_title),
                style = MaterialTheme.typography.titleLarge.copy(
                    fontSize = if (space.isCompactHeight) 17.sp else 20.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = (-0.3).sp
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Box(
                modifier = Modifier
                    .clip(CircleShape)
                    .background(Color(0xFFEBEBF0))
                    .padding(horizontal = 11.dp, vertical = 5.dp)
                    .testTag("control_deck_active_profile_pill")
            ) {
                Text(
                    text = "$activeProfileLabel · $powerLabel",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1
                )
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            val filters = listOf(
                ControlCardCategory.ALL to stringResource(R.string.control_deck_filter_all),
                ControlCardCategory.TOGGLES to stringResource(R.string.control_deck_filter_toggles),
                ControlCardCategory.MACROS to stringResource(R.string.control_deck_filter_macros)
            )
            filters.forEach { (category, label) ->
                val selected = category == activeFilter
                val activeBg = OledCtaWhite
                val activeFg = OledOnCtaWhite
                Box(
                    modifier = Modifier
                        .height(filterChipHeight)
                        .clip(CircleShape)
                        .background(if (selected) activeBg else OledGlassSurface)
                        .then(
                            if (selected) Modifier
                            else Modifier.border(1.dp, OledGlassBorder, CircleShape)
                        )
                        .clickable { onSelectFilter(category) }
                        .padding(horizontal = 14.dp)
                        .testTag("control_filter_${category.name}"),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = label,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.5.sp,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                        ),
                        color = if (selected) activeFg else DeskTextSecondary,
                        maxLines = 1
                    )
                }
            }
        }
    }
}

/**
 * Calm grouped card tucked neatly below the Control Deck action grid, holding the
 * Work/Gaming profile switcher and Gaming/Silent/Performance power profile pills.
 */
@Composable
internal fun ControlDeckWorkspacePowerCard(
    activeProfile: MacroProfileId,
    activeCustomProfileId: String?,
    customProfiles: List<CustomDeckProfile>,
    activePowerProfile: PowerProfilePreset,
    onSelectProfile: (MacroProfileId) -> Unit,
    onSelectCustomProfile: (String) -> Unit,
    onSelectPowerProfile: (PowerProfilePreset) -> Unit
) {
    val space = DeskSpace
    val haptic = LocalHapticFeedback.current
    val visibleProfiles = MacroProfileId.entries.filter { it != MacroProfileId.STREAMING }
    val allLabels = buildList {
        visibleProfiles.forEach { add(it.label) }
        customProfiles.forEach { add(it.name) }
    }
    val allTags = buildList {
        visibleProfiles.forEach { add("macro_profile_${it.name}") }
        customProfiles.forEach { add("macro_profile_${it.id}") }
    }
    val selectedProfileIdx = if (activeCustomProfileId != null) {
        val customIdx = customProfiles.indexOfFirst { it.id == activeCustomProfileId }
        if (customIdx >= 0) visibleProfiles.size + customIdx else 0
    } else {
        visibleProfiles.indexOf(activeProfile).coerceAtLeast(0)
    }
    val selectByIndex: (Int) -> Unit = { idx ->
        if (idx < visibleProfiles.size) {
            onSelectProfile(visibleProfiles[idx])
        } else {
            customProfiles.getOrNull(idx - visibleProfiles.size)?.let { onSelectCustomProfile(it.id) }
        }
    }
    val powerProfiles = PowerProfilePreset.entries
    val selectedPowerIdx = powerProfiles.indexOf(activePowerProfile).coerceAtLeast(0)
    val powerLabels = powerProfiles.map { preset ->
        when (preset) {
            PowerProfilePreset.GAMING -> stringResource(R.string.power_profile_gaming)
            PowerProfilePreset.SILENT -> stringResource(R.string.power_profile_silent)
            PowerProfilePreset.PERFORMANCE -> stringResource(R.string.power_profile_performance)
        }
    }
    val powerCds = powerLabels.map { label -> stringResource(R.string.cd_select_power_profile, label) }

    val profileSelector: @Composable (Modifier, androidx.compose.ui.unit.Dp) -> Unit = { selMod, h ->
        if (allLabels.size <= 3) {
            IosSegmentedControl(
                options = allLabels,
                selectedIndex = selectedProfileIdx,
                onSelect = selectByIndex,
                itemTestTags = allTags,
                modifier = selMod.testTag("macro_profile_switcher"),
                height = h
            )
        } else {
            Row(
                modifier = selMod
                    .horizontalScroll(rememberScrollState())
                    .testTag("macro_profile_switcher"),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                allLabels.forEachIndexed { idx, label ->
                    val selected = idx == selectedProfileIdx
                    Box(
                        modifier = Modifier
                            .height(h)
                            .clip(CircleShape)
                            .background(if (selected) OledActiveSoftTint else Color(0xFFEBEBF0))
                            .border(
                                width = 1.dp,
                                color = if (selected) Color(0xFFF6C9DA) else OledGlassBorder,
                                shape = CircleShape
                            )
                            .clickable { selectByIndex(idx) }
                            .padding(horizontal = 13.dp)
                            .testTag(allTags[idx]),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = label,
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 11.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                            ),
                            color = if (selected) OledActiveLimeInk else DeskTextPrimary,
                            maxLines = 1
                        )
                    }
                }
            }
        }
    }

    IosGroupedCard(
        modifier = Modifier.fillMaxWidth(),
        cornerRadius = space.cardCornerRadius
    ) {
        if (space.isCompactHeight) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text(
                    text = stringResource(R.string.control_deck_workspace_power_title).uppercase(),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 10.sp,
                        fontWeight = FontWeight.SemiBold,
                        letterSpacing = 0.7.sp
                    ),
                    color = DeskTextMuted
                )
                profileSelector(Modifier.weight(0.9f), 32.dp)
                IosSegmentedControl(
                    options = powerLabels,
                    selectedIndex = selectedPowerIdx,
                    onSelect = { idx ->
                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        onSelectPowerProfile(powerProfiles[idx])
                    },
                    itemTestTags = powerProfiles.map { "power_profile_${it.name}" },
                    itemContentDescriptions = powerCds,
                    modifier = Modifier
                        .weight(1.1f)
                        .testTag("power_profile_selector"),
                    height = 32.dp
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text(
                    text = stringResource(R.string.control_deck_workspace_power_title).uppercase(),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 10.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        letterSpacing = 0.8.sp
                    ),
                    color = DeskTextMuted,
                    modifier = Modifier.padding(horizontal = 2.dp)
                )

                profileSelector(Modifier.fillMaxWidth(), 36.dp)

                IosSegmentedControl(
                    options = powerLabels,
                    selectedIndex = selectedPowerIdx,
                    onSelect = { idx ->
                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        onSelectPowerProfile(powerProfiles[idx])
                    },
                    itemTestTags = powerProfiles.map { "power_profile_${it.name}" },
                    itemContentDescriptions = powerCds,
                    modifier = Modifier.testTag("power_profile_selector"),
                    height = 34.dp
                )
            }
        }
    }
}
