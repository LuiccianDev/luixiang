package com.luixiang.deskdeck.data.model

import androidx.compose.runtime.Immutable
import com.squareup.moshi.JsonClass

enum class ConnectionMode(val label: String, val badge: String) {
    USB_ADB("USB (ADB Reverse)", "USB"),
    WIFI_LAN("Wi-Fi / Local LAN", "LAN"),
    BLUETOOTH_RFCOMM("Bluetooth (RFCOMM)", "BT")
}

enum class ConnectionStatus {
    CONNECTED,
    CONNECTING,
    PREVIEW,
    ERROR
}

enum class DeskPageId(val title: String, val subtitle: String) {
    HOME("Desk Overview", "Clock, Media & Telemetry"),
    MUSIC("Now Playing", "Artwork, Controls & Live Lyrics"),
    TELEMETRY_DASHBOARD("Live Charts", "Real-Time CPU, RAM & Thermals"),
    DECK_GAUGES("Control Deck", "Profile Macro Pad & Quick Controls"),
    PC_CONTROLS("PC Controls & Audio", "App Mixer, Mic, Display & Power"),
    AGENTS_NOTCH("Agents", "AI Approvals & Sessions"),
    NOTCH_CONTROLS("Notch & Shelf", "Notch Actions & PC Shelf"),
    STAY_AWAKE("Stay Awake", "Keep-Awake Dial & Pomodoro"),
    NOTES("Notes", "Pinned & Synced Quick Notes"),
    PRODUCTIVITY("Toolkit", "Progress, Counter & Timers");

    val isV12Feature: Boolean
        get() = this == AGENTS_NOTCH || this == NOTCH_CONTROLS || this == STAY_AWAKE || this == NOTES
}

object BridgeCapabilities {
    const val SYSTEM_STATS = "system_stats"
    const val MEDIA_LYRICS = "media_lyrics"
    const val AUDIO_MIXER = "audio_mixer"
    const val NOTES_SYNC = "notes_sync"
    const val STAY_AWAKE_POMODORO = "stay_awake_pomodoro"
    const val NOTCH_CONTROLS = "notch_controls"
    const val AGENTS_MIRROR = "agents_mirror"

    val allV12: List<String> = listOf(
        SYSTEM_STATS,
        MEDIA_LYRICS,
        AUDIO_MIXER,
        NOTES_SYNC,
        STAY_AWAKE_POMODORO,
        NOTCH_CONTROLS,
        AGENTS_MIRROR
    )
}

enum class AppSplashStyle {
    EDITORIAL_FULL_BLEED,
    GALLERY_FRAME,
    MINIMAL_TYPOGRAPHY,
    INSTANT
}

enum class AppLanguage(val tag: String) {
    SYSTEM(""),
    ENGLISH("en"),
    SPANISH("es")
}

enum class MacroProfileId(val label: String, val iconKey: String) {
    WORK("Work", "code"),
    GAMING("Gaming", "bolt"),
    STREAMING("Streaming", "video")
}

enum class DeckProfilePreset(val wireValue: String) {
    WORK("work"),
    GAMING("gaming"),
    CUSTOM("custom")
}

@Immutable
@JsonClass(generateAdapter = true)
data class CustomDeckProfile(
    val id: String,
    val name: String,
    val preset: DeckProfilePreset = DeckProfilePreset.CUSTOM,
    val iconKey: String = "spark",
    val macros: List<MacroButton> = emptyList()
)

enum class PowerProfilePreset(val label: String, val wireValue: String) {
    GAMING("Gaming", "gaming"),
    SILENT("Silent", "silent"),
    PERFORMANCE("Performance", "performance");

    companion object {
        fun fromWire(raw: String?): PowerProfilePreset? {
            val normalized = raw?.trim()?.lowercase() ?: return null
            return entries.firstOrNull {
                it.wireValue == normalized || it.name.lowercase() == normalized
            }
        }
    }
}

