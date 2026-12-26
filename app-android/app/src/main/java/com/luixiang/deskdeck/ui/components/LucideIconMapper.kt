package com.luixiang.deskdeck.ui.components

import androidx.annotation.DrawableRes
import com.composables.icons.lucide.R as LucideR

/**
 * Semantic mapper from DeskDeck control/app keys to thin Lucide vector drawables so
 * every card, audio channel, and toolbar button uses a distinct, crisp iOS-style glyph.
 * Falls back cleanly to `null` when a key has no dedicated Lucide mapping so callers
 * can render [MaterialIconCatalog.iconForKey].
 */
@DrawableRes
fun lucideDrawableForKey(key: String, labelHint: String = ""): Int? {
    val normKey = key.trim().lowercase()
    val normHint = labelHint.trim().lowercase()

    // App-specific audio mixer hints take priority so generic keys never flatten distinct apps.
    when {
        normHint.contains("spotify") || normHint.contains("music") -> return LucideR.drawable.lucide_ic_disc_3
        normHint.contains("whatsapp") -> return LucideR.drawable.lucide_ic_messages_square
        normHint.contains("warp") -> return LucideR.drawable.lucide_ic_square_terminal
        normHint.contains("antigravity") -> return LucideR.drawable.lucide_ic_orbit
        normHint.contains("discord") || normHint.contains("slack") || normHint.contains("teams") || normHint.contains("chat") ->
            return LucideR.drawable.lucide_ic_message_circle
        normHint.contains("chrome") || normHint.contains("edge") || normHint.contains("firefox") || normHint.contains("browser") ->
            return LucideR.drawable.lucide_ic_globe
        normHint.contains("steam") || normHint.contains("game") -> return LucideR.drawable.lucide_ic_gamepad_2
    }

    return when (normKey) {
        "terminal" -> LucideR.drawable.lucide_ic_terminal
        "warp" -> LucideR.drawable.lucide_ic_square_terminal
        "antigravity" -> LucideR.drawable.lucide_ic_orbit
        "whatsapp" -> LucideR.drawable.lucide_ic_messages_square
        "code" -> LucideR.drawable.lucide_ic_code_xml
        "browser", "globe", "web" -> LucideR.drawable.lucide_ic_globe
        "files", "folder" -> LucideR.drawable.lucide_ic_folder
        "apps" -> LucideR.drawable.lucide_ic_layout_grid
        "spotify", "headphones" -> LucideR.drawable.lucide_ic_disc_3
        "music" -> LucideR.drawable.lucide_ic_music
        "volume" -> LucideR.drawable.lucide_ic_volume_2
        "mute", "volume_off" -> LucideR.drawable.lucide_ic_volume_x
        "play" -> LucideR.drawable.lucide_ic_play
        "pause" -> LucideR.drawable.lucide_ic_pause
        "next" -> LucideR.drawable.lucide_ic_skip_forward
        "equalizer" -> LucideR.drawable.lucide_ic_audio_lines
        "tune" -> LucideR.drawable.lucide_ic_sliders_horizontal
        "lock" -> LucideR.drawable.lucide_ic_lock
        "moon", "screen_off" -> LucideR.drawable.lucide_ic_moon
        "cpu" -> LucideR.drawable.lucide_ic_cpu
        "speed" -> LucideR.drawable.lucide_ic_gauge
        "settings" -> LucideR.drawable.lucide_ic_settings
        "wifi" -> LucideR.drawable.lucide_ic_wifi
        "sun" -> LucideR.drawable.lucide_ic_sun
        "bolt" -> LucideR.drawable.lucide_ic_zap
        "mic" -> LucideR.drawable.lucide_ic_mic
        "mic_off" -> LucideR.drawable.lucide_ic_mic_off
        "discord" -> LucideR.drawable.lucide_ic_message_circle
        "game" -> LucideR.drawable.lucide_ic_gamepad_2
        "record", "podcast" -> LucideR.drawable.lucide_ic_radio
        "snip", "screenshot" -> LucideR.drawable.lucide_ic_scissors
        "work" -> LucideR.drawable.lucide_ic_briefcase
        "notify", "alarm" -> LucideR.drawable.lucide_ic_bell
        "spark" -> LucideR.drawable.lucide_ic_sparkles
        "home" -> LucideR.drawable.lucide_ic_house
        "eye" -> LucideR.drawable.lucide_ic_eye
        "camera" -> LucideR.drawable.lucide_ic_camera
        "timer" -> LucideR.drawable.lucide_ic_timer
        "check" -> LucideR.drawable.lucide_ic_list_checks
        "clipboard" -> LucideR.drawable.lucide_ic_clipboard_list
        "water" -> LucideR.drawable.lucide_ic_droplets
        "collapse" -> LucideR.drawable.lucide_ic_minimize_2
        "shell_style" -> LucideR.drawable.lucide_ic_panel_top
        else -> null
    }
}
