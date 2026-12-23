package com.luixiang.deskdeck.data.bridge

import androidx.compose.runtime.Immutable
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.DiskUsage
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import io.ktor.client.plugins.ResponseException
import io.ktor.client.request.HttpRequestBuilder
import io.ktor.client.request.header
import io.ktor.http.HttpHeaders

@Immutable
data class BridgeCommandAck(
    val requestId: String,
    val commandType: String,
    val ok: Boolean,
    val message: String,
    val timestampMs: Long = System.currentTimeMillis()
)

sealed class BridgeIncomingEvent {
    data class HelloAck(
        val serverName: String?,
        val serverVersion: String?,
        val protocolVersion: String?,
        val bindMode: String?,
        val notchStyle: String? = null,
        val enabledCapabilities: List<String> = emptyList(),
        val deviceId: String? = null,
        val deviceToken: String? = null
    ) : BridgeIncomingEvent()

    data class SessionRevoked(val reason: String) : BridgeIncomingEvent()

    data class CommandAck(val ack: BridgeCommandAck) : BridgeIncomingEvent()

    data class SystemUpdate(
        val cpuPercent: Int?,
        val cpuTempC: Int?,
        val cpuModel: String?,
        val gpuPercent: Int?,
        val gpuTempC: Int?,
        val gpuPowerW: Int?,
        val gpuModel: String?,
        val ramUsedGb: Float?,
        val ramTotalGb: Float?,
        val vramUsedGb: Float?,
        val vramTotalGb: Float?,
        val netDownKbps: Float?,
        val netUpKbps: Float?,
        val pingMs: Int?,
        val uptimeText: String?,
        val disks: List<DiskUsage>? = null,
        val processes: List<PcProcessInfo>? = null,
        val hostBatteryPercent: Int? = null,
        val hostBatteryCharging: Boolean? = null,
        val packetLossPercent: Int? = null
    ) : BridgeIncomingEvent()

    data class MediaUpdate(
        val source: String?,
        val title: String?,
        val artist: String?,
        val albumArtUrl: String?,
        val positionSec: Int?,
        val durationSec: Int?,
        val isPlaying: Boolean?,
        val volume: Int?,
        val isMuted: Boolean?,
        val outputDevice: String? = null,
        val availableOutputDevices: List<String>? = null,
        val lyrics: List<String>? = null,
        val activeLyricIndex: Int? = null
    ) : BridgeIncomingEvent()

    data class AudioMixerUpdate(
        val micVolumePercent: Int?,
        val isMicMuted: Boolean?,
        val channels: List<AppAudioChannel>?
    ) : BridgeIncomingEvent()

    data class BrightnessUpdate(val brightnessPercent: Int) : BridgeIncomingEvent()

    data class OnAirUpdate(val isOnAir: Boolean, val subtitle: String?) : BridgeIncomingEvent()

    data class BuildUpdate(
        val buildStatus: String?,
        val buildBranch: String?,
        val deployStatus: String?,
        val deployEnv: String?,
        val roomTempC: Float?,
        val progressPercent: Int?
    ) : BridgeIncomingEvent()

    data class NotificationReceived(val notification: DeskNotification) : BridgeIncomingEvent()

    data class AgentPromptReceived(val prompt: AgentPromptItem) : BridgeIncomingEvent()

    data class AgentPromptResolved(
        val promptId: String,
        val resolution: String
    ) : BridgeIncomingEvent()

    data class NotesSynced(val notes: List<DeskNote>) : BridgeIncomingEvent()

    data class StayAwakeUpdate(
        val enabled: Boolean,
        val durationMinutes: Int?,
        val remainingSeconds: Int?
    ) : BridgeIncomingEvent()

    data class PomodoroUpdate(
        val isRunning: Boolean?,
        val remainingSeconds: Int?,
        val totalSeconds: Int?,
        val modeLabel: String?
    ) : BridgeIncomingEvent()

    data class PowerProfileUpdate(val preset: PowerProfilePreset) : BridgeIncomingEvent()
}

@Immutable
data class BridgeHealthResult(
    val reachable: Boolean,
    val latencyMs: Long,
    val message: String,
    val serverVersion: String? = null,
    val protocolVersion: String? = null
)

/**
 * Abstraction for executing a single WebSocket lifecycle attempt, enabling deterministic
 * reconnection and failure-recovery unit tests without live network sockets.
 */
fun interface BridgeWebSocketConnector {
    suspend fun openAndListen(
        config: BridgeConfig,
        onConnected: suspend (sendText: suspend (String) -> Boolean) -> Unit,
        onTextMessage: (String) -> Unit
    )
}

internal fun HttpRequestBuilder.applyBearerAuth(config: BridgeConfig) {
    headers.remove(HttpHeaders.Origin)
    val trimmed = config.authToken.trim()
    if (trimmed.isNotEmpty()) {
        header(HttpHeaders.Authorization, "Bearer $trimmed")
    }
}

internal fun extractAuthRejectionCode(t: Throwable): Int? {
    if (t is ResponseException) {
        val code = t.response.status.value
        if (code == 401 || code == 403) return code
    }
    val msg = t.message.orEmpty()
    return when {
        msg.contains("401") || msg.contains("Unauthorized", ignoreCase = true) -> 401
        msg.contains("403") || msg.contains("Forbidden", ignoreCase = true) -> 403
        else -> null
    }
}