@Immutable
@JsonClass(generateAdapter = true)
data class BridgeConfig(
    val host: String = "192.168.1.42",
    val port: Int = 8765,
    val mode: ConnectionMode = ConnectionMode.USB_ADB,
    val pcName: String = "LUIXIANG-PC",
    val authToken: String = "",
    val deviceId: String = "",
    val certSha256: String = "",
    val pairingSessionId: String = "",
    val bluetoothDeviceAddress: String = "",
    val bluetoothDeviceName: String = "",
    val autoReconnect: Boolean = true,
    val keepScreenOn: Boolean = true,
    val landscapeLock: Boolean = false,
    val cityName: String = "Tallinn",
    val enabledPages: List<String> = DeskPageId.entries.map { it.name },
    val splashStyle: AppSplashStyle = AppSplashStyle.EDITORIAL_FULL_BLEED,
    val language: AppLanguage = AppLanguage.SYSTEM,
    val ambientMotionEnabled: Boolean = true,
    val showBottomQuickControls: Boolean = true,
    val pagesSchemaVersion: Int = 1
) {
    val effectiveHost: String
        get() = if (mode == ConnectionMode.USB_ADB) "127.0.0.1" else host.trim().ifEmpty { "127.0.0.1" }

    val httpBaseUrl: String
        get() = if (mode == ConnectionMode.WIFI_LAN) {
            "https://$effectiveHost:$port"
        } else {
            "http://$effectiveHost:$port"
        }

    val wsUrl: String
        get() = if (mode == ConnectionMode.WIFI_LAN) {
            "wss://$effectiveHost:$port/ws"
        } else {
            "ws://$effectiveHost:$port/ws"
        }
}

enum class MacroActionType(val label: String) {
    APP_LAUNCH("Launch App"),
    HOTKEY("Keyboard Shortcut"),
    SYSTEM("System Command"),
    MEDIA("Media Control"),
    OBS("OBS Studio"),
    WEBHOOK("HTTP Webhook")
}

enum class MacroAccent(val label: String) {
    SLATE("Slate"),
    BLUE("Blue"),
    SKY("Sky"),
    AMBER("Amber"),
    GREEN("Green"),
    VIOLET("Violet"),
    TEAL("Teal"),
    EMERALD("Emerald"),
    ORANGE("Orange"),
    INDIGO("Indigo"),
    CRIMSON("Crimson"),
    CHARCOAL("Charcoal")
}

@Immutable
@JsonClass(generateAdapter = true)
data class MacroButton(
    val id: String,
    val label: String,
    val iconKey: String,
    val accent: MacroAccent,
    val actionType: MacroActionType,
    val payload: String,
    val customImageUri: String? = null
)

@Immutable
@JsonClass(generateAdapter = true)
data class MacroProfileDeck(
    val profileId: MacroProfileId,
    val macros: List<MacroButton>
)

@Immutable
data class AppAudioChannel(
    val id: String,
    val appName: String,
    val iconKey: String,
    val volumePercent: Int,
    val isMuted: Boolean = false
)

@Immutable
data class PcAudioMixerState(
    val micVolumePercent: Int = 78,
    val isMicMuted: Boolean = false,
    val channels: List<AppAudioChannel> = DefaultDeskData.defaultAudioChannels
)

enum class PcPowerAction(
    val command: String,
    val label: String,
    val subtitle: String,
    val requiresConfirmation: Boolean
) {
    LOCK("lock", "Lock PC", "Instant lock", false),
    DISPLAY_OFF("display_off", "Display Off", "Sleep screen", false),
    SLEEP("sleep", "Sleep", "Suspend PC", true),
    RESTART("restart", "Restart", "Reboot host", true)
}

@Immutable
data class PcQuickControlState(
    val brightnessPercent: Int = 75
)

@Immutable
data class PcProcessInfo(
    val pid: Int,
    val name: String,
    val category: String = "App",
    val cpuPercent: Float,
    val memoryMb: Int
)

enum class ProcessSortMode(val label: String) {
    CPU("CPU"),
    RAM("RAM")
}

@Immutable
@JsonClass(generateAdapter = true)
data class DeskTask(
    val id: String,
    val title: String,
    val tag: String = "",
    val isDone: Boolean = false,
    val accentKey: String = "none"
)

@Immutable
@JsonClass(generateAdapter = true)
data class AutomationRule(
    val id: String,
    val name: String,
    val iconKey: String,
    val isActive: Boolean
)

