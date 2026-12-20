package com.example

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.example.data.bridge.BridgeCommandAck
import com.example.data.bridge.ReconnectState
import com.example.data.model.ConnectionStatus
import com.example.data.model.DeskPageId
import com.example.data.model.MacroProfileId
import com.example.data.model.PcAudioMixerState
import com.example.data.model.PowerProfilePreset
import com.example.ui.components.ControlDeckDashboard
import com.example.ui.components.DeskCommandTrigger
import com.example.ui.theme.DeskDeckTheme
import com.example.viewmodel.DeskUiState
import com.example.viewmodel.DeskViewModel
import com.example.viewmodel.areUiStatesEquivalentForPage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class ControlDeckGridRobolectricTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun controlDeckGrid_rendersMixedSpanCardsStatusAckAndReconnectRetry() {
        val triggered = mutableListOf<DeskCommandTrigger>()
        val state = DeskUiState(
            connectionStatus = ConnectionStatus.ERROR,
            reconnectState = ReconnectState(
                isReconnecting = true,
                attempt = 2,
                nextDelayMs = 3_000L,
                lastFailureReason = "Cable dropped"
            ),
            lastCommandAck = BridgeCommandAck(
                requestId = "req-901",
                commandType = "audio",
                ok = true,
                message = "Mic muted"
            ),
            audioMixer = PcAudioMixerState(micVolumePercent = 82, isMicMuted = true),
            isOnAir = true
        )

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    ControlDeckDashboard(
                        state = state,
                        onCommandTrigger = { triggered.add(it) },
                        onMacroLongPress = {},
                        onSelectMacroProfile = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("control_deck_grid")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_status_banner")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_ack_badge")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_reconnect_strip")).assertIsDisplayed()

        // Tap Retry Now in the reconnect banner
        composeRule.onNode(hasTestTag("control_deck_retry_btn")).performClick()
        composeRule.waitForIdle()
        assertTrue(triggered.contains(DeskCommandTrigger.RetryReconnect))

        // Compact 1-span Media Playback toggle replaces duplicate 2-span media player card
        composeRule.onNode(hasTestTag("control_card_media_transport")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_card_toggle_media_play"))
        composeRule.onNode(hasTestTag("control_card_toggle_media_play")).performClick()
        composeRule.waitForIdle()
        assertTrue(triggered.contains(DeskCommandTrigger.ToggleMediaPlayPause))

        // 1-span Live State Toggles: Mic Mute (OBS Studio removed)
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_card_toggle_mic_mute"))
        composeRule.onNode(hasTestTag("control_card_toggle_mic_mute")).performClick()
        composeRule.waitForIdle()
        assertTrue(triggered.contains(DeskCommandTrigger.ToggleMicMute))
        composeRule.onNode(hasTestTag("control_card_toggle_obs_on_air")).assertDoesNotExist()
    }

    @Test
    fun controlDeckGrid_filtersTogglesAndMacrosWithoutDuplicateSystemPowerCards() {
        val triggered = mutableListOf<DeskCommandTrigger>()
        var activeProfile = MacroProfileId.WORK

        composeRule.setContent {
            DeskDeckTheme(darkTheme = false) {
                Box(modifier = Modifier.size(width = 840.dp, height = 520.dp)) {
                    ControlDeckDashboard(
                        state = DeskUiState(
                            activeMacroProfile = activeProfile,
                            macros = emptyList()
                        ),
                        onCommandTrigger = { triggered.add(it) },
                        onMacroLongPress = {},
                        onSelectMacroProfile = { activeProfile = it }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        // Duplicate SYSTEM category filter & power action tiles must not exist on Control Deck
        composeRule.onNode(hasTestTag("control_filter_SYSTEM")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_card_power_LOCK")).assertDoesNotExist()

        // Switch to Macros filter with empty macros -> friendly empty state with reset
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_filter_MACROS"))
        composeRule.onNode(hasTestTag("control_filter_MACROS")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_deck_empty_card"))
        composeRule.onNode(hasTestTag("control_deck_empty_card")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_empty_reset_btn")).performClick()
        composeRule.waitForIdle()

        // Switch to Toggles filter -> live toggles trigger immediately
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_filter_TOGGLES"))
        composeRule.onNode(hasTestTag("control_filter_TOGGLES")).performClick()
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("control_card_toggle_master_mute"))
        composeRule.onNode(hasTestTag("control_card_toggle_master_mute")).performClick()
        composeRule.waitForIdle()
        assertTrue(triggered.contains(DeskCommandTrigger.ToggleMasterMute))

        // Profile switching works cleanly inside wide adaptive grid (Work & Gaming only)
        composeRule.onNode(hasTestTag("macro_profile_STREAMING")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("macro_profile_GAMING"))
        composeRule.onNode(hasTestTag("macro_profile_GAMING")).performClick()
        composeRule.waitForIdle()
        assertEquals(MacroProfileId.GAMING, activeProfile)
    }

    @Test
    @Config(sdk = [36], qualifiers = "w840dp-h360dp-land")
    fun controlDeckGrid_shortLandscapeShowsGaugesAndToggleCardsImmediately() {
        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                androidx.compose.runtime.CompositionLocalProvider(
                    com.example.ui.theme.LocalDeskSpacing provides com.example.ui.theme.AiryLandscapeDeskSpacing
                ) {
                    Box(modifier = Modifier.size(width = 840.dp, height = 350.dp)) {
                        ControlDeckDashboard(
                            state = DeskUiState(),
                            onCommandTrigger = {},
                            onMacroLongPress = {},
                            onSelectMacroProfile = {}
                        )
                    }
                }
            }
        }
        composeRule.waitForIdle()

        // Status header renders without duplicated telemetry gauges
        composeRule.onNode(hasTestTag("control_deck_status_banner")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_gauge_strip")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("gauge_card_cpu")).assertDoesNotExist()

        // Switch to Toggles filter -> toggle cards are immediately displayed without scrolling
        composeRule.onNode(hasTestTag("control_filter_SYSTEM")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_filter_TOGGLES")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("control_card_toggle_media_play")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_card_toggle_mic_mute")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_card_toggle_master_mute")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_card_toggle_obs_on_air")).assertDoesNotExist()
    }

    @Test
    fun controlDeckGrid_powerProfileSelector_switchesPresetsInOneTapWithSemanticSelection() {
        val triggered = mutableListOf<DeskCommandTrigger>()
        var activePowerProfile by mutableStateOf(PowerProfilePreset.PERFORMANCE)

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 390.dp, height = 780.dp)) {
                    ControlDeckDashboard(
                        state = DeskUiState(activePowerProfile = activePowerProfile),
                        onCommandTrigger = { trigger ->
                            triggered.add(trigger)
                            if (trigger is DeskCommandTrigger.SelectPowerProfile) {
                                activePowerProfile = trigger.preset
                            }
                        },
                        onMacroLongPress = {},
                        onSelectMacroProfile = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("power_profile_selector"))
        composeRule.onNode(hasTestTag("power_profile_selector")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("power_profile_PERFORMANCE")).assertIsSelected()
        composeRule.onNode(hasTestTag("power_profile_GAMING")).assertIsNotSelected()
        composeRule.onNode(hasTestTag("power_profile_SILENT")).assertIsNotSelected()

        // Tap Gaming -> switches immediately with zero confirmation dialog
        composeRule.onNode(hasTestTag("power_profile_GAMING")).performClick()
        composeRule.waitForIdle()
        assertEquals(PowerProfilePreset.GAMING, activePowerProfile)
        assertTrue(triggered.contains(DeskCommandTrigger.SelectPowerProfile(PowerProfilePreset.GAMING)))
        composeRule.onNode(hasTestTag("power_profile_GAMING")).assertIsSelected()
        composeRule.onNode(hasTestTag("power_profile_PERFORMANCE")).assertIsNotSelected()

        // Tap Silent -> switches immediately
        composeRule.onNode(hasTestTag("power_profile_SILENT")).performClick()
        composeRule.waitForIdle()
        assertEquals(PowerProfilePreset.SILENT, activePowerProfile)
        assertTrue(triggered.contains(DeskCommandTrigger.SelectPowerProfile(PowerProfilePreset.SILENT)))
        composeRule.onNode(hasTestTag("power_profile_SILENT")).assertIsSelected()

        // Page-scoped state filter detects power profile changes while ViewModel updates immediately
        val base = DeskUiState(activePowerProfile = PowerProfilePreset.PERFORMANCE)
        val updated = base.copy(activePowerProfile = PowerProfilePreset.SILENT)
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, updated))

        val vm = DeskViewModel(ApplicationProvider.getApplicationContext<Application>())
        vm.selectPowerProfile(PowerProfilePreset.GAMING)
        assertEquals(PowerProfilePreset.GAMING, vm.uiState.value.activePowerProfile)
    }
}
