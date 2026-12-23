package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/**
 * Pure JSON payload builders for outgoing Luixiang Desktop Bridge v1.2 commands.
 */
internal object BridgeCommandPayloads {

    const val CLIENT_NAME = "DeskDeck-Android"

    fun nextRequestId(): String = UUID.randomUUID().toString().replace("-", "").take(12)

    fun baseCommand(type: String): JSONObject = JSONObject()
        .put("type", type)
        .put("requestId", nextRequestId())
        .put("timestampMs", System.currentTimeMillis())

    fun buildHelloHandshake(config: BridgeConfig, protocolVersion: String): JSONObject = JSONObject()
        .put("type", "hello")
        .put("requestId", nextRequestId())
        .put("client", CLIENT_NAME)
        .put("protocolVersion", protocolVersion)
        .put("mode", config.mode.name)
        .put("capabilities", JSONArray(BridgeCapabilities.allV12))
        .apply {
            val deviceId = config.deviceId.trim()
            if (deviceId.isNotEmpty()) {
                put("deviceId", deviceId)
            }
            if (config.mode == com.luixiang.deskdeck.data.model.ConnectionMode.WIFI_LAN) {
                val sessionId = config.pairingSessionId.trim()
                if (sessionId.isNotEmpty()) {
                    put("pairingSessionId", sessionId)
                }
            }
        }

    fun macroAction(macro: MacroButton): JSONObject = baseCommand("action")
        .put("id", macro.id)
        .put("label", macro.label)
        .put("actionType", macro.actionType.name)
        .put("payload", macro.payload)

    fun mediaCommand(command: String, value: Int?): JSONObject = baseCommand("media")
        .put("command", command)
        .apply {
            if (value != null) put("value", value)
        }

    fun obsToggle(onAir: Boolean): JSONObject = baseCommand("obs")
        .put("onAir", onAir)

    fun ruleToggle(ruleId: String, active: Boolean): JSONObject = baseCommand("rule")
        .put("ruleId", ruleId)
        .put("active", active)

    fun masterAudio(volumePercent: Int, isMuted: Boolean): JSONObject = baseCommand("audio")
        .put("target", "master")
        .put("channelId", JSONObject.NULL)
        .put("volume", volumePercent.coerceIn(0, 100))
        .put("isMuted", isMuted)

    fun audioOutputDevice(outputDevice: String): JSONObject = baseCommand("audio")
        .put("target", "output_device")
        .put("outputDevice", outputDevice)

    fun appAudio(channelId: String, volumePercent: Int, isMuted: Boolean): JSONObject = baseCommand("audio")
        .put("target", "app")
        .put("channelId", channelId)
        .put("volume", volumePercent.coerceIn(0, 100))
        .put("isMuted", isMuted)

    fun micAudio(volumePercent: Int, isMuted: Boolean): JSONObject = baseCommand("audio")
        .put("target", "mic")
        .put("volume", volumePercent.coerceIn(0, 100))
        .put("isMuted", isMuted)

    fun brightness(brightnessPercent: Int): JSONObject = baseCommand("system_brightness")
        .put("brightnessPercent", brightnessPercent.coerceIn(10, 100))

    fun power(action: PcPowerAction): JSONObject = baseCommand("system_power")
        .put("action", action.command)

    fun powerProfile(preset: PowerProfilePreset): JSONObject = baseCommand("power_profile")
        .put("profile", preset.wireValue)

    fun killProcess(pid: Int, name: String): JSONObject = baseCommand("process_kill")
        .put("pid", pid)
        .put("name", name)

    fun agentReply(
        promptId: String,
        decision: AgentPromptDecision,
        choiceLabel: String?
    ): JSONObject = baseCommand("agent_reply")
        .put("promptId", promptId)
        .put("decision", decision.wireValue)
        .put("choiceLabel", choiceLabel ?: JSONObject.NULL)

    fun noteUpsert(note: DeskNote, deleted: Boolean): JSONObject = baseCommand("note_upsert")
        .put("noteId", note.noteId)
        .put("title", note.title)
        .put("body", note.body)
        .put("pinned", note.pinned)
        .put("deleted", deleted)

    fun stayAwakeSet(enabled: Boolean, durationMinutes: Int): JSONObject = baseCommand("stay_awake_set")
        .put("enabled", enabled)
        .put("durationMinutes", durationMinutes.coerceIn(15, 240))

    fun pomodoroControl(command: String, durationMinutes: Int): JSONObject = baseCommand("pomodoro_control")
        .put("command", command)
        .put("durationMinutes", durationMinutes.coerceIn(1, 120))

    fun notchControl(action: NotchControlAction, viewId: String?): JSONObject = baseCommand("notch_control")
        .put("action", action.wireValue)
        .apply {
            if (!viewId.isNullOrBlank()) put("viewId", viewId)
        }

    fun shelfPush(kind: String, title: String, content: String): JSONObject = baseCommand("shelf_push")
        .put("kind", kind)
        .put("title", title)
        .put("content", content)

    fun phoneStatus(batteryPercent: Int, isCharging: Boolean): JSONObject = baseCommand("phone_status")
        .put("batteryPercent", batteryPercent.coerceIn(0, 100))
        .put("isCharging", isCharging)
}