@Immutable
data class DiskUsage(
    val drive: String,
    val percent: Int,
    val usedGb: Float = 0f,
    val totalGb: Float = 0f
)

enum class TelemetryTransportMode(val badge: String) {
    WEBSOCKET("WS LIVE"),
    HTTP_POLL("HTTP 1s"),
    PREVIEW("PREVIEW 1s"),
    STOPPED("STOPPED")
}

@Immutable
@JsonClass(generateAdapter = true)
data class AlertThresholds(
    val alertsEnabled: Boolean = true,
    val cpuThresholdPercent: Int = 85,
    val ramThresholdPercent: Int = 85,
    val diskThresholdPercent: Int = 90,
    val cpuTempThresholdC: Int = 82,
    val gpuTempThresholdC: Int = 80,
    val refreshIntervalMs: Long = 1000L
)

enum class AlertMetricType(val label: String) {
    CPU("CPU"),
    RAM("RAM"),
    DISK("Disk"),
    CPU_TEMP("CPU Temp"),
    GPU_TEMP("GPU Temp")
}

@Immutable
data class ThresholdAlert(
    val id: String,
    val metricType: AlertMetricType,
    val title: String,
    val message: String,
    val currentPercent: Int,
    val thresholdPercent: Int,
    val unit: String = "%",
    val timestampMs: Long = System.currentTimeMillis()
)

@Immutable
data class HostMonitorStatus(
    val isServiceRunning: Boolean = false,
    val transportMode: TelemetryTransportMode = TelemetryTransportMode.STOPPED,
    val latencyMs: Long? = null,
    val lastUpdatedMs: Long = 0L,
    val statusDetail: String = "Background monitor inactive"
)

@Immutable
data class SystemTelemetry(
    val cpuPercent: Int = 28,
    val cpuTempC: Int = 53,
    val cpuModel: String = "AMD Ryzen 9 7950X 16-Core Processor",
    val cpuHistory: List<Float> = listOf(
        18f, 22f, 20f, 26f, 34f, 30f, 38f, 44f, 41f, 36f, 28f, 24f, 26f, 22f,
        29f, 33f, 38f, 43f, 40f, 35f, 30f, 25f, 21f, 24f, 28f, 32f, 28f
    ),
    val gpuPercent: Int = 31,
    val gpuTempC: Int = 61,
    val gpuPowerW: Int = 124,
    val gpuFanPercent: Int = 34,
    val gpuClockMhz: Int = 2520,
    val gpuModel: String = "NVIDIA GeForce RTX 4080",
    val gpuHistory: List<Float> = listOf(
        26f, 30f, 34f, 32f, 28f, 22f, 18f, 16f, 20f, 26f, 33f, 37f, 35f, 29f,
        24f, 18f, 16f, 21f, 28f, 34f, 36f, 32f, 26f, 22f, 25f, 29f, 31f
    ),
    val ramUsedGb: Float = 21.8f,
    val ramTotalGb: Float = 64f,
    val ramHistory: List<Float> = List(27) { 34f + (it % 3) * 0.4f },
    val vramUsedGb: Float = 5.8f,
    val vramTotalGb: Float = 16f,
    val uptimeText: String = "Up 3 d 5 h",
    val disks: List<DiskUsage> = listOf(
        DiskUsage("C:", 61, usedGb = 610f, totalGb = 1000f),
        DiskUsage("D:", 73, usedGb = 1460f, totalGb = 2000f),
        DiskUsage("E:", 8, usedGb = 80f, totalGb = 1000f)
    ),
    val processes: List<PcProcessInfo> = DefaultDeskData.defaultProcesses,
    val netDownKbps: Float = 251f,
    val netUpKbps: Float = 145f,
    val pingMs: Int = 13,
    val packetLossPercent: Int = 0,
    val pingHistory: List<Float> = listOf(
        12f, 14f, 15f, 13f, 11f, 12f, 14f, 16f, 13f, 12f, 15f, 14f, 11f, 12f,
        13f, 17f, 15f, 12f, 11f, 13f, 14f, 12f, 15f, 16f, 14f, 13f, 13f
    ),
    val netDownHistory: List<Float> = listOf(
        180f, 420f, 640f, 480f, 290f, 160f, 110f, 140f, 310f, 520f, 610f, 490f,
        240f, 120f, 95f, 190f, 460f, 590f, 470f, 280f, 150f, 130f, 350f, 580f, 620f, 410f, 251f
    ),
    val netUpHistory: List<Float> = listOf(
        60f, 80f, 95f, 110f, 90f, 75f, 68f, 85f, 115f, 130f, 105f, 80f,
        70f, 76f, 92f, 124f, 140f, 110f, 88f, 76f, 82f, 104f, 132f, 148f, 135f, 120f, 145f
    ),
    val hostBatteryPercent: Int? = 86,
    val hostBatteryCharging: Boolean? = true
)

