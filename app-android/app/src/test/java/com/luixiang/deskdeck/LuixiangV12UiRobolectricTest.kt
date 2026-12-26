package com.luixiang.deskdeck

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.StayAwakeState
import com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog
import com.luixiang.deskdeck.ui.pages.AgentsNotchPage
import com.luixiang.deskdeck.ui.pages.NotchControlsPage
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.pages.NotesSyncPage
import com.luixiang.deskdeck.ui.pages.StayAwakePage

import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class LuixiangV12UiRobolectricTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun agentsNotchPage_rendersPermissionChoiceAndNotchControls() {
        var repliedPromptId = ""
        var repliedDecision: AgentPromptDecision? = null
        var repliedChoice: String? = null
        var triggeredNotch: NotchControlAction? = null

        val state = DeskUiState()
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    AgentsNotchPage(
                        state = state,
                        onReplyAgentPrompt = { id, decision, choice ->
                            repliedPromptId = id
                            repliedDecision = decision
                            repliedChoice = choice
                        },
                        onTriggerNotchControl = { action, _ ->
                            triggeredNotch = action
                        },
                        onPushShelfItem = { _, _, _ -> }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("agent_script_warning_claude-preview-1")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("agent_allow_claude-preview-1")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals("claude-preview-1", repliedPromptId)
        assertEquals(AgentPromptDecision.ALLOW, repliedDecision)

        composeRule.onNode(hasTestTag("agent_choice_codex-preview-2_0")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals("codex-preview-2", repliedPromptId)
        assertEquals(AgentPromptDecision.CHOICE, repliedDecision)
        assertEquals("Celsius", repliedChoice)

        composeRule.onNode(hasTestTag("notch_action_START_DICTATION")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("agents_sessions_card")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("agents_quota_card")).assertDoesNotExist()
    }

    @Test
    fun notchControlsPage_triggersNotchActionAndShelfCard() {
        var triggeredNotch: NotchControlAction? = null
        var triggeredViewId: String? = null
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 840.dp, height = 412.dp)) {
                    NotchControlsPage(
                        state = DeskUiState(),
                        onTriggerNotchControl = { action, viewId ->
                            triggeredNotch = action
                            triggeredViewId = viewId
                        },
                        onPushShelfItem = { _, _, _ -> }
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("notch_controls_page")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("notch_action_START_DICTATION")).performClick()
        composeRule.waitForIdle()
        assertEquals(NotchControlAction.START_DICTATION, triggeredNotch)

        composeRule.onNode(hasTestTag("notch_action_TOGGLE_CLIPBOARD")).performClick()
        composeRule.waitForIdle()
        assertEquals(NotchControlAction.TOGGLE_CLIPBOARD, triggeredNotch)

        composeRule.onNode(hasTestTag("notch_view_home")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals(NotchControlAction.OPEN_VIEW, triggeredNotch)
        assertEquals("home", triggeredViewId)

        composeRule.onNode(hasTestTag("notch_view_pomodoro")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals(NotchControlAction.OPEN_VIEW, triggeredNotch)
        assertEquals("pomodoro", triggeredViewId)

        composeRule.onNode(hasTestTag("shelf_quick_input")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("shelf_paste_clipboard_btn")).performScrollTo().assertIsDisplayed()
    }

    @Test
    fun stayAwakePage_stepsDurationAndTogglesActiveState() {
        var duration = 60
        var toggled = false
        var pomodoroToggled = false
        var pomodoroReset = false
        var pomodoroSkipped = false
        val state = DeskUiState(stayAwake = StayAwakeState(enabled = false, durationMinutes = duration, remainingSeconds = 3600))

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    StayAwakePage(
                        state = state,
                        onSetDurationMinutes = { duration = it },
                        onToggleStayAwake = { toggled = true },
                        onToggleFocus = { pomodoroToggled = true },
                        onResetFocus = { pomodoroReset = true },
                        onSkipFocus = { pomodoroSkipped = true }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("stay_awake_pomo_toggle")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("stay_awake_focus_link_card")).performScrollTo().assertIsDisplayed()

        composeRule.onNode(hasTestTag("stay_awake_plus_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals(65, duration)

        composeRule.onNode(hasTestTag("stay_awake_preset_120")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals(120, duration)

        composeRule.onNode(hasTestTag("stay_awake_toggle_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertTrue(toggled)

        composeRule.onNode(hasTestTag("stay_awake_pomodoro_toggle_btn")).performScrollTo().performClick()
        composeRule.onNode(hasTestTag("stay_awake_pomodoro_reset_btn")).performScrollTo().performClick()
        composeRule.onNode(hasTestTag("stay_awake_pomodoro_skip_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertTrue(pomodoroToggled)
        assertTrue(pomodoroReset)
        assertTrue(pomodoroSkipped)
    }

    @Test
    fun notesSyncPage_rendersPinnedAndCreatesNewNote() {
        var createdTitle = ""
        var createdBody = ""
        var pinnedToggledId = ""
        val state = DeskUiState(
            notes = listOf(
                DeskNote("n1", "Pinned Idea", "Sync notes instantly", pinned = true),
                DeskNote("n2", "Scratch", "Remember to verify LAN pin", pinned = false)
            )
        )

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    NotesSyncPage(
                        state = state,
                        onUpsertNote = { _, title, body, _ ->
                            createdTitle = title
                            createdBody = body
                        },
                        onTogglePin = { pinnedToggledId = it },
                        onDeleteNote = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("note_card_n1")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("note_pin_n2")).performClick()
        composeRule.waitForIdle()
        assertEquals("n2", pinnedToggledId)

        composeRule.onNode(hasTestTag("notes_new_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("note_editor_title")).performTextInput("Release Notes")
        composeRule.onNode(hasTestTag("note_editor_body")).performTextInput("v1.2 ready")
        composeRule.onNode(hasTestTag("note_editor_save")).performClick()
        composeRule.waitForIdle()
        assertEquals("Release Notes", createdTitle)
        assertEquals("v1.2 ready", createdBody)
    }



    @Test
    @Config(sdk = [36], qualifiers = "w900dp-h480dp-land")
    fun homeOverviewPage_landscapeShowsTwoPaneLyricsAndHidesWhenMediaLyricsCapabilityDisabled() {
        var currentState by mutableStateOf(
            DeskUiState(
                connectionStatus = ConnectionStatus.CONNECTED,
                negotiatedProtocolVersion = "1.2"
            )
        )
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 880.dp, height = 460.dp)) {
                    HomeOverviewPage(
                        state = currentState,
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onSeek = {},
                        onVolumeChange = {},
                        onToggleMute = {},
                        onOpenSettings = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("media_lyrics_panel")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("media_output_selector")).assertIsDisplayed()

        currentState = currentState.copy(enabledCapabilities = setOf(BridgeCapabilities.SYSTEM_STATS))
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("media_lyrics_panel")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("media_output_selector")).assertDoesNotExist()
    }

    @Test
    fun bridgeSettingsDialog_qrJsonPastePopulatesLanTlsPinAndEnablesConnect() {
        val validSha = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        var saved: BridgeConfig? = null

        composeRule.setContent {
            DeskDeckTheme {
                BridgeSettingsDialog(
                    state = DeskUiState(
                        config = BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "192.168.1.42", certSha256 = "")
                    ),
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { cfg, _ -> saved = cfg },
                    onDisconnect = {},
                    onTestHealth = {},
                    onResetMacros = {},
                    onAddMacroClick = {},
                    onToggleMonitorService = {},
                    onUpdateThresholds = {}
                )
            }
        }
        composeRule.waitForIdle()

        // Without SHA-256 cert pin, Wi-Fi LAN connect button must remain disabled
        composeRule.onNode(hasTestTag("connect_pc_btn")).performScrollTo().assertIsNotEnabled()

        // Open Paste QR JSON dialog and apply valid payload
        composeRule.onNode(hasTestTag("paste_pairing_qr_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("qr_json_input")).performTextInput(
            """{"v":"1.2","sessionId":"s1","host":"192.168.1.99","port":8765,"certSha256":"$validSha","expiresInSec":60}"""
        )
        composeRule.onNode(hasTestTag("qr_json_apply_btn")).performClick()
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("connect_pc_btn")).performScrollTo().assertIsEnabled()
        composeRule.onNode(hasTestTag("connect_pc_btn")).performClick()
        composeRule.waitForIdle()
        assertEquals("192.168.1.99", saved?.host)
        assertEquals(validSha.uppercase(), saved?.certSha256)
    }
}
