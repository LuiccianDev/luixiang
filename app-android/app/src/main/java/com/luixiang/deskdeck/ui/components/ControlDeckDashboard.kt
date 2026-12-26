package com.luixiang.deskdeck.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.activeDeckLabel
import kotlinx.coroutines.delay

/**
 * Adaptive LazyVerticalGrid Control Deck dashboard rendering dynamic 1-span and 2-span
 * control cards with live state toggles, one-tap command triggers, profile switching,
 * and real-time PC bridge / command acknowledgment feedback.
 */
@Composable
fun ControlDeckDashboard(
    state: DeskUiState,
    onCommandTrigger: (DeskCommandTrigger) -> Unit,
    onMacroLongPress: (MacroButton) -> Unit,
    onSelectMacroProfile: (MacroProfileId) -> Unit,
    modifier: Modifier = Modifier,
    onSelectCustomProfile: (String) -> Unit = {},
    thresholds: AlertThresholds = AlertThresholds(),
    animationsEnabled: Boolean = true
) {
    val space = DeskSpace
    var activeFilter by remember { mutableStateOf(ControlCardCategory.ALL) }
    var lastTriggeredCardId by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(lastTriggeredCardId) {
        if (lastTriggeredCardId != null) {
            delay(550L)
            lastTriggeredCardId = null
        }
    }

    val cards = remember(
        state.media.source,
        state.media.title,
        state.media.artist,
        state.media.isPlaying,
        state.media.volume,
        state.media.isMuted,
        state.audioMixer.micVolumePercent,
        state.audioMixer.isMicMuted,
        state.isOnAir,
        state.onAirSubtitle,
        state.macros,
        activeFilter
    ) {
        buildDynamicControlCards(state = state, filter = activeFilter)
    }

    BoxWithConstraints(modifier = modifier.fillMaxSize()) {
        LazyVerticalGrid(
            columns = GridCells.Adaptive(minSize = 156.dp),
            modifier = Modifier
                .fillMaxSize()
                .testTag("control_deck_grid"),
            contentPadding = PaddingValues(
                start = space.screenHorizontal,
                end = space.screenHorizontal,
                top = space.screenVertical,
                bottom = space.screenVertical + space.bottomScrollPadding
            ),
            horizontalArrangement = Arrangement.spacedBy(space.cardGap),
            verticalArrangement = Arrangement.spacedBy(space.cardGap)
        ) {
            controlDeckInteractiveItems(
                activeProfile = state.activeMacroProfile,
                activeCustomProfileId = state.activeCustomProfileId,
                customProfiles = state.customDeckProfiles,
                activeProfileLabel = state.activeDeckLabel(),
                activePowerProfile = state.activePowerProfile,
                activeFilter = activeFilter,
                cards = cards,
                lastTriggeredCardId = lastTriggeredCardId,
                onSelectProfile = onSelectMacroProfile,
                onSelectCustomProfile = onSelectCustomProfile,
                onSelectPowerProfile = { onCommandTrigger(DeskCommandTrigger.SelectPowerProfile(it)) },
                onSelectFilter = { activeFilter = it },
                onResetFilter = { activeFilter = ControlCardCategory.ALL },
                onTriggeredCard = { lastTriggeredCardId = it },
                onCommandTrigger = onCommandTrigger,
                onMacroLongPress = onMacroLongPress
            )
        }
    }
}

private fun LazyGridScope.controlDeckInteractiveItems(
    activeProfile: MacroProfileId,
    activeCustomProfileId: String?,
    customProfiles: List<CustomDeckProfile>,
    activeProfileLabel: String,
    activePowerProfile: PowerProfilePreset,
    activeFilter: ControlCardCategory,
    cards: List<DeskControlCardItem>,
    lastTriggeredCardId: String?,
    onSelectProfile: (MacroProfileId) -> Unit,
    onSelectCustomProfile: (String) -> Unit,
    onSelectPowerProfile: (PowerProfilePreset) -> Unit,
    onSelectFilter: (ControlCardCategory) -> Unit,
    onResetFilter: () -> Unit,
    onTriggeredCard: (String) -> Unit,
    onCommandTrigger: (DeskCommandTrigger) -> Unit,
    onMacroLongPress: (MacroButton) -> Unit
) {
    // Clean top title + filter strip (zero stacked profile/power wall at top)
    item(
        key = "header_profile_and_filters",
        contentType = "profile_filters",
        span = { GridItemSpan(maxLineSpan) }
    ) {
        ControlDeckTopFilterBar(
            activeProfileLabel = activeProfileLabel,
            activePowerProfile = activePowerProfile,
            activeFilter = activeFilter,
            onSelectFilter = onSelectFilter
        )
    }

    if (cards.isEmpty()) {
        item(
            key = "empty_filter_state",
            contentType = "empty_state",
            span = { GridItemSpan(maxLineSpan) }
        ) {
            ControlDeckEmptyFilterCard(
                onResetFilter = onResetFilter
            )
        }
    } else {
        items(
            items = cards,
            key = { it.id },
            contentType = { it::class.simpleName },
            span = { item -> GridItemSpan(item.preferredSpan.coerceAtMost(maxLineSpan)) }
        ) { card ->
            when (card) {
                is DeskControlCardItem.LiveToggleCard -> DynamicToggleControlCard(
                    card = card,
                    wasRecentlyTriggered = lastTriggeredCardId == card.id,
                    onClick = {
                        onTriggeredCard(card.id)
                        onCommandTrigger(card.trigger)
                    }
                )

                is DeskControlCardItem.MacroTriggerCard -> DynamicMacroControlCard(
                    macro = card.macro,
                    wasRecentlyTriggered = lastTriggeredCardId == card.id,
                    onClick = {
                        onTriggeredCard(card.id)
                        onCommandTrigger(DeskCommandTrigger.TriggerMacro(card.macro))
                    },
                    onLongPress = { onMacroLongPress(card.macro) }
                )
            }
        }
    }

    // Calm grouped Workspace & Power card tucked cleanly below the action grid
    item(
        key = "footer_workspace_power",
        contentType = "workspace_power_card",
        span = { GridItemSpan(maxLineSpan) }
    ) {
        ControlDeckWorkspacePowerCard(
            activeProfile = activeProfile,
            activeCustomProfileId = activeCustomProfileId,
            customProfiles = customProfiles,
            activePowerProfile = activePowerProfile,
            onSelectProfile = onSelectProfile,
            onSelectCustomProfile = onSelectCustomProfile,
            onSelectPowerProfile = onSelectPowerProfile
        )
    }
}
