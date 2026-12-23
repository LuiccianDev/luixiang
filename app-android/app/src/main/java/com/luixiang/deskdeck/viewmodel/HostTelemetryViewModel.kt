package com.luixiang.deskdeck.viewmodel

import android.app.Application
import androidx.compose.runtime.Immutable
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.HostMonitorStatus
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.ThresholdAlert
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.service.HostMonitorService
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

@Immutable
data class HostMonitorSettingsState(
    val monitorStatus: HostMonitorStatus = HostMonitorStatus(),
    val thresholds: AlertThresholds = AlertThresholds()
)

@Immutable
data class HostTelemetryUiState(
    val telemetry: SystemTelemetry = SystemTelemetry(),
    val monitorStatus: HostMonitorStatus = HostMonitorStatus(),
    val thresholds: AlertThresholds = AlertThresholds(),
    val recentAlerts: List<ThresholdAlert> = emptyList(),
    val config: BridgeConfig = BridgeConfig()
) {
    val ramUsagePercent: Int
        get() = if (telemetry.ramTotalGb > 0f) {
            ((telemetry.ramUsedGb / telemetry.ramTotalGb) * 100f).toInt().coerceIn(0, 100)
        } else 0

    val isCpuOverThreshold: Boolean
        get() = thresholds.alertsEnabled && telemetry.cpuPercent >= thresholds.cpuThresholdPercent

    val isRamOverThreshold: Boolean
        get() = thresholds.alertsEnabled && ramUsagePercent >= thresholds.ramThresholdPercent

    val highestDiskPercent: Int
        get() = telemetry.disks.maxOfOrNull { it.percent } ?: 0

    val isAnyDiskOverThreshold: Boolean
        get() = thresholds.alertsEnabled && highestDiskPercent >= thresholds.diskThresholdPercent

    val isCpuTempOverThreshold: Boolean
        get() = thresholds.alertsEnabled && telemetry.cpuTempC >= thresholds.cpuTempThresholdC

    val isGpuTempOverThreshold: Boolean
        get() = thresholds.alertsEnabled && telemetry.gpuTempC >= thresholds.gpuTempThresholdC

    val isAnyThermalAlert: Boolean
        get() = isCpuTempOverThreshold || isGpuTempOverThreshold
}

/**
 * Dedicated ViewModel that observes live host PC CPU, RAM, disk, thermal, and process telemetry
 * from [HostTelemetryRepository] and controls [HostMonitorService].
 */
class HostTelemetryViewModel(application: Application) : AndroidViewModel(application) {

    private val prefsRepo = DeskPreferencesRepository.getInstance(application.applicationContext)

    val uiState: StateFlow<HostTelemetryUiState> = combine(
        HostTelemetryRepository.telemetry,
        HostTelemetryRepository.monitorStatus,
        prefsRepo.alertThresholdsFlow,
        HostTelemetryRepository.recentAlerts,
        prefsRepo.bridgeConfigFlow
    ) { telemetry, status, thresholds, alerts, config ->
        HostTelemetryUiState(
            telemetry = telemetry,
            monitorStatus = status,
            thresholds = thresholds,
            recentAlerts = alerts,
            config = config
        )
    }.stateIn(
        scope = viewModelScope,
        started = SharingStarted.WhileSubscribed(5_000L),
        initialValue = HostTelemetryUiState()
    )

    val settingsState: StateFlow<HostMonitorSettingsState> = combine(
        HostTelemetryRepository.monitorStatus,
        prefsRepo.alertThresholdsFlow
    ) { status, thresholds ->
        HostMonitorSettingsState(
            // Exclude volatile per-second timestamp and latency so 1s WS/HTTP ticks
            // never recompose DeskDeckApp root or BridgeSettingsDialog.
            monitorStatus = status.copy(
                latencyMs = null,
                lastUpdatedMs = 0L
            ),
            thresholds = thresholds
        )
    }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = HostMonitorSettingsState()
        )

    fun startMonitoring() {
        HostMonitorService.start(getApplication())
    }

    fun stopMonitoring() {
        HostMonitorService.stop(getApplication())
    }

    fun refreshNow() {
        HostMonitorService.refreshNow(getApplication())
    }

    fun updateThresholds(thresholds: AlertThresholds) {
        viewModelScope.launch {
            prefsRepo.saveAlertThresholds(
                thresholds.copy(
                    cpuThresholdPercent = thresholds.cpuThresholdPercent.coerceIn(10, 99),
                    ramThresholdPercent = thresholds.ramThresholdPercent.coerceIn(10, 99),
                    diskThresholdPercent = thresholds.diskThresholdPercent.coerceIn(10, 99),
                    cpuTempThresholdC = thresholds.cpuTempThresholdC.coerceIn(50, 100),
                    gpuTempThresholdC = thresholds.gpuTempThresholdC.coerceIn(50, 100),
                    refreshIntervalMs = thresholds.refreshIntervalMs.coerceAtLeast(1000L)
                )
            )
        }
    }

    fun dismissAlert(alertId: String) {
        HostTelemetryRepository.dismissAlert(alertId)
    }
}
