package com.example.ui.modals

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.data.model.AlertThresholds
import com.example.data.model.AppLanguage
import com.example.data.model.AppThemeMode
import com.example.data.model.DeskPageId
import com.example.ui.subtitleRes
import com.example.ui.titleRes
import com.example.ui.theme.AccentAmber
import com.example.ui.theme.AccentOrange
import com.example.ui.theme.AccentViolet
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskSurfacePill
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledOnActiveLime
import com.example.viewmodel.BridgeSettingsUiState
import com.example.viewmodel.HostMonitorSettingsState

internal fun LazyListScope.bridgeDeckDisplayTabItems(
    bridgeState: BridgeSettingsUiState,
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
    cityName: String,
    onCityNameChange: (String) -> Unit,
    keepScreenOn: Boolean,
    onKeepScreenOnChange: (Boolean) -> Unit,
    landscapeLock: Boolean,
    onLandscapeLockChange: (Boolean) -> Unit,
    enabledPages: List<String>,
    onEnabledPagesChange: (List<String>) -> Unit,
    onToggleMonitorService: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    onAddMacroClick: () -> Unit,
    onResetMacros: () -> Unit,
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetAppLanguage: (AppLanguage) -> Unit,
    onSetAmbientMotionEnabled: (Boolean) -> Unit,
    onSetShowBottomQuickControls: (Boolean) -> Unit,
    controlHeight: Dp
) {
    item(key = "theme_appearance", contentType = "preferences_header") {
        ThemeAppearanceSection(
            themeMode = bridgeState.config.themeMode,
            language = bridgeState.config.language,
            ambientMotionEnabled = bridgeState.config.ambientMotionEnabled,
            showBottomQuickControls = bridgeState.config.showBottomQuickControls,
            onSetThemeMode = onSetThemeMode,
            onSetAppLanguage = onSetAppLanguage,
            onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
            onSetShowBottomQuickControls = onSetShowBottomQuickControls
        )
    }

    item(key = "monitor_service_toggle", contentType = "setting_toggle") {
        SettingToggleRow(
            title = stringResource(R.string.deck_monitor_service_title),
            subtitle = "${hostSettings.monitorStatus.transportMode.badge} · ${hostSettings.monitorStatus.statusDetail}",
            checked = hostSettings.monitorStatus.isServiceRunning,
            onCheckedChange = { onToggleMonitorService() }
        )
    }

    item(key = "alerts_toggle", contentType = "setting_toggle") {
        SettingToggleRow(
            title = stringResource(R.string.deck_alerts_title),
            subtitle = stringResource(R.string.deck_alerts_subtitle),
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
    }

    if (alertsEnabled) {
        item(key = "alerts_sliders", contentType = "alerts_sliders") {
            Surface(
                color = DeskSurfaceElevated,
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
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

    item(key = "display_controls", contentType = "display_controls") {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            DeskTextField(
                value = cityName,
                onValueChange = onCityNameChange,
                label = stringResource(R.string.deck_weather_city_label),
                modifier = Modifier.fillMaxWidth()
            )

            SettingToggleRow(
                title = stringResource(R.string.deck_keep_screen_on_title),
                subtitle = stringResource(R.string.deck_keep_screen_on_subtitle),
                checked = keepScreenOn,
                onCheckedChange = onKeepScreenOnChange
            )
            SettingToggleRow(
                title = stringResource(R.string.deck_landscape_lock_title),
                subtitle = stringResource(R.string.deck_landscape_lock_subtitle),
                checked = landscapeLock,
                onCheckedChange = onLandscapeLockChange
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                FilledTonalButton(
                    onClick = onAddMacroClick,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = AccentViolet.copy(alpha = 0.16f),
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                ) {
                    Icon(Icons.Rounded.Add, contentDescription = null, tint = AccentViolet, modifier = Modifier.size(15.dp))
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.deck_new_macro_btn),
                        color = DeskTextPrimary,
                        fontSize = 12.sp,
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
                    Icon(Icons.Rounded.Refresh, contentDescription = null, tint = DeskTextSecondary, modifier = Modifier.size(15.dp))
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.deck_reset_keys_btn),
                        color = DeskTextSecondary,
                        fontSize = 12.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }

            Text(
                text = stringResource(R.string.deck_visible_pages_header),
                style = MaterialTheme.typography.labelMedium,
                color = DeskTextSecondary
            )
        }
    }

    items(
        items = DeskPageId.entries,
        key = { page -> "page_toggle_${page.name}" },
        contentType = { "page_toggle" }
    ) { page ->
        val isOn = enabledPages.contains(page.name)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(12.dp))
                .background(DeskSurfaceElevated)
                .clickable {
                    val updated = if (isOn && enabledPages.size > 1) {
                        enabledPages - page.name
                    } else if (!isOn) {
                        enabledPages + page.name
                    } else enabledPages
                    onEnabledPagesChange(updated)
                }
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                Text(stringResource(page.titleRes()), style = MaterialTheme.typography.bodyLarge, color = DeskTextPrimary)
                Text(stringResource(page.subtitleRes()), style = MaterialTheme.typography.bodyMedium, color = DeskTextSecondary)
            }
            Switch(
                checked = isOn,
                onCheckedChange = { checked ->
                    val updated = if (!checked && enabledPages.size > 1) {
                        enabledPages - page.name
                    } else if (checked && !isOn) {
                        enabledPages + page.name
                    } else enabledPages
                    onEnabledPagesChange(updated)
                },
                colors = SwitchDefaults.colors(
                    checkedTrackColor = OledActiveLime,
                    checkedThumbColor = OledOnActiveLime
                )
            )
        }
    }
}
