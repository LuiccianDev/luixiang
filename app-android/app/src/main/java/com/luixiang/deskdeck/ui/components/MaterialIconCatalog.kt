package com.luixiang.deskdeck.ui.components

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Apps
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Bookmark
import androidx.compose.material.icons.rounded.BugReport
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.CameraAlt
import androidx.compose.material.icons.rounded.Cast
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.ContentCut
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.DesktopWindows
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.Forum
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Headphones
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Lightbulb
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MicOff
import androidx.compose.material.icons.rounded.Monitor
import androidx.compose.material.icons.rounded.MonitorHeart
import androidx.compose.material.icons.rounded.Mouse
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Podcasts
import androidx.compose.material.icons.rounded.PowerSettingsNew
import androidx.compose.material.icons.rounded.RadioButtonChecked
import androidx.compose.material.icons.rounded.RestartAlt
import androidx.compose.material.icons.rounded.RocketLaunch
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.ScreenshotMonitor
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.SportsEsports
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material.icons.rounded.Work
import androidx.compose.ui.graphics.vector.ImageVector

enum class MaterialIconCategory {
    ALL,
    APPS_DEV,
    AUDIO_MEDIA,
    SYSTEM_POWER,
    STUDIO_COMMS,
    PRODUCTIVITY
}

data class MaterialIconEntry(
    val key: String,
    val label: String,
    val category: MaterialIconCategory,
    val icon: ImageVector,
    val keywords: List<String> = emptyList()
)

/**
 * Searchable, categorized catalog of Material Rounded icons for DeskDeck control cards.
 * Supports direct key lookup (preserving all legacy keys) and live keyword/category filtering.
 */
object MaterialIconCatalog {

