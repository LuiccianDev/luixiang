package com.luixiang.deskdeck.ui.components

import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.viewmodel.DeskUiState

/**
 * Filter categories for the dynamic LazyVerticalGrid Control Deck dashboard.
 */
enum class ControlCardCategory {
    ALL,
    TOGGLES,
    MACROS
}

/**
 * Strongly-typed command triggers dispatched by dynamic control cards.
 */
sealed interface DeskCommandTrigger {
    data class TriggerMacro(val macro: MacroButton) : DeskCommandTrigger
    data object ToggleMicMute : DeskCommandTrigger
    data object ToggleOnAir : DeskCommandTrigger
    data object ToggleMediaPlayPause : DeskCommandTrigger
    data object MediaNext : DeskCommandTrigger
    data object MediaPrevious : DeskCommandTrigger
    data object ToggleMasterMute : DeskCommandTrigger
    data class TriggerPower(val action: PcPowerAction) : DeskCommandTrigger
    data class SelectPowerProfile(val preset: PowerProfilePreset) : DeskCommandTrigger
    data object OpenBridgeSettings : DeskCommandTrigger
    data object OpenTelemetryDashboard : DeskCommandTrigger
    data object RetryReconnect : DeskCommandTrigger
}

/**
 * Unified descriptor hierarchy for dynamic cards rendered in the Control Deck LazyVerticalGrid.
 * Each card declares its own [preferredSpan] (1 column) and strongly-typed [DeskCommandTrigger].
 */
sealed interface DeskControlCardItem {
    val id: String
    val category: ControlCardCategory
    val preferredSpan: Int

    data class LiveToggleCard(
        override val id: String,
        val title: String,
        val subtitle: String,
        val statusBadge: String,
        val iconKey: String,
        val isActive: Boolean,
        val isAlertTone: Boolean = false,
        val accent: MacroAccent,
        val trigger: DeskCommandTrigger,
        val customImageUri: String? = null
    ) : DeskControlCardItem {
        override val category: ControlCardCategory = ControlCardCategory.TOGGLES
        override val preferredSpan: Int = 1
        val iconSpec: ControlCardIconSpec
            get() = resolveControlCardIconSpec(iconKey = iconKey, customImageUri = customImageUri)
    }

    data class MacroTriggerCard(
        override val id: String,
        val macro: MacroButton
    ) : DeskControlCardItem {
        override val category: ControlCardCategory = ControlCardCategory.MACROS
        override val preferredSpan: Int = 1
        val iconSpec: ControlCardIconSpec
            get() = resolveControlCardIconSpec(
                iconKey = macro.iconKey,
                customImageUri = macro.customImageUri
            )
    }
}

/**
 * Builds the dynamic list of control cards from [DeskUiState] and the selected [filter].
 */
fun buildDynamicControlCards(
    state: DeskUiState,
    filter: ControlCardCategory
): List<DeskControlCardItem> {
    val includeToggles = filter == ControlCardCategory.ALL || filter == ControlCardCategory.TOGGLES
    val includeMacros = filter == ControlCardCategory.ALL || filter == ControlCardCategory.MACROS

    return buildList {
        if (includeToggles) {
            // 1-span Live State Toggles: Media Play/Pause, PC Mic Mute, OBS On Air, Master Audio Mute
            add(
                DeskControlCardItem.LiveToggleCard(
                    id = "toggle_media_play",
                    title = "Media Playback",
                    subtitle = state.media.title.ifBlank { state.media.source },
                    statusBadge = if (state.media.isPlaying) "PLAYING" else "PAUSED",
                    iconKey = if (state.media.isPlaying) "pause" else "play",
                    isActive = state.media.isPlaying,
                    isAlertTone = false,
                    accent = if (state.media.isPlaying) MacroAccent.EMERALD else MacroAccent.SLATE,
                    trigger = DeskCommandTrigger.ToggleMediaPlayPause
                )
            )

            add(
                DeskControlCardItem.LiveToggleCard(
                    id = "toggle_mic_mute",
                    title = "PC Mic",
                    subtitle = "${state.audioMixer.micVolumePercent}% gain",
                    statusBadge = if (state.audioMixer.isMicMuted) "MUTED" else "LIVE",
                    iconKey = if (state.audioMixer.isMicMuted) "mic_off" else "mic",
                    isActive = state.audioMixer.isMicMuted,
                    isAlertTone = state.audioMixer.isMicMuted,
                    accent = if (state.audioMixer.isMicMuted) MacroAccent.CRIMSON else MacroAccent.EMERALD,
                    trigger = DeskCommandTrigger.ToggleMicMute
                )
            )

            add(
                DeskControlCardItem.LiveToggleCard(
                    id = "toggle_master_mute",
                    title = "Master Audio",
                    subtitle = if (state.media.isMuted) "Output silenced" else "${state.media.volume}% output",
                    statusBadge = if (state.media.isMuted) "MUTED" else "${state.media.volume}%",
                    iconKey = if (state.media.isMuted) "volume_off" else "volume",
                    isActive = state.media.isMuted,
                    isAlertTone = state.media.isMuted,
                    accent = if (state.media.isMuted) MacroAccent.AMBER else MacroAccent.SKY,
                    trigger = DeskCommandTrigger.ToggleMasterMute
                )
            )
        }

        if (includeMacros) {
            // Dynamic One-Tap Profile Macro Trigger Cards
            state.macros.forEach { macro ->
                add(
                    DeskControlCardItem.MacroTriggerCard(
                        id = "macro_${macro.id}",
                        macro = macro
                    )
                )
            }
        }
    }
}
