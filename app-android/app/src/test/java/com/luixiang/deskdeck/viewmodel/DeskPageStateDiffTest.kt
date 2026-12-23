package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DeskPageStateDiffTest {

    @Test
    fun `computeActivePages filters legacy PRODUCTIVITY and falls back when empty`() {
        val pages = computeActivePages(
            enabledPageNames = listOf("HOME", "PRODUCTIVITY", "MUSIC", "NON_EXISTENT"),
            connectionStatus = ConnectionStatus.PREVIEW,
            hasCapability = { false }
        )
        assertEquals(listOf(DeskPageId.HOME, DeskPageId.MUSIC), pages)

        val fallback = computeActivePages(
            enabledPageNames = listOf("PRODUCTIVITY"),
            connectionStatus = ConnectionStatus.PREVIEW,
            hasCapability = { false }
        )
        assertFalse(fallback.contains(DeskPageId.PRODUCTIVITY))
        assertEquals(DeskPageId.entries.size - 1, fallback.size)
    }

    @Test
    fun `computeActivePages filters v1_2 pages by capabilities only when CONNECTED`() {
        val v12Names = listOf(
            DeskPageId.AGENTS_NOTCH.name,
            DeskPageId.NOTCH_CONTROLS.name,
            DeskPageId.STAY_AWAKE.name,
            DeskPageId.NOTES.name
        )

        // When disconnected, all selected v1.2 pages stay visible in preview
        val previewPages = computeActivePages(
            enabledPageNames = v12Names,
            connectionStatus = ConnectionStatus.PREVIEW,
            hasCapability = { false }
        )
        assertEquals(4, previewPages.size)

        // When connected with selective capabilities, only matching pages remain
        val allowed = setOf(BridgeCapabilities.AGENTS_MIRROR, BridgeCapabilities.NOTES_SYNC)
        val connectedPages = computeActivePages(
            enabledPageNames = v12Names,
            connectionStatus = ConnectionStatus.CONNECTED,
            hasCapability = { it in allowed }
        )
        assertEquals(listOf(DeskPageId.AGENTS_NOTCH, DeskPageId.NOTES), connectedPages)

        // If every selected page is filtered out, falls back to HOME
        val emptyFallback = computeActivePages(
            enabledPageNames = v12Names,
            connectionStatus = ConnectionStatus.CONNECTED,
            hasCapability = { false }
        )
        assertEquals(listOf(DeskPageId.HOME), emptyFallback)
    }

    @Test
    fun `areUiStatesEquivalentForPage ignores clock ticks on HOME and media seek on DECK_GAUGES`() {
        val base = DeskUiState()
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.HOME, base, base))

        val clockTicked = base.copy(clock = base.clock.copy(second = (base.clock.second + 1) % 60))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.HOME, base, clockTicked))

        val pcRenamed = base.copy(config = base.config.copy(pcName = "NewPC"))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.HOME, base, pcRenamed))

        // DECK_GAUGES ignores media seek/lyrics/clock, but reacts to volume or profile changes
        val seekMoved = base.copy(
            clock = clockTicked.clock,
            media = base.media.copy(positionSec = base.media.positionSec + 10, activeLyricIndex = 3)
        )
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, seekMoved))

        val profileChanged = base.copy(activeMacroProfile = MacroProfileId.GAMING)
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, profileChanged))

        val powerChanged = base.copy(activePowerProfile = PowerProfilePreset.SILENT)
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, powerChanged))
    }

    @Test
    fun `areUiStatesEquivalentForPage checks page-specific state slices for all pages`() {
        val base = DeskUiState()

        // MUSIC
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.MUSIC, base, base.copy(counterValue = 9)))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.MUSIC, base, base.copy(media = base.media.copy(title = "Other"))))

        // PC_CONTROLS
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.PC_CONTROLS, base, base.copy(isOnAir = !base.isOnAir)))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.PC_CONTROLS, base, base.copy(pcControls = base.pcControls.copy(brightnessPercent = 40))))

        // AGENTS_NOTCH
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.AGENTS_NOTCH, base, base.copy(notchStyle = "notch")))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.AGENTS_NOTCH, base, base.copy(agentPrompts = emptyList())))

        // NOTCH_CONTROLS
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.NOTCH_CONTROLS, base, base.copy(notes = emptyList())))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.NOTCH_CONTROLS, base, base.copy(notchStyle = "notch")))

        // STAY_AWAKE
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.STAY_AWAKE, base, base.copy(counterValue = 5)))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.STAY_AWAKE, base, base.copy(stayAwake = base.stayAwake.copy(enabled = !base.stayAwake.enabled))))

        // NOTES
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.NOTES, base, base.copy(counterValue = 5)))
        val newNote = DeskNote("n-new", "New", "Body", false, 1L)
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.NOTES, base, base.copy(notes = listOf(newNote))))

        // PRODUCTIVITY
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.PRODUCTIVITY, base, base.copy(clock = base.clock.copy(second = 42))))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.PRODUCTIVITY, base, base.copy(counterValue = base.counterValue + 1)))

        // TELEMETRY_DASHBOARD always short-circuits true
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.TELEMETRY_DASHBOARD, base, base.copy(counterValue = 999)))
    }

    @Test
    fun `clearPreviewMocksOnConnect and reconcileAgentPromptsForStatus strip preview items while keeping live ones`() {
        val livePrompt = AgentPromptItem(
            promptId = "live-prompt-1",
            kind = AgentPromptKind.PERMISSION,
            clientName = "Claude",
            signerVerified = true,
            isScriptRunner = false,
            title = "Live",
            detail = "Run",
            commandPreview = null,
            choices = emptyList(),
            remainingSec = 60
        )
        val initial = DeskUiState(
            agentPrompts = DefaultDeskData.defaultAgentPrompts + livePrompt,
            activeToastNotification = DefaultDeskData.defaultNotifications.firstOrNull()
        )

        val cleaned = clearPreviewMocksOnConnect(initial)
        assertEquals(listOf(livePrompt), cleaned.agentPrompts)
        assertTrue(cleaned.notifications.isEmpty())
        assertTrue(cleaned.sessions.isEmpty())
        assertTrue(cleaned.audioMixer.channels.isEmpty())
        assertTrue(cleaned.peripheralBatteries.isEmpty())
        assertEquals(0, cleaned.sessionQuotaPercent)
        assertFalse(cleaned.isOnAir)

        assertEquals(
            initial.agentPrompts,
            reconcileAgentPromptsForStatus(initial.agentPrompts, ConnectionStatus.PREVIEW)
        )
        assertEquals(
            listOf(livePrompt),
            reconcileAgentPromptsForStatus(initial.agentPrompts, ConnectionStatus.CONNECTED)
        )
    }
}
