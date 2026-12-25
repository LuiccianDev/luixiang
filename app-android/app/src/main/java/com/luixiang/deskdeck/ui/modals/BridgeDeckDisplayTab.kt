package com.luixiang.deskdeck.ui.modals

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentOrange
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.titleRes
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.HostMonitorSettingsState

/**
 * Module 2: Workspace & Alerts (background monitor, alert thresholds, visible pages, macros).
 */
internal fun LazyListScope.bridgeWorkspaceAlertsTabItems(
    hostSettings: HostMonitorSettingsState,
    alertsEnabled: Boolean,
    onAlertsEnabledChange: (Boolean) -> Unit,
    cpuLimit: Int,
    onCpuLimitChange: (Int) -> Unit,
    ramLimit: Int,
    onRamLimitChange: (Int) -> Unit,
    diskLimit: Int,
    onDiskLimitChange: (Int) -> Unit,
    cpuTempLimit: Int,
    onCpuTempLimitChange: (Int) -> Unit,
    gpuTempLimit: Int,
    onGpuTempLimitChange: (Int) -> Unit,
    enabledPages: List<String>,
    onEnabledPagesChange: (List<String>) -> Unit,
    onToggleMonitorService: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    onAddMacroClick: () -> Unit,
    onResetMacros: () -> Unit,
    activeMacroProfile: MacroProfileId = MacroProfileId.WORK,
    activeCustomProfileId: String? = null,
    customDeckProfiles: List<CustomDeckProfile> = emptyList(),
    macroProfiles: Map<MacroProfileId, List<MacroButton>> = emptyMap(),
    onSelectMacroProfile: (MacroProfileId) -> Unit = {},
    onSelectCustomProfile: (String) -> Unit = {},
    onCreateCustomProfile: (String, DeckProfilePreset, List<MacroButton>) -> Unit = { _, _, _ -> },
    onDeleteCustomProfile: (String) -> Unit = {},
    controlHeight: Dp
) {
    item(key = "workspace_deck_profiles", contentType = "deck_profiles") {
        DeckProfilesSettingsSection(
            activeMacroProfile = activeMacroProfile,
            activeCustomProfileId = activeCustomProfileId,
            customDeckProfiles = customDeckProfiles,
            macroProfiles = macroProfiles,
            onSelectMacroProfile = onSelectMacroProfile,
            onSelectCustomProfile = onSelectCustomProfile,
            onCreateCustomProfile = onCreateCustomProfile,
            onDeleteCustomProfile = onDeleteCustomProfile
        )
    }

    item(key = "workspace_monitor_alerts", contentType = "display_controls") {
        SettingsGroupedCard {
            CompactSwitchRow(
                title = stringResource(R.string.deck_monitor_service_title),
                subtitle = hostSettings.monitorStatus.transportMode.badge,
                checked = hostSettings.monitorStatus.isServiceRunning,
                onCheckedChange = { onToggleMonitorService() }
            )

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)

            CompactSwitchRow(
                title = stringResource(R.string.deck_alerts_title),
                checked = alertsEnabled,
                onCheckedChange = {
                    onAlertsEnabledChange(it)
                    onUpdateThresholds(
                        hostSettings.thresholds.copy(
                            alertsEnabled = it,
                            cpuThresholdPercent = cpuLimit,
                            ramThresholdPercent = ramLimit,
                            diskThresholdPercent = diskLimit,
                            cpuTempThresholdC = cpuTempLimit,
                            gpuTempThresholdC = gpuTempLimit
                        )
                    )
                }
            )

            AnimatedVisibility(visible = alertsEnabled) {
                Column(
                    modifier = Modifier.padding(top = 4.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    ThresholdSliderRow(stringResource(R.string.deck_cpu_alert_limit), cpuLimit) { next ->
                        onCpuLimitChange(next)
                        onUpdateThresholds(
                            hostSettings.thresholds.copy(
                                alertsEnabled = alertsEnabled,
                                cpuThresholdPercent = next,
                                ramThresholdPercent = ramLimit,
                                diskThresholdPercent = diskLimit,
                                cpuTempThresholdC = cpuTempLimit,
                                gpuTempThresholdC = gpuTempLimit
                            )
                        )
                    }
                    ThresholdSliderRow(stringResource(R.string.deck_ram_alert_limit), ramLimit) { next ->
                        onRamLimitChange(next)
                        onUpdateThresholds(
                            hostSettings.thresholds.copy(
                                alertsEnabled = alertsEnabled,
                                cpuThresholdPercent = cpuLimit,
                                ramThresholdPercent = next,
                                diskThresholdPercent = diskLimit,
                                cpuTempThresholdC = cpuTempLimit,
                                gpuTempThresholdC = gpuTempLimit
                            )
                        )
                    }
                    ThresholdSliderRow(stringResource(R.string.deck_disk_alert_limit), diskLimit) { next ->
                        onDiskLimitChange(next)
                        onUpdateThresholds(
                            hostSettings.thresholds.copy(
                                alertsEnabled = alertsEnabled,
                                cpuThresholdPercent = cpuLimit,
                                ramThresholdPercent = ramLimit,
                                diskThresholdPercent = next,
                                cpuTempThresholdC = cpuTempLimit,
                                gpuTempThresholdC = gpuTempLimit
                            )
                        )
                    }
                    ThresholdSliderRow(
                        label = stringResource(R.string.deck_cpu_thermal_limit),
                        value = cpuTempLimit,
                        unit = "°C",
                        valueRange = 50f..100f,
                        accentColor = AccentAmber
                    ) { next ->
                        onCpuTempLimitChange(next)
                        onUpdateThresholds(
                            hostSettings.thresholds.copy(
                                alertsEnabled = alertsEnabled,
                                cpuThresholdPercent = cpuLimit,
                                ramThresholdPercent = ramLimit,
                                diskThresholdPercent = diskLimit,
                                cpuTempThresholdC = next,
                                gpuTempThresholdC = gpuTempLimit
                            )
                        )
                    }
                    ThresholdSliderRow(
                        label = stringResource(R.string.deck_gpu_thermal_limit),
                        value = gpuTempLimit,
                        unit = "°C",
                        valueRange = 50f..100f,
                        accentColor = AccentOrange
                    ) { next ->
                        onGpuTempLimitChange(next)
                        onUpdateThresholds(
                            hostSettings.thresholds.copy(
                                alertsEnabled = alertsEnabled,
                                cpuThresholdPercent = cpuLimit,
                                ramThresholdPercent = ramLimit,
                                diskThresholdPercent = diskLimit,
                                cpuTempThresholdC = cpuTempLimit,
                                gpuTempThresholdC = next
                            )
                        )
                    }
                }
            }
        }
    }

    item(key = "visible_pages_group", contentType = "page_toggle_group") {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            SettingsSectionLabel(text = stringResource(R.string.deck_visible_pages_header))
            SettingsGroupedCard {
                DeskPageId.entries.forEachIndexed { idx, page ->
                    val isOn = enabledPages.contains(page.name)
                    if (idx > 0) {
                        HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
                    }
                    CompactSwitchRow(
                        title = stringResource(page.titleRes()),
                        checked = isOn,
                        onCheckedChange = { checked ->
                            val updated = if (!checked && enabledPages.size > 1) {
                                enabledPages - page.name
                            } else if (checked && !isOn) {
                                enabledPages + page.name
                            } else enabledPages
                            onEnabledPagesChange(updated)
                        },
                        onRowClick = {
                            val updated = if (isOn && enabledPages.size > 1) {
                                enabledPages - page.name
                            } else if (!isOn) {
                                enabledPages + page.name
                            } else enabledPages
                            onEnabledPagesChange(updated)
                        }
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                FilledTonalButton(
                    onClick = onAddMacroClick,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledActiveSoftTint,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                ) {
                    Icon(
                        Icons.Rounded.Add,
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.deck_new_macro_btn),
                        color = DeskTextPrimary,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                FilledTonalButton(
                    onClick = onResetMacros,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = DeskSurfacePill,
                        contentColor = DeskTextSecondary
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                ) {
                    Icon(
                        Icons.Rounded.Refresh,
                        contentDescription = null,
                        tint = DeskTextSecondary,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.deck_reset_keys_btn),
                        color = DeskTextSecondary,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}

/**
 * Module 3: Preferences (language, startup cover, screen behavior, city, dock visibility, protocol summary).
 */
internal fun LazyListScope.bridgePreferencesTabItems(
    bridgeState: BridgeSettingsUiState,
    cityName: String,
    onCityNameChange: (String) -> Unit,
    keepScreenOn: Boolean,
    onKeepScreenOnChange: (Boolean) -> Unit,
    landscapeLock: Boolean,
    onLandscapeLockChange: (Boolean) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit,
    onPreviewSplashStyle: (AppSplashStyle) -> Unit,
    onSetAppLanguage: (AppLanguage) -> Unit,
    onSetAmbientMotionEnabled: (Boolean) -> Unit,
    onSetShowBottomQuickControls: (Boolean) -> Unit
) {
    item(key = "preferences_appearance", contentType = "preferences_header") {
        PreferencesAppearanceSection(
            splashStyle = bridgeState.config.splashStyle,
            language = bridgeState.config.language,
            ambientMotionEnabled = bridgeState.config.ambientMotionEnabled,
            showBottomQuickControls = bridgeState.config.showBottomQuickControls,
            onSetSplashStyle = onSetSplashStyle,
            onPreviewSplashStyle = onPreviewSplashStyle,
            onSetAppLanguage = onSetAppLanguage,
            onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
            onSetShowBottomQuickControls = onSetShowBottomQuickControls
        )
    }

    item(key = "preferences_device_group", contentType = "device_prefs") {
        SettingsGroupedCard {
            CompactSwitchRow(
                title = stringResource(R.string.deck_keep_screen_on_title),
                checked = keepScreenOn,
                onCheckedChange = onKeepScreenOnChange
            )

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
            CompactSwitchRow(
                title = stringResource(R.string.deck_landscape_lock_title),
                checked = landscapeLock,
                onCheckedChange = onLandscapeLockChange
            )

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
            DeskTextField(
                value = cityName,
                onValueChange = onCityNameChange,
                label = stringResource(R.string.deck_weather_city_label),
                modifier = Modifier.fillMaxWidth()
            )
        }
    }

    item(key = "protocol_spec_card", contentType = "protocol_spec") {
        BridgeProtocolSpecCard()
    }
}
