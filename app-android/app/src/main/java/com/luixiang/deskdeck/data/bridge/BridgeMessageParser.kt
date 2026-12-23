package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

internal data class ParsedBridgeMessage(
    val events: List<BridgeIncomingEvent> = emptyList(),
    val negotiatedProtocolVersion: String? = null,
    val resolvedCapabilities: Set<String>? = null,
    val lastCommandAck: BridgeCommandAck? = null
)

/**
 * Pure JSON parser for incoming Luixiang Desktop Bridge v1.2 WebSocket/REST frames.
 * System telemetry parsing delegates strictly to [HostTelemetryRepository.parseMetricsObject].
 */
internal object BridgeMessageParser {

    fun parse(raw: String, defaultProtocolVersion: String): ParsedBridgeMessage? {
        val root = try {
            JSONObject(raw)
        } catch (_: Exception) {
            return null
        }

        return when (root.optString("type")) {
            "hello_ack" -> parseHelloAck(root, defaultProtocolVersion)
            "session_revoked" -> ParsedBridgeMessage(
                events = listOf(
                    BridgeIncomingEvent.SessionRevoked(
                        reason = root.optString("reason", "device_revoked")
                    )
                )
            )
            "ack" -> parseAck(root)
            "system", "telemetry" -> parseSystemTelemetry(root)
            "audio", "audioMixer" -> parseAudioMixer(root)
            "brightness", "system_brightness" -> parseBrightness(root)
            "power_profile", "system_power_profile" -> parsePowerProfile(root)
            "media" -> parseMedia(root)
            "agent_prompt" -> parseAgentPrompt(root)
            "agent_prompt_resolved" -> parseAgentPromptResolved(root)
            "notes_sync" -> parseNotesSync(root)
            "stay_awake", "stay_awake_state" -> parseStayAwake(root)
            "pomodoro", "pomodoro_state" -> parsePomodoro(root)
            "obs" -> ParsedBridgeMessage(
                events = listOf(
                    BridgeIncomingEvent.OnAirUpdate(
                        isOnAir = root.optBoolean("onAir", false),
                        subtitle = root.optStringOrNull("subtitle")
                    )
                )
            )
            "devops" -> parseDevOps(root)
            "notify", "notification" -> parseNotification(root)
            else -> null
        }
    }