@Immutable
data class MediaState(
    val source: String = "SPOTIFY",
    val title: String = "Midnight Circuit",
    val artist: String = "Neon Harbor · Low Tide Lights",
    val albumArtUrl: String? = null,
    val positionSec: Int = 171,
    val durationSec: Int = 214,
    val isPlaying: Boolean = true,
    val volume: Int = 42,
    val isMuted: Boolean = false,
    val outputDevice: String = "Windows Studio Speakers",
    val availableOutputDevices: List<String> = DefaultDeskData.defaultOutputDevices,
    val lyrics: List<String> = DefaultDeskData.defaultLyrics,
    val activeLyricIndex: Int = 2
)

@Immutable
data class DevOpsStatus(
    val roomTempC: Float = 22.4f,
    val roomUpdated: String = "just now",
    val buildStatus: String = "passed",
    val buildBranch: String = "main · 2m 48s",
    val buildUpdated: String = "just now",
    val deployStatus: String = "running",
    val deployEnv: String = "production",
    val deployUpdated: String = "6m ago",
    val progressPercent: Int = 88,
    val progressUpdated: String = "just now"
)

@Immutable
data class DeskNotification(
    val id: String,
    val title: String,
    val body: String,
    val timestamp: String,
    val accentKey: String = "green"
)

enum class SessionState {
    WORKING, WAITING, IDLE
}

@Immutable
data class AgentSession(
    val id: String,
    val name: String,
    val providerIcon: String,
    val state: SessionState,
    val elapsedText: String
)

@Immutable
data class PeripheralBattery(
    val id: String,
    val name: String,
    val iconKey: String,
    val percent: Int
)

@Immutable
data class ForecastDay(
    val label: String,
    val iconKey: String,
    val highC: Int,
    val lowC: Int
)

@Immutable
data class WeatherInfo(
    val city: String = "Tallinn",
    val currentTempC: Int = 7,
    val condition: String = "Overcast",
    val highC: Int = 7,
    val lowC: Int = 6,
    val feelsLikeC: Int = 3,
    val aqi: Int = 26,
    val aqiLabel: String = "Fair · European AQI",
    val pm25: Int = 4,
    val pm10: Int = 7,
    val o3: Int = 71,
    val no2: Int = 4,
    val sunrise: String = "07:55",
    val sunset: String = "16:13",
    val dayLength: String = "Day 8 h 18 min · UV 1",
    val sunPhaseLabel: String = "after sunset",
    val moonPhase: String = "Waning crescent · 5%",
    val forecast: List<ForecastDay> = listOf(
        ForecastDay("Today", "cloud", 7, 6),
        ForecastDay("Sun", "cloud", 9, 5),
        ForecastDay("Mon", "rain", 7, 5),
        ForecastDay("Tue", "cloud", 6, 3)
    )
)

@Immutable
data class CalendarEvent(
    val id: String,
    val dayGroup: String,
    val timeLabel: String,
    val title: String,
    val subtitle: String,
    val badgeText: String = "",
    val progressFraction: Float? = null,
    val isNow: Boolean = false,
    val accentKey: String = "blue"
)

@Immutable
data class QuoteItem(
    val text: String,
    val author: String
)

@Immutable
data class DeviceBatteryInfo(
    val percent: Int = 82,
    val isCharging: Boolean = true
)

@Immutable
data class FocusTimerState(
    val totalSeconds: Int = 25 * 60,
    val remainingSeconds: Int = 25 * 60,
    val isRunning: Boolean = false,
    val completedSessions: Int = 0,
    val modeLabel: String = "Focus"
)

