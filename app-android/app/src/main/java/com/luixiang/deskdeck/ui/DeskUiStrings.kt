package com.luixiang.deskdeck.ui

import android.content.Context
import androidx.annotation.StringRes
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.NotchViewTarget
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.ui.components.MaterialIconEntry

@StringRes
fun ConnectionMode.labelRes(): Int = when (this) {
    ConnectionMode.USB_ADB -> R.string.connection_mode_usb_adb
    ConnectionMode.WIFI_LAN -> R.string.connection_mode_wifi_lan
    ConnectionMode.BLUETOOTH_RFCOMM -> R.string.connection_mode_bluetooth_rfcomm
}

@StringRes
fun DeskPageId.titleRes(): Int = when (this) {
    DeskPageId.HOME -> R.string.page_home_title
    DeskPageId.MUSIC -> R.string.page_music_title
    DeskPageId.TELEMETRY_DASHBOARD -> R.string.page_telemetry_dashboard_title
    DeskPageId.DECK_GAUGES -> R.string.page_deck_gauges_title
    DeskPageId.PC_CONTROLS -> R.string.page_pc_controls_title
    DeskPageId.AGENTS_NOTCH -> R.string.page_agents_notch_title
    DeskPageId.NOTCH_CONTROLS -> R.string.page_notch_controls_title
    DeskPageId.STAY_AWAKE -> R.string.page_stay_awake_title
    DeskPageId.NOTES -> R.string.page_notes_title
    DeskPageId.PRODUCTIVITY -> R.string.page_productivity_title
}

@StringRes
fun DeskPageId.subtitleRes(): Int = when (this) {
    DeskPageId.HOME -> R.string.page_home_subtitle
    DeskPageId.MUSIC -> R.string.page_music_subtitle
    DeskPageId.TELEMETRY_DASHBOARD -> R.string.page_telemetry_dashboard_subtitle
    DeskPageId.DECK_GAUGES -> R.string.page_deck_gauges_subtitle
    DeskPageId.PC_CONTROLS -> R.string.page_pc_controls_subtitle
    DeskPageId.AGENTS_NOTCH -> R.string.page_agents_notch_subtitle
    DeskPageId.NOTCH_CONTROLS -> R.string.page_notch_controls_subtitle
    DeskPageId.STAY_AWAKE -> R.string.page_stay_awake_subtitle
    DeskPageId.NOTES -> R.string.page_notes_subtitle
    DeskPageId.PRODUCTIVITY -> R.string.page_productivity_subtitle
}

@StringRes
fun AppSplashStyle.labelRes(): Int = when (this) {
    AppSplashStyle.EDITORIAL_FULL_BLEED -> R.string.splash_style_editorial
    AppSplashStyle.GALLERY_FRAME -> R.string.splash_style_gallery
    AppSplashStyle.MINIMAL_TYPOGRAPHY -> R.string.splash_style_minimal
    AppSplashStyle.INSTANT -> R.string.splash_style_instant
}

@StringRes
fun AppLanguage.labelRes(): Int = when (this) {
    AppLanguage.SYSTEM -> R.string.language_system
    AppLanguage.ENGLISH -> R.string.language_english
    AppLanguage.SPANISH -> R.string.language_spanish
}

@StringRes
fun MacroProfileId.labelRes(): Int = when (this) {
    MacroProfileId.WORK -> R.string.macro_profile_work
    MacroProfileId.GAMING -> R.string.macro_profile_gaming
    MacroProfileId.STREAMING -> R.string.macro_profile_streaming
}

@StringRes
fun DeckProfilePreset.labelRes(): Int = when (this) {
    DeckProfilePreset.WORK -> R.string.deck_profile_preset_work
    DeckProfilePreset.GAMING -> R.string.deck_profile_preset_gaming
    DeckProfilePreset.CUSTOM -> R.string.deck_profile_preset_custom
}

@StringRes
fun NotchControlAction.labelRes(): Int = when (this) {
    NotchControlAction.OPEN_VIEW -> R.string.notch_action_open_view
    NotchControlAction.COLLAPSE -> R.string.notch_action_collapse
    NotchControlAction.TOGGLE_SHELL_STYLE -> R.string.notch_action_toggle_shell
    NotchControlAction.START_DICTATION -> R.string.notch_action_start_dictation
    NotchControlAction.TOGGLE_CLIPBOARD -> R.string.notch_action_toggle_clipboard
}

