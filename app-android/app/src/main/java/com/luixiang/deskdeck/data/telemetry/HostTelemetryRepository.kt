package com.luixiang.deskdeck.data.telemetry

import com.luixiang.deskdeck.data.model.DiskUsage
import com.luixiang.deskdeck.data.model.HostMonitorStatus
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.data.model.ThresholdAlert
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import org.json.JSONObject

data class TelemetrySamplePayload(
    val cpuPercent: Int? = null,
    val cpuTempC: Int? = null,
    val cpuModel: String? = null,
    val gpuPercent: Int? = null,
    val gpuTempC: Int? = null,
    val gpuPowerW: Int? = null,
    val gpuModel: String? = null,
    val ramUsedGb: Float? = null,
    val ramTotalGb: Float? = null,
    val vramUsedGb: Float? = null,
    val vramTotalGb: Float? = null,
    val netDownKbps: Float? = null,
    val netUpKbps: Float? = null,
    val pingMs: Int? = null,
    val packetLossPercent: Int? = null,
    val uptimeText: String? = null,
    val disks: List<DiskUsage>? = null,
    val processes: List<PcProcessInfo>? = null,
    val hostBatteryPercent: Int? = null,
    val hostBatteryCharging: Boolean? = null
)

/**
 * Shared in-process repository bridging [com.luixiang.deskdeck.service.HostMonitorService]
 * and UI ViewModels ([com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel] & [com.luixiang.deskdeck.viewmodel.DeskViewModel])
 * without Activity/Service binding lifecycle leaks.
 */
object HostTelemetryRepository {

    private const val HISTORY_SIZE = 30

    private val _telemetry = MutableStateFlow(SystemTelemetry())
    val telemetry: StateFlow<SystemTelemetry> = _telemetry.asStateFlow()

    private val _monitorStatus = MutableStateFlow(HostMonitorStatus())
    val monitorStatus: StateFlow<HostMonitorStatus> = _monitorStatus.asStateFlow()

    private val _recentAlerts = MutableStateFlow<List<ThresholdAlert>>(emptyList())
    val recentAlerts: StateFlow<List<ThresholdAlert>> = _recentAlerts.asStateFlow()

    private val _alertEvents = MutableSharedFlow<ThresholdAlert>(
        extraBufferCapacity = 16,
        onBufferOverflow = BufferOverflow.DROP_OLDEST
    )
    val alertEvents: SharedFlow<ThresholdAlert> = _alertEvents.asSharedFlow()

    fun publishSample(sample: TelemetrySamplePayload) {
        _telemetry.update { t ->
            val cpu = (sample.cpuPercent ?: t.cpuPercent).coerceIn(0, 100)
            val gpu = (sample.gpuPercent ?: t.gpuPercent).coerceIn(0, 100)
            val ramTotal = (sample.ramTotalGb ?: t.ramTotalGb).coerceAtLeast(1f)
            val ramUsed = (sample.ramUsedGb ?: t.ramUsedGb).coerceIn(0f, ramTotal)
            val ramPct = (ramUsed / ramTotal) * 100f
            val netDown = (sample.netDownKbps ?: t.netDownKbps).coerceAtLeast(0f)
            val netUp = (sample.netUpKbps ?: t.netUpKbps).coerceAtLeast(0f)
            val ping = (sample.pingMs ?: t.pingMs).coerceAtLeast(0)
            val packetLoss = (sample.packetLossPercent ?: t.packetLossPercent).coerceIn(0, 100)

            t.copy(
                cpuPercent = cpu,
                cpuTempC = sample.cpuTempC ?: t.cpuTempC,
                cpuModel = sample.cpuModel ?: t.cpuModel,
                cpuHistory = appendHistory(t.cpuHistory, cpu.toFloat()),
                gpuPercent = gpu,
                gpuTempC = sample.gpuTempC ?: t.gpuTempC,
                gpuPowerW = sample.gpuPowerW ?: t.gpuPowerW,
                gpuModel = sample.gpuModel ?: t.gpuModel,
                gpuHistory = appendHistory(t.gpuHistory, gpu.toFloat()),
                ramUsedGb = ramUsed,
                ramTotalGb = ramTotal,
                ramHistory = appendHistory(t.ramHistory, ramPct),
                vramUsedGb = sample.vramUsedGb ?: t.vramUsedGb,
                vramTotalGb = sample.vramTotalGb ?: t.vramTotalGb,
                uptimeText = sample.uptimeText ?: t.uptimeText,
                disks = sample.disks?.takeIf { it.isNotEmpty() } ?: t.disks,
                processes = sample.processes ?: t.processes,
                netDownKbps = netDown,
                netUpKbps = netUp,
                pingMs = ping,
                packetLossPercent = packetLoss,
                pingHistory = appendHistory(t.pingHistory, ping.toFloat()),
                netDownHistory = appendHistory(t.netDownHistory, netDown),
                netUpHistory = appendHistory(t.netUpHistory, netUp),
                hostBatteryPercent = sample.hostBatteryPercent ?: t.hostBatteryPercent,
                hostBatteryCharging = sample.hostBatteryCharging ?: t.hostBatteryCharging
            )
        }
    }

    fun removeProcess(pid: Int) {
        _telemetry.update { t ->
            t.copy(processes = t.processes.filterNot { it.pid == pid })
        }
    }