@Immutable
data class QuickTimerState(
    val totalSeconds: Int = 0,
    val remainingSeconds: Int = 0,
    val isRunning: Boolean = false
)

@Immutable
data class StopwatchState(
    val elapsedMs: Long = 0L,
    val isRunning: Boolean = false
)

@Immutable
data class PairingQrPayload(
    val v: String,
    val sessionId: String,
    val host: String,
    val port: Int,
    val service: String,
    val certSha256: String,
    val vaultSlot: String,
    val expiresInSec: Int,
    val receivedAtMs: Long = System.currentTimeMillis()
) {
    fun isExpired(nowMs: Long = System.currentTimeMillis()): Boolean {
        if (expiresInSec <= 0) return true
        return nowMs > receivedAtMs + (expiresInSec * 1000L)
    }
}

enum class AgentPromptKind(val wireValue: String) {
    PERMISSION("permission"),
    CHOICE("choice");

    companion object {
        fun fromWire(value: String?): AgentPromptKind =
            entries.firstOrNull { it.wireValue.equals(value, ignoreCase = true) } ?: PERMISSION
    }
}

enum class AgentPromptDecision(val wireValue: String) {
    ALLOW("allow"),
    ALWAYS_ALLOW("always_allow"),
    DENY("deny"),
    CHOICE("choice")
}

@Immutable
data class AgentPromptItem(
    val promptId: String,
    val kind: AgentPromptKind,
    val clientName: String,
    val signerVerified: Boolean,
    val isScriptRunner: Boolean,
    val title: String,
    val detail: String,
    val commandPreview: String? = null,
    val choices: List<String> = emptyList(),
    val remainingSec: Int = 120,
    val isSubmitting: Boolean = false
)

@Immutable
@JsonClass(generateAdapter = true)
data class DeskNote(
    val noteId: String,
    val title: String,
    val body: String,
    val pinned: Boolean = false,
    val updatedAtMs: Long = System.currentTimeMillis()
)

@Immutable
data class StayAwakeState(
    val enabled: Boolean = false,
    val durationMinutes: Int = 60,
    val remainingSeconds: Int = 60 * 60
)

enum class NotchControlAction(val wireValue: String, val label: String) {
    OPEN_VIEW("open_view", "Open View"),
    COLLAPSE("collapse", "Collapse Notch"),
    TOGGLE_SHELL_STYLE("toggle_shell_style", "Toggle Shell Style"),
    START_DICTATION("start_dictation", "Start Dictation"),
    TOGGLE_CLIPBOARD("toggle_clipboard", "Clipboard")
}

enum class NotchViewTarget(val wireId: String, val iconKey: String) {
    HOME("home", "home"),
    MUSIC("music", "music"),
    ASK_AI("ai", "spark"),
    CAMERA("camera", "camera"),
    POMODORO("pomodoro", "timer"),
    TODO("todo", "check"),
    SHELF("shelf", "files"),
    AUDIO("audio", "equalizer"),
    TELEMETRY("telemetry", "cpu"),
    WATER("water", "water")
}

object DefaultDeskData {
    val coreAppLauncherMacros: List<MacroButton> = listOf(
        MacroButton("m_warp", "Warp", "warp", MacroAccent.SLATE, MacroActionType.APP_LAUNCH, "warp"),
        MacroButton("m_antigravity", "Antigravity", "antigravity", MacroAccent.VIOLET, MacroActionType.APP_LAUNCH, "antigravity"),
        MacroButton("m_whatsapp", "WhatsApp", "whatsapp", MacroAccent.GREEN, MacroActionType.APP_LAUNCH, "whatsapp")
    )