@StringRes
fun NotchViewTarget.labelRes(): Int = when (this) {
    NotchViewTarget.HOME -> R.string.notch_view_home
    NotchViewTarget.MUSIC -> R.string.notch_view_music
    NotchViewTarget.ASK_AI -> R.string.notch_view_ai
    NotchViewTarget.CAMERA -> R.string.notch_view_camera
    NotchViewTarget.POMODORO -> R.string.notch_view_pomodoro
    NotchViewTarget.TODO -> R.string.notch_view_todo
    NotchViewTarget.SHELF -> R.string.notch_view_shelf
    NotchViewTarget.AUDIO -> R.string.notch_view_audio
    NotchViewTarget.TELEMETRY -> R.string.notch_view_telemetry
    NotchViewTarget.WATER -> R.string.notch_view_water
}

@StringRes
fun PowerProfilePreset.labelRes(): Int = when (this) {
    PowerProfilePreset.GAMING -> R.string.power_profile_gaming
    PowerProfilePreset.SILENT -> R.string.power_profile_silent
    PowerProfilePreset.PERFORMANCE -> R.string.power_profile_performance
}

@StringRes
fun MacroActionType.labelRes(): Int = when (this) {
    MacroActionType.APP_LAUNCH -> R.string.macro_action_app_launch
    MacroActionType.HOTKEY -> R.string.macro_action_hotkey
    MacroActionType.SYSTEM -> R.string.macro_action_system
    MacroActionType.MEDIA -> R.string.macro_action_media
    MacroActionType.OBS -> R.string.macro_action_obs
    MacroActionType.WEBHOOK -> R.string.macro_action_webhook
}

@StringRes
fun MacroAccent.labelRes(): Int = when (this) {
    MacroAccent.SLATE -> R.string.macro_accent_slate
    MacroAccent.BLUE -> R.string.macro_accent_blue
    MacroAccent.SKY -> R.string.macro_accent_sky
    MacroAccent.AMBER -> R.string.macro_accent_amber
    MacroAccent.GREEN -> R.string.macro_accent_green
    MacroAccent.VIOLET -> R.string.macro_accent_violet
    MacroAccent.TEAL -> R.string.macro_accent_teal
    MacroAccent.EMERALD -> R.string.macro_accent_emerald
    MacroAccent.ORANGE -> R.string.macro_accent_orange
    MacroAccent.INDIGO -> R.string.macro_accent_indigo
    MacroAccent.CRIMSON -> R.string.macro_accent_crimson
    MacroAccent.CHARCOAL -> R.string.macro_accent_charcoal
}

@StringRes
fun PcPowerAction.labelRes(): Int = when (this) {
    PcPowerAction.LOCK -> R.string.pc_power_lock_label
    PcPowerAction.DISPLAY_OFF -> R.string.pc_power_display_off_label
    PcPowerAction.SLEEP -> R.string.pc_power_sleep_label
    PcPowerAction.RESTART -> R.string.pc_power_restart_label
}

@StringRes
fun PcPowerAction.subtitleRes(): Int = when (this) {
    PcPowerAction.LOCK -> R.string.pc_power_lock_subtitle
    PcPowerAction.DISPLAY_OFF -> R.string.pc_power_display_off_subtitle
    PcPowerAction.SLEEP -> R.string.pc_power_sleep_subtitle
    PcPowerAction.RESTART -> R.string.pc_power_restart_subtitle
}