    fun clearPreviewDetails() {
        _telemetry.update { t ->
            t.copy(
                disks = emptyList(),
                processes = emptyList(),
                hostBatteryPercent = null,
                hostBatteryCharging = null
            )
        }
    }

    fun updateStatus(
        isRunning: Boolean,
        transportMode: TelemetryTransportMode,
        latencyMs: Long? = _monitorStatus.value.latencyMs,
        detail: String
    ) {
        _monitorStatus.value = HostMonitorStatus(
            isServiceRunning = isRunning,
            transportMode = transportMode,
            latencyMs = latencyMs,
            lastUpdatedMs = System.currentTimeMillis(),
            statusDetail = detail
        )
    }

    fun emitAlert(alert: ThresholdAlert) {
        _recentAlerts.update { current -> (listOf(alert) + current).take(12) }
        _alertEvents.tryEmit(alert)
    }

    fun dismissAlert(alertId: String) {
        _recentAlerts.update { current -> current.filterNot { it.id == alertId } }
    }

    fun parseMetricsJson(raw: String): TelemetrySamplePayload? {
        return try {
            val root = JSONObject(raw)
            val type = root.optString("type", "")
            if (type.isNotEmpty() && type != "system" && type != "telemetry" && type != "metrics") {
                return null
            }
            val data = root.optJSONObject("data") ?: root
            parseMetricsObject(data)
        } catch (_: Exception) {
            null
        }
    }

    fun parseMetricsObject(data: JSONObject): TelemetrySamplePayload {
        val disksList = data.optJSONArray("disks")?.let { arr ->
            buildList {
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val drive = obj.optString("drive").ifBlank { obj.optString("mount", "Disk ${i + 1}") }
                    val usedGb = obj.optFloatOrNull("usedGb") ?: 0f
                    val totalGb = obj.optFloatOrNull("totalGb") ?: 0f
                    val pct = obj.optIntOrNull("percent")
                        ?: if (totalGb > 0f) ((usedGb / totalGb) * 100f).toInt() else 0
                    add(
                        DiskUsage(
                            drive = drive,
                            percent = pct.coerceIn(0, 100),
                            usedGb = usedGb,
                            totalGb = totalGb
                        )
                    )
                }
            }
        }
        val processesList = data.optJSONArray("processes")?.let { arr ->
            buildList {
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val name = obj.optString("name").ifBlank { continue }
                    val pid = obj.optIntOrNull("pid") ?: (1000 + i)
                    val category = obj.optString("category", "Process").ifBlank { "Process" }
                    val cpu = (obj.optFloatOrNull("cpuPercent") ?: 0f).coerceIn(0f, 100f)
                    val mem = (obj.optIntOrNull("memoryMb") ?: 0).coerceAtLeast(0)
                    add(PcProcessInfo(pid = pid, name = name, category = category, cpuPercent = cpu, memoryMb = mem))
                }
            }
        }
        val batteryObj = data.optJSONObject("battery")

        return TelemetrySamplePayload(
            cpuPercent = data.optIntOrNull("cpuPercent") ?: data.optIntOrNull("cpu"),
            cpuTempC = data.optIntOrNull("cpuTempC"),
            cpuModel = data.optStringOrNull("cpuModel"),
            gpuPercent = data.optIntOrNull("gpuPercent") ?: data.optIntOrNull("gpu"),
            gpuTempC = data.optIntOrNull("gpuTempC"),
            gpuPowerW = data.optIntOrNull("gpuPowerW"),
            gpuModel = data.optStringOrNull("gpuModel"),
            ramUsedGb = data.optFloatOrNull("ramUsedGb"),
            ramTotalGb = data.optFloatOrNull("ramTotalGb"),
            vramUsedGb = data.optFloatOrNull("vramUsedGb"),
            vramTotalGb = data.optFloatOrNull("vramTotalGb"),
            netDownKbps = data.optFloatOrNull("netDownKbps"),
            netUpKbps = data.optFloatOrNull("netUpKbps"),
            pingMs = data.optIntOrNull("pingMs"),
            packetLossPercent = data.optIntOrNull("packetLossPercent") ?: data.optIntOrNull("packetLoss"),
            uptimeText = data.optStringOrNull("uptime"),
            disks = disksList,
            processes = processesList,
            hostBatteryPercent = data.optIntOrNull("batteryPercent") ?: batteryObj?.optIntOrNull("percent"),
            hostBatteryCharging = when {
                data.has("batteryCharging") -> data.optBoolean("batteryCharging")
                batteryObj?.has("isCharging") == true -> batteryObj.optBoolean("isCharging")
                else -> null
            }
        )
    }

    private fun appendHistory(history: List<Float>, nextValue: Float): List<Float> {
        val startIdx = if (history.size >= HISTORY_SIZE) history.size - HISTORY_SIZE + 1 else 0
        val out = ArrayList<Float>((history.size - startIdx) + 1)
        for (i in startIdx until history.size) {
            out.add(history[i])
        }
        out.add(nextValue)
        return out
    }

    private fun JSONObject.optIntOrNull(key: String): Int? =
        if (has(key) && !isNull(key)) optInt(key) else null

    private fun JSONObject.optFloatOrNull(key: String): Float? =
        if (has(key) && !isNull(key)) optDouble(key).toFloat() else null

    private fun JSONObject.optStringOrNull(key: String): String? =
        if (has(key) && !isNull(key)) optString(key).takeIf { it.isNotBlank() } else null
}