    val defaultMacros: List<MacroButton> = listOf(
        MacroButton("m1", "Terminal", "terminal", MacroAccent.SLATE, MacroActionType.APP_LAUNCH, "wt.exe"),
        MacroButton("m_warp", "Warp", "warp", MacroAccent.SLATE, MacroActionType.APP_LAUNCH, "warp"),
        MacroButton("m_antigravity", "Antigravity", "antigravity", MacroAccent.VIOLET, MacroActionType.APP_LAUNCH, "antigravity"),
        MacroButton("m2", "VS Code", "code", MacroAccent.BLUE, MacroActionType.APP_LAUNCH, "code"),
        MacroButton("m3", "Browser", "browser", MacroAccent.SKY, MacroActionType.APP_LAUNCH, "browser"),
        MacroButton("m4", "Files", "files", MacroAccent.AMBER, MacroActionType.APP_LAUNCH, "explorer"),
        MacroButton("m5", "Spotify", "spotify", MacroAccent.GREEN, MacroActionType.APP_LAUNCH, "spotify"),
        MacroButton("m6", "Discord", "discord", MacroAccent.VIOLET, MacroActionType.APP_LAUNCH, "discord"),
        MacroButton("m_whatsapp", "WhatsApp", "whatsapp", MacroAccent.GREEN, MacroActionType.APP_LAUNCH, "whatsapp"),
        MacroButton("m7", "Snip", "snip", MacroAccent.TEAL, MacroActionType.HOTKEY, "WIN+SHIFT+S"),
        MacroButton("m8", "Task Manager", "task_mgr", MacroAccent.EMERALD, MacroActionType.HOTKEY, "CTRL+SHIFT+ESC"),
        MacroButton("m9", "Mute", "mute", MacroAccent.ORANGE, MacroActionType.MEDIA, "toggle_mute"),
        MacroButton("m10", "Screen Off", "screen_off", MacroAccent.INDIGO, MacroActionType.SYSTEM, "display_sleep"),
        MacroButton("m11", "Lock", "lock", MacroAccent.CRIMSON, MacroActionType.SYSTEM, "lock_workstation")
    )

    val customProfileStarterMacros: List<MacroButton> = defaultMacros + listOf(
        MacroButton("m_steam", "Steam", "bolt", MacroAccent.BLUE, MacroActionType.APP_LAUNCH, "steam"),
        MacroButton("m_settings", "Settings", "settings", MacroAccent.CHARCOAL, MacroActionType.SYSTEM, "open_settings")
    )

    val gamingMacros: List<MacroButton> = listOf(
        MacroButton("g1", "Steam", "bolt", MacroAccent.BLUE, MacroActionType.APP_LAUNCH, "steam"),
        MacroButton("g2", "Discord", "discord", MacroAccent.VIOLET, MacroActionType.APP_LAUNCH, "discord"),
        MacroButton("g3", "Save Clip", "video", MacroAccent.ORANGE, MacroActionType.HOTKEY, "ALT+F10"),
        MacroButton("g4", "FPS Overlay", "task_mgr", MacroAccent.EMERALD, MacroActionType.HOTKEY, "ALT+R"),
        MacroButton("g5", "Mic Mute", "mic", MacroAccent.CRIMSON, MacroActionType.HOTKEY, "CTRL+SHIFT+M"),
        MacroButton("g6", "Deafen", "mute", MacroAccent.AMBER, MacroActionType.HOTKEY, "CTRL+SHIFT+D"),
        MacroButton("g7", "Spotify", "spotify", MacroAccent.GREEN, MacroActionType.APP_LAUNCH, "spotify"),
        MacroButton("g8", "Screenshot", "snip", MacroAccent.TEAL, MacroActionType.HOTKEY, "F12"),
        MacroButton("g10", "Performance", "bolt", MacroAccent.INDIGO, MacroActionType.SYSTEM, "power_plan_high"),
        MacroButton("g11", "Screen Off", "screen_off", MacroAccent.SLATE, MacroActionType.SYSTEM, "display_sleep"),
        MacroButton("g12", "Settings", "settings", MacroAccent.CHARCOAL, MacroActionType.SYSTEM, "open_settings")
    )

