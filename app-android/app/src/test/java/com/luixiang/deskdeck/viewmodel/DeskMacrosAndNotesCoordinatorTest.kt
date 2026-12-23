package com.luixiang.deskdeck.viewmodel

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.model.SessionState
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.util.concurrent.CopyOnWriteArrayList

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DeskMacrosAndNotesCoordinatorTest {

    private fun prefsRepo(): DeskPreferencesRepository {
        val context = ApplicationProvider.getApplicationContext<Context>()
        return DeskPreferencesRepository.getInstance(context)
    }

    private suspend fun awaitCondition(timeoutMs: Long = 3_000L, predicate: () -> Boolean) {
        withTimeout(timeoutMs) {
            while (!predicate()) {
                delay(10L)
            }
        }
    }

    @Test
    fun `macro profile switching, CRUD, reset, and triggerMacro callbacks work as expected`() = runBlocking {
        val testScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val uiState = MutableStateFlow(DeskUiState())
        val feedback = CopyOnWriteArrayList<String>()
        var muteToggled = false
        var micMuteToggled = false
        var settingsOpened = false
        val allowCapability = java.util.concurrent.atomic.AtomicBoolean(true)
        val deniedCalls = java.util.concurrent.atomic.AtomicInteger(0)
        val client = DeskDeckClient(ioDispatcher = Dispatchers.Default)

        try {
            val coordinator = DeskMacrosAndNotesCoordinator(
                scope = testScope,
                uiState = uiState,
                prefsRepo = prefsRepo(),
                bridgeClient = client,
                ensureCapability = { _, _ ->
                    val allowed = allowCapability.get()
                    if (!allowed) deniedCalls.incrementAndGet()
                    allowed
                },
                showFeedback = { feedback.add(it) },
                toggleMute = { muteToggled = true },
                toggleMicMute = { micMuteToggled = true }
            )

            coordinator.selectMacroProfile(MacroProfileId.GAMING)
            awaitCondition { feedback.any { it.contains("Switched to") } }
            assertEquals(MacroProfileId.GAMING, uiState.value.activeMacroProfile)

            // Insert & update macro
            val custom = MacroButton("custom-1", "Build", "code", MacroAccent.BLUE, MacroActionType.SYSTEM, "npm run build")
            coordinator.saveMacro(custom)
            awaitCondition {
                uiState.value.macros.any { it.id == "custom-1" && it.label == "Build" } &&
                    feedback.any { it.contains("Saved \"Build\"") }
            }

            coordinator.saveMacro(custom.copy(label = "Build Release"))
            awaitCondition {
                uiState.value.macros.any { it.id == "custom-1" && it.label == "Build Release" } &&
                    feedback.any { it.contains("Saved \"Build Release\"") }
            }

            // Delete macro
            coordinator.deleteMacro("custom-1")
            awaitCondition {
                uiState.value.macros.none { it.id == "custom-1" } &&
                    feedback.any { it.contains("Removed macro") }
            }

            // Reset defaults
            feedback.clear()
            coordinator.resetDefaultMacros()
            awaitCondition { feedback.any { it.contains("Restored default") } }
            assertTrue(uiState.value.macros.isNotEmpty())

            // Trigger special payloads (wait for each async feedback before clearing)
            coordinator.triggerMacro(custom.copy(payload = "open_settings")) { settingsOpened = true }
            assertTrue(settingsOpened)

            feedback.clear()
            coordinator.triggerMacro(
                custom.copy(label = "Mute Macro", actionType = MacroActionType.MEDIA, payload = "toggle_mute")
            ) {}
            assertTrue(muteToggled)
            awaitCondition { feedback.any { it.contains("Mute Macro") } }

            feedback.clear()
            coordinator.triggerMacro(custom.copy(label = "Mic Macro", payload = "toggle_mic")) {}
            assertTrue(micMuteToggled)
            awaitCondition { feedback.any { it.contains("Mic Macro") } }

            // Capability gating prevents feedback when denied
            feedback.clear()
            allowCapability.set(false)
            coordinator.triggerMacro(custom.copy(label = "Denied Macro")) {}
            awaitCondition { deniedCalls.get() == 1 }
            delay(50L)
            assertTrue(feedback.isEmpty())

            // Focus session
            coordinator.focusSession(AgentSession("s1", "Claude", "claude", SessionState.WORKING, "2m"))
            awaitCondition { feedback.any { it.contains("Focused session: Claude") } }
        } finally {
            testScope.cancel()
            client.close()
        }
    }

    @Test
    fun `power profile, agent prompt decisions, stay awake, notes, notch, shelf, and tasks update state`() = runBlocking {
        val testScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val prompt = AgentPromptItem("p-1", AgentPromptKind.PERMISSION, "Claude", true, false, "Approve", "Detail", null, emptyList(), 120)
        val uiState = MutableStateFlow(
            DeskUiState(
                agentPrompts = listOf(prompt),
                notes = emptyList(),
                isOnAir = false
            )
        )
        val feedback = CopyOnWriteArrayList<String>()
        val client = DeskDeckClient(ioDispatcher = Dispatchers.Default)

        try {
            val coordinator = DeskMacrosAndNotesCoordinator(
                scope = testScope,
                uiState = uiState,
                prefsRepo = prefsRepo(),
                bridgeClient = client,
                ensureCapability = { _, _ -> true },
                showFeedback = { feedback.add(it) },
                toggleMute = {},
                toggleMicMute = {}
            )

            // Power profile
            coordinator.selectPowerProfile(PowerProfilePreset.SILENT)
            awaitCondition { feedback.any { it.contains("Power plan") } }
            assertEquals(PowerProfilePreset.SILENT, uiState.value.activePowerProfile)

            // Agent prompt reply marks isSubmitting then removes prompt
            feedback.clear()
            coordinator.replyToAgentPrompt("p-1", AgentPromptDecision.ALLOW)
            // Duplicate reply while submitting or already removed is ignored
            coordinator.replyToAgentPrompt("p-1", AgentPromptDecision.DENY)
            awaitCondition { uiState.value.agentPrompts.isEmpty() && feedback.any { it.contains("allow") } }

            // Stay awake duration clamping and toggling
            coordinator.setStayAwakeDuration(5)
            assertEquals(15, uiState.value.stayAwake.durationMinutes)
            assertEquals(15 * 60, uiState.value.stayAwake.remainingSeconds)

            coordinator.setStayAwakeDuration(999)
            assertEquals(240, uiState.value.stayAwake.durationMinutes)

            feedback.clear()
            coordinator.toggleStayAwake()
            awaitCondition { feedback.any { it.contains("Stay Awake active") } }
            assertTrue(uiState.value.stayAwake.enabled)

            feedback.clear()
            coordinator.toggleStayAwake()
            awaitCondition { feedback.any { it.contains("Stay Awake stopped") } }
            assertFalse(uiState.value.stayAwake.enabled)

            // Notes upsert, pin toggle, and delete
            feedback.clear()
            coordinator.upsertNote(noteId = null, title = "   ", body = "First note", pinned = false)
            assertEquals(1, uiState.value.notes.size)
            val noteId = uiState.value.notes.single().noteId
            assertEquals("Quick Note", uiState.value.notes.single().title)
            awaitCondition { feedback.any { it.contains("Quick Note") } }

            coordinator.toggleNotePin(noteId)
            assertTrue(uiState.value.notes.single().pinned)

            feedback.clear()
            coordinator.deleteNote(noteId)
            assertTrue(uiState.value.notes.isEmpty())
            awaitCondition { feedback.any { it.contains("Removed local note") } }

            // Notch control and shared text -> shelf push
            feedback.clear()
            coordinator.triggerNotchControl(NotchControlAction.COLLAPSE)
            awaitCondition { feedback.any { it.contains("Notch:") } }

            feedback.clear()
            coordinator.handleSharedText(subject = null, content = "   ")
            delay(50L)
            assertTrue(feedback.isEmpty())

            coordinator.handleSharedText(subject = "Docs", content = "https://example.com")
            assertEquals("https://example.com", uiState.value.pendingShelfDraft)
            awaitCondition { feedback.any { it.contains("Docs") } }
            coordinator.clearPendingShelfDraft()
            assertNull(uiState.value.pendingShelfDraft)

            coordinator.handleSharedText(subject = null, content = "Plain snippet")
            assertEquals("Plain snippet", uiState.value.pendingShelfDraft)
            awaitCondition { feedback.any { it.contains("Shared Text") } }

            // Tasks, rules, and On-Air toggle
            coordinator.addTodayTask("Write tests")
            coordinator.toggleTodayTask(uiState.value.todayTasks.first().id)
            coordinator.toggleDevOpsTask(uiState.value.devOpsTasks.first().id)
            coordinator.toggleRule(uiState.value.rules.first().id)
            coordinator.toggleRulesPaused()
            assertTrue(uiState.value.rulesPaused)

            coordinator.toggleOnAir()
            assertTrue(uiState.value.isOnAir)
            assertEquals("OBS live", uiState.value.onAirSubtitle)
            delay(50L)
        } finally {
            testScope.cancel()
            client.close()
        }
    }
}