    val entries: List<MaterialIconEntry> = listOf(
        // Apps & Dev
        MaterialIconEntry("terminal", "Terminal", MaterialIconCategory.APPS_DEV, Icons.Rounded.Terminal, listOf("shell", "cli", "bash", "cmd")),
        MaterialIconEntry("warp", "Warp", MaterialIconCategory.APPS_DEV, Icons.Rounded.Terminal, listOf("warp", "terminal", "shell", "ai", "cli")),
        MaterialIconEntry("antigravity", "Antigravity", MaterialIconCategory.APPS_DEV, Icons.Rounded.AutoAwesome, listOf("antigravity", "ai", "agent", "ide", "google")),
        MaterialIconEntry("code", "Code IDE", MaterialIconCategory.APPS_DEV, Icons.Rounded.Code, listOf("vscode", "dev", "git", "editor")),
        MaterialIconEntry("browser", "Browser", MaterialIconCategory.APPS_DEV, Icons.Rounded.Language, listOf("web", "chrome", "globe", "url")),
        MaterialIconEntry("files", "Files", MaterialIconCategory.APPS_DEV, Icons.Rounded.Folder, listOf("explorer", "folder", "docs")),
        MaterialIconEntry("apps", "Apps", MaterialIconCategory.APPS_DEV, Icons.Rounded.Apps, listOf("launcher", "grid", "programs")),
        MaterialIconEntry("bug", "Debug", MaterialIconCategory.APPS_DEV, Icons.Rounded.BugReport, listOf("test", "issue", "devtools")),
        MaterialIconEntry("rocket", "Deploy", MaterialIconCategory.APPS_DEV, Icons.Rounded.RocketLaunch, listOf("launch", "ship", "build")),
        MaterialIconEntry("game", "Gaming", MaterialIconCategory.APPS_DEV, Icons.Rounded.SportsEsports, listOf("steam", "controller", "play")),
        MaterialIconEntry("cloud", "Cloud", MaterialIconCategory.APPS_DEV, Icons.Rounded.Cloud, listOf("sync", "server", "webhook")),

        // Audio & Media
        MaterialIconEntry("spotify", "Headphones", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.Headphones, listOf("spotify", "audio", "listen")),
        MaterialIconEntry("music", "Music", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.MusicNote, listOf("track", "song", "player")),
        MaterialIconEntry("volume", "Volume Up", MaterialIconCategory.AUDIO_MEDIA, Icons.AutoMirrored.Rounded.VolumeUp, listOf("sound", "speaker", "audio")),
        MaterialIconEntry("mute", "Mute Audio", MaterialIconCategory.AUDIO_MEDIA, Icons.AutoMirrored.Rounded.VolumeOff, listOf("silence", "volume_off", "quiet")),
        MaterialIconEntry("play", "Play Media", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.PlayArrow, listOf("pause", "resume", "media")),
        MaterialIconEntry("next", "Next Track", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.SkipNext, listOf("skip", "forward", "media")),
        MaterialIconEntry("equalizer", "Mixer", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.GraphicEq, listOf("eq", "levels", "audio")),
        MaterialIconEntry("tune", "Controls", MaterialIconCategory.AUDIO_MEDIA, Icons.Rounded.Tune, listOf("sliders", "adjust", "mixer")),

        // System & Power
        MaterialIconEntry("lock", "Lock PC", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Lock, listOf("security", "win+l", "screen")),
        MaterialIconEntry("monitor", "Monitor", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Monitor, listOf("display", "screen_off", "brightness")),
        MaterialIconEntry("moon", "Sleep", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Bedtime, listOf("suspend", "night", "dark")),
        MaterialIconEntry("restart", "Restart", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.RestartAlt, listOf("reboot", "reset", "refresh")),
        MaterialIconEntry("power", "Power", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.PowerSettingsNew, listOf("shutdown", "off")),
        MaterialIconEntry("task_mgr", "Task Manager", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.MonitorHeart, listOf("processes", "activity", "cpu")),
        MaterialIconEntry("cpu", "Memory & CPU", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Memory, listOf("ram", "hardware", "chip")),
        MaterialIconEntry("speed", "Performance", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Speed, listOf("boost", "gauge", "fps")),
        MaterialIconEntry("settings", "Settings", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Settings, listOf("config", "preferences")),
        MaterialIconEntry("desktop", "Desktop", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.DesktopWindows, listOf("pc", "windows", "host")),
        MaterialIconEntry("wifi", "Network", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Wifi, listOf("lan", "internet", "bridge")),
        MaterialIconEntry("keyboard", "Hotkey", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Keyboard, listOf("shortcut", "macro", "keys")),
        MaterialIconEntry("mouse", "Pointer", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Mouse, listOf("cursor", "dpi")),
        MaterialIconEntry("sun", "Brightness", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.WbSunny, listOf("light", "display", "day")),
        MaterialIconEntry("bolt", "Quick Action", MaterialIconCategory.SYSTEM_POWER, Icons.Rounded.Bolt, listOf("instant", "trigger", "macro")),

        // Studio & Comms
        MaterialIconEntry("mic", "Mic Live", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Mic, listOf("microphone", "voice", "record")),
        MaterialIconEntry("mic_off", "Mic Muted", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.MicOff, listOf("mute", "silence", "voice")),
        MaterialIconEntry("video", "OBS / Camera", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Videocam, listOf("obs", "stream", "webcam")),
        MaterialIconEntry("record", "Record", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.RadioButtonChecked, listOf("capture", "obs", "rec")),
        MaterialIconEntry("podcast", "Stream", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Podcasts, listOf("broadcast", "live", "onair")),
        MaterialIconEntry("discord", "Chat / Discord", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Forum, listOf("comms", "slack", "teams")),
        MaterialIconEntry("whatsapp", "WhatsApp", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Forum, listOf("whatsapp", "chat", "message", "comms")),
        MaterialIconEntry("camera", "Snapshot", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.CameraAlt, listOf("photo", "capture")),
        MaterialIconEntry("screenshot", "Screenshot", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.ScreenshotMonitor, listOf("snip", "screen")),
        MaterialIconEntry("cast", "Cast", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Cast, listOf("mirror", "present", "share")),
        MaterialIconEntry("light", "Studio Light", MaterialIconCategory.STUDIO_COMMS, Icons.Rounded.Lightbulb, listOf("keylight", "lamp", "scene")),

        // Productivity
        MaterialIconEntry("snip", "Snip Tool", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.ContentCut, listOf("clip", "cut", "screenshot")),
        MaterialIconEntry("work", "Work Mode", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Work, listOf("office", "focus", "profile")),
        MaterialIconEntry("calendar", "Calendar", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.CalendarMonth, listOf("schedule", "meeting", "agenda")),
        MaterialIconEntry("timer", "Timer", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Timer, listOf("pomodoro", "countdown")),
        MaterialIconEntry("clock", "Clock", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Schedule, listOf("time", "alarm")),
        MaterialIconEntry("alarm", "Reminder", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Alarm, listOf("alert", "bell")),
        MaterialIconEntry("notify", "Notifications", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Notifications, listOf("dnd", "alert")),
        MaterialIconEntry("bookmark", "Bookmark", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Bookmark, listOf("save", "link")),
        MaterialIconEntry("check", "Complete", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.CheckCircle, listOf("done", "task")),
        MaterialIconEntry("spark", "Automate", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.AutoAwesome, listOf("magic", "rule", "workflow")),
        MaterialIconEntry("home", "Home", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Home, listOf("start", "dashboard")),
        MaterialIconEntry("eye", "Privacy", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Visibility, listOf("hide", "peek", "focus")),
        MaterialIconEntry("clipboard", "Clipboard", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Bookmark, listOf("clipboard", "paste", "history")),
        MaterialIconEntry("water", "Water", MaterialIconCategory.PRODUCTIVITY, Icons.Rounded.Schedule, listOf("water", "hydration", "reminder"))
    )

    private val aliasMap: Map<String, ImageVector> = buildMap {
        this@MaterialIconCatalog.entries.forEach { put(it.key, it.icon) }
        // Legacy key aliases preserved for 100% compatibility
        put("globe", Icons.Rounded.Language)
        put("folder", Icons.Rounded.Folder)
        put("headphones", Icons.Rounded.Headphones)
        put("pause", Icons.Rounded.Pause)
        put("volume_off", Icons.AutoMirrored.Rounded.VolumeOff)
        put("screen_off", Icons.Rounded.DarkMode)
    }

    fun iconForKey(key: String): ImageVector =
        aliasMap[key.trim().lowercase()] ?: Icons.Rounded.Terminal

    fun filter(
        query: String,
        category: MaterialIconCategory = MaterialIconCategory.ALL,
        localizedLabelProvider: ((MaterialIconEntry) -> String)? = null
    ): List<MaterialIconEntry> {
        val normalizedQuery = query.trim().lowercase()
        return entries.filter { entry ->
            val matchesCategory = category == MaterialIconCategory.ALL || entry.category == category
            if (!matchesCategory) return@filter false
            if (normalizedQuery.isEmpty()) return@filter true

            val localizedLabel = localizedLabelProvider?.invoke(entry)?.lowercase()
            entry.key.lowercase().contains(normalizedQuery) ||
                entry.label.lowercase().contains(normalizedQuery) ||
                (localizedLabel != null && localizedLabel.contains(normalizedQuery)) ||
                entry.keywords.any { it.contains(normalizedQuery) }
        }
    }
}
