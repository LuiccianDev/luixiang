package com.luixiang.deskdeck.ui.components

import com.luixiang.deskdeck.data.model.AlertThresholds
import kotlin.math.roundToInt

private const val ELEVATED_UTILIZATION_PERCENT = 75
internal const val SPIKE_UTILIZATION_THRESHOLD_PERCENT = 85
internal const val SPIKE_THRESHOLD_PROGRESS = 0.85f

/**
 * Utilization / thermal severity band used to tint telemetry gauges.
 */
enum class GaugeSeverity {
    NORMAL,
    ELEVATED,
    ALERT
}

internal fun computeRamUsagePercent(ramUsedGb: Float, ramTotalGb: Float): Int {
    if (ramTotalGb <= 0f) return 0
    return ((ramUsedGb / ramTotalGb) * 100f).roundToInt().coerceIn(0, 100)
}

internal fun isUtilizationSpike(percent: Int): Boolean =
    percent.coerceIn(0, 100) > SPIKE_UTILIZATION_THRESHOLD_PERCENT

internal fun resolveCpuGaugeSeverity(
    cpuPercent: Int,
    cpuTempC: Int,
    thresholds: AlertThresholds
): GaugeSeverity {
    val pct = cpuPercent.coerceIn(0, 100)
    if (thresholds.alertsEnabled &&
        (pct > SPIKE_UTILIZATION_THRESHOLD_PERCENT ||
            pct >= thresholds.cpuThresholdPercent ||
            cpuTempC >= thresholds.cpuTempThresholdC)
    ) {
        return GaugeSeverity.ALERT
    }
    return if (pct >= ELEVATED_UTILIZATION_PERCENT) GaugeSeverity.ELEVATED else GaugeSeverity.NORMAL
}

internal fun resolveRamGaugeSeverity(
    ramPercent: Int,
    thresholds: AlertThresholds
): GaugeSeverity {
    val pct = ramPercent.coerceIn(0, 100)
    if (thresholds.alertsEnabled &&
        (pct > SPIKE_UTILIZATION_THRESHOLD_PERCENT || pct >= thresholds.ramThresholdPercent)
    ) {
        return GaugeSeverity.ALERT
    }
    return if (pct >= ELEVATED_UTILIZATION_PERCENT) GaugeSeverity.ELEVATED else GaugeSeverity.NORMAL
}

internal fun resolveGpuGaugeSeverity(
    gpuPercent: Int,
    gpuTempC: Int,
    thresholds: AlertThresholds
): GaugeSeverity {
    val pct = gpuPercent.coerceIn(0, 100)
    if (thresholds.alertsEnabled &&
        (pct > SPIKE_UTILIZATION_THRESHOLD_PERCENT || gpuTempC >= thresholds.gpuTempThresholdC)
    ) {
        return GaugeSeverity.ALERT
    }
    return if (pct >= ELEVATED_UTILIZATION_PERCENT) GaugeSeverity.ELEVATED else GaugeSeverity.NORMAL
}