    val streamingMacros: List<MacroButton> = listOf(
        MacroButton("s1", "Go Live", "video", MacroAccent.CRIMSON, MacroActionType.OBS, "toggle_stream"),
        MacroButton("s2", "Main Scene", "eye", MacroAccent.BLUE, MacroActionType.OBS, "scene:Main"),
        MacroButton("s3", "BRB Scene", "clock", MacroAccent.AMBER, MacroActionType.OBS, "scene:BRB"),
        MacroButton("s4", "Mic Mute", "mic", MacroAccent.ORANGE, MacroActionType.OBS, "toggle_mic"),
        MacroButton("s5", "Cam Toggle", "video", MacroAccent.VIOLET, MacroActionType.OBS, "toggle_cam"),
        MacroButton("s6", "Replay Clip", "bolt", MacroAccent.EMERALD, MacroActionType.OBS, "save_replay"),
        MacroButton("s7", "BGM Track", "music", MacroAccent.GREEN, MacroActionType.MEDIA, "play_pause"),
        MacroButton("s8", "Chat Focus", "discord", MacroAccent.SKY, MacroActionType.APP_LAUNCH, "chat_dock"),
        MacroButton("s9", "Snip", "snip", MacroAccent.TEAL, MacroActionType.HOTKEY, "WIN+SHIFT+S"),
        MacroButton("s10", "Mute All", "mute", MacroAccent.INDIGO, MacroActionType.MEDIA, "toggle_mute"),
        MacroButton("s11", "Lock", "lock", MacroAccent.SLATE, MacroActionType.SYSTEM, "lock_workstation"),
        MacroButton("s12", "Settings", "settings", MacroAccent.CHARCOAL, MacroActionType.SYSTEM, "open_settings")
    )

    val defaultMacrosByProfile: Map<MacroProfileId, List<MacroButton>> = mapOf(
        MacroProfileId.WORK to defaultMacros,
        MacroProfileId.GAMING to gamingMacros,
        MacroProfileId.STREAMING to streamingMacros
    )

    val defaultAudioChannels: List<AppAudioChannel> = listOf(
        AppAudioChannel("spotify", "Spotify", "spotify", 68, false),
        AppAudioChannel("browser", "Browser", "browser", 82, false),
        AppAudioChannel("discord", "Discord", "discord", 74, false),
        AppAudioChannel("games", "Games & System", "bolt", 55, false)
    )

    val defaultProcesses: List<PcProcessInfo> = listOf(
        PcProcessInfo(4182, "Code.exe", "IDE", 11.4f, 1840),
        PcProcessInfo(2904, "chrome.exe", "Browser", 8.6f, 3120),
        PcProcessInfo(6021, "obs64.exe", "Studio", 6.2f, 940),
        PcProcessInfo(5140, "Discord.exe", "Comms", 3.4f, 620),
        PcProcessInfo(7712, "dockerd", "Container", 2.9f, 2480),
        PcProcessInfo(8830, "Spotify.exe", "Media", 1.2f, 390)
    )

    val defaultDevOpsTasks: List<DeskTask> = listOf(
        DeskTask("dt1", "Release 0.6.2", tag = "today", isDone = false, accentKey = "amber"),
        DeskTask("dt2", "Widget editor", tag = "done", isDone = true, accentKey = "green"),
        DeskTask("dt3", "Webhooks", tag = "done", isDone = true, accentKey = "green"),
        DeskTask("dt4", "Water the plants", tag = "", isDone = false, accentKey = "none")
    )

    val defaultTodayTasks: List<DeskTask> = listOf(
        DeskTask("tt1", "Water the plants", isDone = false),
        DeskTask("tt2", "Stretch", isDone = false),
        DeskTask("tt3", "Inbox zero", isDone = false)
    )

    val defaultNotifications: List<DeskNotification> = listOf(
        DeskNotification("n1", "Deploy", "Production is live", "just now", "green"),
        DeskNotification("n2", "Build #143", "main passed in 2m 48s", "just now", "green")
    )

    val defaultSessions: List<AgentSession> = listOf(
        AgentSession("s1", "docs-site", "spark", SessionState.WAITING, "waiting · 2m"),
        AgentSession("s2", "api-gateway", "spark", SessionState.WORKING, "4m"),
        AgentSession("s3", "mobile-app", "ring", SessionState.WORKING, "11m"),
        AgentSession("s4", "infra", "spark", SessionState.WORKING, "1m"),
        AgentSession("s5", "blog-engine", "spark", SessionState.IDLE, "38m"),
        AgentSession("s6", "data-pipeline", "ring", SessionState.IDLE, "1h 14m"),
        AgentSession("s7", "design-system", "spark", SessionState.IDLE, "2h 5m")
    )