@StringRes
fun MaterialIconEntry.labelRes(): Int = when (key) {
    "terminal" -> R.string.icon_label_terminal
    "warp" -> R.string.icon_label_warp
    "antigravity" -> R.string.icon_label_antigravity
    "code" -> R.string.icon_label_code
    "browser" -> R.string.icon_label_browser
    "files" -> R.string.icon_label_files
    "apps" -> R.string.icon_label_apps
    "bug" -> R.string.icon_label_bug
    "rocket" -> R.string.icon_label_rocket
    "game" -> R.string.icon_label_game
    "cloud" -> R.string.icon_label_cloud
    "spotify" -> R.string.icon_label_spotify
    "music" -> R.string.icon_label_music
    "volume" -> R.string.icon_label_volume
    "mute" -> R.string.icon_label_mute
    "play" -> R.string.icon_label_play
    "next" -> R.string.icon_label_next
    "equalizer" -> R.string.icon_label_equalizer
    "tune" -> R.string.icon_label_tune
    "lock" -> R.string.icon_label_lock
    "monitor" -> R.string.icon_label_monitor
    "moon" -> R.string.icon_label_moon
    "restart" -> R.string.icon_label_restart
    "power" -> R.string.icon_label_power
    "task_mgr" -> R.string.icon_label_task_mgr
    "cpu" -> R.string.icon_label_cpu
    "speed" -> R.string.icon_label_speed
    "settings" -> R.string.icon_label_settings
    "desktop" -> R.string.icon_label_desktop
    "wifi" -> R.string.icon_label_wifi
    "keyboard" -> R.string.icon_label_keyboard
    "mouse" -> R.string.icon_label_mouse
    "sun" -> R.string.icon_label_sun
    "bolt" -> R.string.icon_label_bolt
    "mic" -> R.string.icon_label_mic
    "mic_off" -> R.string.icon_label_mic_off
    "video" -> R.string.icon_label_video
    "record" -> R.string.icon_label_record
    "podcast" -> R.string.icon_label_podcast
    "discord" -> R.string.icon_label_discord
    "whatsapp" -> R.string.icon_label_whatsapp
    "camera" -> R.string.icon_label_camera
    "screenshot" -> R.string.icon_label_screenshot
    "cast" -> R.string.icon_label_cast
    "light" -> R.string.icon_label_light
    "snip" -> R.string.icon_label_snip
    "work" -> R.string.icon_label_work
    "calendar" -> R.string.icon_label_calendar
    "timer" -> R.string.icon_label_timer
    "clock" -> R.string.icon_label_clock
    "alarm" -> R.string.icon_label_alarm
    "notify" -> R.string.icon_label_notify
    "bookmark" -> R.string.icon_label_bookmark
    "check" -> R.string.icon_label_check
    "spark" -> R.string.icon_label_spark
    "home" -> R.string.icon_label_home
    "eye" -> R.string.icon_label_eye
    "clipboard" -> R.string.icon_label_clipboard
    "water" -> R.string.icon_label_water
    else -> R.string.icon_label_terminal
}

@StringRes
fun validationErrorStringRes(errorCode: String?): Int? = when (errorCode) {
    "InvalidPort" -> R.string.err_bridge_invalid_port
    "LanRequiresTls" -> R.string.err_bridge_lan_tls
    "MissingTlsPin" -> R.string.err_bridge_missing_pin
    "BrowserOriginBlocked" -> R.string.err_bridge_origin_blocked
    "MalformedUrl" -> R.string.err_bridge_malformed_url
    "QueryTokenForbidden" -> R.string.err_bridge_query_token
    "EmptyHost" -> R.string.err_bridge_empty_host
    "MalformedHost" -> R.string.err_bridge_malformed_host
    "PublicIpBlocked" -> R.string.err_bridge_public_ip
    "ExternalHostBlocked" -> R.string.err_bridge_external_host
    "QrEmpty" -> R.string.err_qr_empty
    "QrInvalidJson" -> R.string.err_qr_invalid_json
    "QrPlaintextToken" -> R.string.err_qr_plaintext_token
    "QrMissingVersion" -> R.string.err_qr_missing_version
    "QrMissingSession" -> R.string.err_qr_missing_session
    "QrInvalidPort" -> R.string.err_qr_invalid_port
    "QrMissingPin" -> R.string.err_qr_missing_pin
    "QrExpired" -> R.string.err_qr_expired
    "IconEmptyUrl" -> R.string.err_icon_empty_url
    "IconInvalidLocal" -> R.string.err_icon_invalid_local
    "IconInvalidUrl" -> R.string.err_icon_invalid_url
    "IconHttpsHost" -> R.string.err_icon_https_host
    "IconExternalHttp" -> R.string.err_icon_external_http
    "IconUnsupportedScheme" -> R.string.err_icon_scheme
    else -> null
}

fun localizedValidationReason(context: Context, errorCode: String?, fallback: String): String {
    val resId = validationErrorStringRes(errorCode) ?: return fallback
    return context.getString(resId)
}