    private fun parseHelloAck(root: JSONObject, defaultProtocolVersion: String): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val serverName = data.optStringOrNull("serverName") ?: data.optStringOrNull("pcName")
        val serverVersion = data.optStringOrNull("version")
        val protocolVersion = data.optStringOrNull("protocolVersion") ?: defaultProtocolVersion
        val bindMode = data.optStringOrNull("bindMode")
        val notchStyle = data.optStringOrNull("notchStyle")
        val deviceId = data.optStringOrNull("deviceId")
        val deviceToken = data.optStringOrNull("deviceToken")
        val hasExplicitCapabilities = data.has("enabledCapabilities") && !data.isNull("enabledCapabilities")
        val capabilities = data.optJSONArray("enabledCapabilities")?.toStringList().orEmpty()
        val resolvedCapabilities = when {
            protocolVersion == "1.1" -> emptySet()
            hasExplicitCapabilities -> capabilities.toSet()
            else -> BridgeCapabilities.allV12.toSet()
        }

        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.HelloAck(
                    serverName = serverName,
                    serverVersion = serverVersion,
                    protocolVersion = protocolVersion,
                    bindMode = bindMode,
                    notchStyle = notchStyle,
                    enabledCapabilities = resolvedCapabilities.toList(),
                    deviceId = deviceId,
                    deviceToken = deviceToken
                )
            ),
            negotiatedProtocolVersion = protocolVersion,
            resolvedCapabilities = resolvedCapabilities
        )
    }

    private fun parseAck(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val ack = BridgeCommandAck(
            requestId = data.optString("requestId", ""),
            commandType = data.optString("commandType", data.optString("command", "command")),
            ok = data.optBoolean("ok", true),
            message = data.optString("message", if (data.optBoolean("ok", true)) "OK" else "Rejected"),
            timestampMs = if (data.has("timestampMs") && !data.isNull("timestampMs")) {
                data.optLong("timestampMs", System.currentTimeMillis())
            } else {
                System.currentTimeMillis()
            }
        )
        return ParsedBridgeMessage(
            events = listOf(BridgeIncomingEvent.CommandAck(ack)),
            lastCommandAck = ack
        )
    }

    private fun parseSystemTelemetry(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val sample = HostTelemetryRepository.parseMetricsObject(data)
        val events = buildList {
            add(
                BridgeIncomingEvent.SystemUpdate(
                    cpuPercent = sample.cpuPercent,
                    cpuTempC = sample.cpuTempC,
                    cpuModel = sample.cpuModel,
                    gpuPercent = sample.gpuPercent,
                    gpuTempC = sample.gpuTempC,
                    gpuPowerW = sample.gpuPowerW,
                    gpuModel = sample.gpuModel,
                    ramUsedGb = sample.ramUsedGb,
                    ramTotalGb = sample.ramTotalGb,
                    vramUsedGb = sample.vramUsedGb,
                    vramTotalGb = sample.vramTotalGb,
                    netDownKbps = sample.netDownKbps,
                    netUpKbps = sample.netUpKbps,
                    pingMs = sample.pingMs,
                    uptimeText = sample.uptimeText,
                    disks = sample.disks,
                    processes = sample.processes,
                    hostBatteryPercent = sample.hostBatteryPercent,
                    hostBatteryCharging = sample.hostBatteryCharging,
                    packetLossPercent = sample.packetLossPercent
                )
            )
            data.optIntOrNull("brightnessPercent")?.let { pct ->
                add(BridgeIncomingEvent.BrightnessUpdate(pct.coerceIn(10, 100)))
            }
            PowerProfilePreset.fromWire(data.optStringOrNull("powerProfile"))?.let { preset ->
                add(BridgeIncomingEvent.PowerProfileUpdate(preset))
            }
        }
        return ParsedBridgeMessage(events = events)
    }

    private fun parseAudioMixer(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val channels = data.optJSONArray("channels")?.let { arr ->
            buildList {
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val id = obj.optString("id").ifBlank { continue }
                    val name = obj.optString("appName")
                        .ifBlank { obj.optString("name") }
                        .ifBlank { id }
                    val muted = when {
                        obj.has("isMuted") -> obj.optBoolean("isMuted", false)
                        obj.has("muted") -> obj.optBoolean("muted", false)
                        else -> false
                    }
                    add(
                        AppAudioChannel(
                            id = id,
                            appName = name,
                            iconKey = obj.optString("iconKey", "music").ifBlank { "music" },
                            volumePercent = (obj.optIntOrNull("volume") ?: 50).coerceIn(0, 100),
                            isMuted = muted
                        )
                    )
                }
            }
        }
        val micMuted = when {
            data.has("isMicMuted") -> data.optBoolean("isMicMuted")
            data.has("micMuted") -> data.optBoolean("micMuted")
            else -> null
        }
        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.AudioMixerUpdate(
                    micVolumePercent = data.optIntOrNull("micVolume")?.coerceIn(0, 100),
                    isMicMuted = micMuted,
                    channels = channels
                )
            )
        )
    }

    private fun parseBrightness(root: JSONObject): ParsedBridgeMessage? {
        val data = root.optJSONObject("data") ?: root
        val pct = data.optIntOrNull("brightnessPercent") ?: data.optIntOrNull("brightness") ?: return null
        return ParsedBridgeMessage(
            events = listOf(BridgeIncomingEvent.BrightnessUpdate(pct.coerceIn(10, 100)))
        )
    }

    private fun parsePowerProfile(root: JSONObject): ParsedBridgeMessage? {
        val data = root.optJSONObject("data") ?: root
        val rawProfile = data.optStringOrNull("profile")
            ?: data.optStringOrNull("powerProfile")
            ?: root.optStringOrNull("profile")
        val preset = PowerProfilePreset.fromWire(rawProfile) ?: return null
        return ParsedBridgeMessage(events = listOf(BridgeIncomingEvent.PowerProfileUpdate(preset)))
    }

    private fun parseMedia(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val muted = when {
            data.has("isMuted") -> data.optBoolean("isMuted")
            data.has("muted") -> data.optBoolean("muted")
            else -> null
        }
        val lyrics = data.optJSONArray("lyrics")?.toStringList()
        val availableOutputs = data.optJSONArray("availableOutputDevices")?.toStringList()
        val albumArtUrl = if (data.has("albumArtUrl") && !data.isNull("albumArtUrl")) {
            data.optString("albumArtUrl", "")
        } else {
            null
        }
        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.MediaUpdate(
                    source = data.optStringOrNull("source"),
                    title = data.optStringOrNull("title"),
                    artist = data.optStringOrNull("artist"),
                    albumArtUrl = albumArtUrl,
                    positionSec = data.optIntOrNull("positionSec"),
                    durationSec = data.optIntOrNull("durationSec"),
                    isPlaying = if (data.has("isPlaying")) data.optBoolean("isPlaying") else null,
                    volume = data.optIntOrNull("volume"),
                    isMuted = muted,
                    outputDevice = data.optStringOrNull("outputDevice"),
                    availableOutputDevices = availableOutputs,
                    lyrics = lyrics,
                    activeLyricIndex = data.optIntOrNull("activeLyricIndex")
                )
            )
        )
    }

    private fun parseAgentPrompt(root: JSONObject): ParsedBridgeMessage? {
        val data = root.optJSONObject("data") ?: root
        val promptId = data.optStringOrNull("promptId") ?: return null
        val prompt = AgentPromptItem(
            promptId = promptId,
            kind = AgentPromptKind.fromWire(data.optStringOrNull("kind")),
            clientName = data.optString("clientName", "AI Agent").ifBlank { "AI Agent" },
            signerVerified = data.optBoolean("signerVerified", false),
            isScriptRunner = data.optBoolean("isScriptRunner", false),
            title = data.optString("title", "Agent Approval").ifBlank { "Agent Approval" },
            detail = data.optString("detail", ""),
            commandPreview = data.optStringOrNull("commandPreview"),
            choices = data.optJSONArray("choices")?.toStringList().orEmpty(),
            remainingSec = (data.optIntOrNull("remainingSec") ?: 120).coerceIn(0, 600)
        )
        return ParsedBridgeMessage(events = listOf(BridgeIncomingEvent.AgentPromptReceived(prompt)))
    }

    private fun parseAgentPromptResolved(root: JSONObject): ParsedBridgeMessage? {
        val data = root.optJSONObject("data") ?: root
        val promptId = data.optStringOrNull("promptId") ?: return null
        val resolution = data.optString("resolution", "resolved")
        return ParsedBridgeMessage(
            events = listOf(BridgeIncomingEvent.AgentPromptResolved(promptId = promptId, resolution = resolution))
        )
    }

    private fun parseNotesSync(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        val arr = data.optJSONArray("notes") ?: JSONArray()
        val notes = buildList {
            for (i in 0 until arr.length()) {
                val obj = arr.optJSONObject(i) ?: continue
                val noteId = obj.optStringOrNull("noteId") ?: continue
                add(
                    DeskNote(
                        noteId = noteId,
                        title = obj.optString("title", ""),
                        body = obj.optString("body", ""),
                        pinned = obj.optBoolean("pinned", false),
                        updatedAtMs = obj.optLong("updatedAtMs", System.currentTimeMillis())
                    )
                )
            }
        }
        return ParsedBridgeMessage(events = listOf(BridgeIncomingEvent.NotesSynced(notes)))
    }

    private fun parseStayAwake(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.StayAwakeUpdate(
                    enabled = data.optBoolean("enabled", false),
                    durationMinutes = data.optIntOrNull("durationMinutes"),
                    remainingSeconds = data.optIntOrNull("remainingSeconds")
                )
            )
        )
    }

    private fun parsePomodoro(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.PomodoroUpdate(
                    isRunning = if (data.has("isRunning")) data.optBoolean("isRunning") else null,
                    remainingSeconds = data.optIntOrNull("remainingSeconds"),
                    totalSeconds = data.optIntOrNull("totalSeconds"),
                    modeLabel = data.optStringOrNull("modeLabel")
                )
            )
        )
    }

    private fun parseDevOps(root: JSONObject): ParsedBridgeMessage {
        val data = root.optJSONObject("data") ?: root
        return ParsedBridgeMessage(
            events = listOf(
                BridgeIncomingEvent.BuildUpdate(
                    buildStatus = data.optStringOrNull("buildStatus"),
                    buildBranch = data.optStringOrNull("buildBranch"),
                    deployStatus = data.optStringOrNull("deployStatus"),
                    deployEnv = data.optStringOrNull("deployEnv"),
                    roomTempC = data.optFloatOrNull("roomTempC"),
                    progressPercent = data.optIntOrNull("progressPercent")
                )
            )
        )
    }

    private fun parseNotification(root: JSONObject): ParsedBridgeMessage = ParsedBridgeMessage(
        events = listOf(
            BridgeIncomingEvent.NotificationReceived(
                DeskNotification(
                    id = UUID.randomUUID().toString(),
                    title = root.optString("title", "PC Alert"),
                    body = root.optString("body", ""),
                    timestamp = "just now",
                    accentKey = root.optString("accent", "green")
                )
            )
        )
    )

    private fun JSONArray.toStringList(): List<String> = buildList {
        for (i in 0 until length()) {
            val item = optString(i, "").trim()
            if (item.isNotEmpty()) add(item)
        }
    }

    private fun JSONObject.optIntOrNull(key: String): Int? =
        if (has(key) && !isNull(key)) optInt(key) else null

    private fun JSONObject.optFloatOrNull(key: String): Float? =
        if (has(key) && !isNull(key)) optDouble(key).toFloat() else null
}

internal fun JSONObject.optStringOrNull(key: String): String? =
    if (has(key) && !isNull(key)) optString(key).takeIf { it.isNotBlank() } else null