    val defaultRules: List<AutomationRule> = listOf(
        AutomationRule("r1", "Music", "music", true),
        AutomationRule("r2", "Claude needs me", "spark", false),
        AutomationRule("r3", "In a meeting", "calendar", false),
        AutomationRule("r4", "Review requested", "eye", false),
        AutomationRule("r5", "Evenings", "clock", false)
    )

    val defaultBatteries: List<PeripheralBattery> = listOf(
        PeripheralBattery("b1", "WH-1000XM5", "headphones", 64),
        PeripheralBattery("b2", "MX Master 3S", "mouse", 85),
        PeripheralBattery("b3", "MX Keys", "keyboard", 18)
    )

    val defaultEvents: List<CalendarEvent> = listOf(
        CalendarEvent("e1", "TODAY", "02:12", "Design review", "02:12–02:57 · Room 4 · then 1:1 with S...", "until 02:57", 0.44f, true, "blue"),
        CalendarEvent("e2", "TODAY", "04:02", "1:1 with Sarah", "Sync on Q4 roadmap", "in 1 h 30 min", null, false, "blue"),
        CalendarEvent("e3", "TODAY", "18:30", "Gym", "Strength session", "", null, false, "green"),
        CalendarEvent("e4", "TOMORROW", "all day", "Release day", "v0.6.2 rollout", "", null, false, "blue"),
        CalendarEvent("e5", "TOMORROW", "09:30", "Sprint planning", "Board review", "", null, false, "blue"),
        CalendarEvent("e6", "TOMORROW", "12:00", "Lunch with Alex", "Downtown bistro", "", null, false, "green"),
        CalendarEvent("e7", "TUE 10 NOV", "10:00", "Dentist", "Routine checkup", "", null, false, "green")
    )

    val defaultQuotes: List<QuoteItem> = listOf(
        QuoteItem("A journey of a thousand miles begins with a single step.", "Laozi"),
        QuoteItem("Simplicity is the ultimate sophistication.", "Leonardo da Vinci"),
        QuoteItem("Focus on being productive instead of busy.", "Tim Ferriss"),
        QuoteItem("Make it work, make it right, make it fast.", "Kent Beck")
    )

    val defaultAgentPrompts: List<AgentPromptItem> = listOf(
        AgentPromptItem(
            promptId = "claude-preview-1",
            kind = AgentPromptKind.PERMISSION,
            clientName = "Claude Code",
            signerVerified = true,
            isScriptRunner = true,
            title = "Terminal command execution",
            detail = "Authorize running the workspace verification check?",
            commandPreview = "cargo check --manifest-path rust-windows/Cargo.toml",
            remainingSec = 120
        ),
        AgentPromptItem(
            promptId = "codex-preview-2",
            kind = AgentPromptKind.CHOICE,
            clientName = "Codex",
            signerVerified = true,
            isScriptRunner = false,
            title = "Weather formatting",
            detail = "Which unit should the forecast use when the PC has no preference?",
            choices = listOf("Celsius", "Fahrenheit", "Follow the region"),
            remainingSec = 95
        )
    )

    val defaultNotes: List<DeskNote> = listOf(
        DeskNote(
            noteId = "n1",
            title = "Launch week",
            body = "Final build on Monday, Android bridge check on Tuesday.",
            pinned = true,
            updatedAtMs = 1765090000000L
        ),
        DeskNote(
            noteId = "n2",
            title = "Bridge checklist",
            body = "Verify adb reverse tcp:8765 tcp:8765 and SHA-256 LAN QR pin.",
            pinned = false,
            updatedAtMs = 1765086400000L
        )
    )

    val defaultOutputDevices: List<String> = listOf(
        "Windows Studio Speakers",
        "WH-1000XM5 (Bluetooth)",
        "Focusrite Scarlett 2i2"
    )

    val defaultLyrics: List<String> = listOf(
        "velvet static in the air",
        "neon harbors hum below",
        "night lotus blooming slow",
        "shadows tracing on the glass",
        "midnight circuit holding steady"
    )
}
