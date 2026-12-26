package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskTask
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.model.StayAwakeState
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID

/**
 * Coordinates macro profiles, power plans, Luixiang v1.2 features (agents, stay awake, notes,
 * notch controls, shelf push), local tasks, automation rules, and OBS state.
 */
internal class DeskMacrosAndNotesCoordinator(
    private val scope: CoroutineScope,
    private val uiState: MutableStateFlow<DeskUiState>,
    private val prefsRepo: DeskPreferencesRepository,
    private val bridgeClient: DeskDeckClient,
    private val ensureCapability: (capability: String, label: String) -> Boolean,
    private val showFeedback: (String) -> Unit,
    private val toggleMute: () -> Unit,
    private val toggleMicMute: () -> Unit
) {

    // --- Stream Deck Macro Profiles & Power Profile ---

    fun selectMacroProfile(profileId: MacroProfileId) {
        val deck = uiState.value.macroProfiles[profileId]
            ?: DefaultDeskData.defaultMacrosByProfile[profileId]
            ?: DefaultDeskData.defaultMacros
        uiState.update {
            it.copy(
                activeMacroProfile = profileId,
                activeCustomProfileId = null,
                macros = deck
            )
        }
        scope.launch {
            prefsRepo.saveActiveCustomProfileId(null)
            prefsRepo.saveActiveMacroProfile(profileId)
            showFeedback("Switched to ${profileId.label} macro profile")
        }
    }

    fun selectCustomDeckProfile(profileId: String) {
        val profile = uiState.value.customDeckProfiles.firstOrNull { it.id == profileId } ?: return
        uiState.update {
            it.copy(
                activeCustomProfileId = profile.id,
                macros = profile.macros
            )
        }
        scope.launch {
            prefsRepo.saveActiveCustomProfileId(profile.id)
            showFeedback("Switched to ${profile.name} profile")
        }
    }

    fun createCustomDeckProfile(
        name: String,
        preset: DeckProfilePreset,
        macros: List<MacroButton>
    ) {
        val cleanName = name.trim().ifEmpty { "Custom" }
        val iconKey = when (preset) {
            DeckProfilePreset.WORK -> "work"
            DeckProfilePreset.GAMING -> "game"
            DeckProfilePreset.CUSTOM -> "spark"
        }
        val profile = CustomDeckProfile(
            id = "custom_${UUID.randomUUID().toString().take(8)}",
            name = cleanName,
            preset = preset,
            iconKey = iconKey,
            macros = macros
        )
        val updated = uiState.value.customDeckProfiles + profile
        uiState.update {
            it.copy(
                customDeckProfiles = updated,
                activeCustomProfileId = profile.id,
                macros = profile.macros
            )
        }
        scope.launch {
            prefsRepo.saveCustomDeckProfiles(updated)
            prefsRepo.saveActiveCustomProfileId(profile.id)
            showFeedback("Created profile \"$cleanName\" (${macros.size} keys)")
        }
    }

    fun deleteCustomDeckProfile(profileId: String) {
        val existing = uiState.value.customDeckProfiles.firstOrNull { it.id == profileId } ?: return
        val updated = uiState.value.customDeckProfiles.filterNot { it.id == profileId }
        val deletingActive = uiState.value.activeCustomProfileId == profileId
        val fallbackMacros = uiState.value.macroProfiles[MacroProfileId.WORK]
            ?: DefaultDeskData.defaultMacros
        uiState.update {
            if (deletingActive) {
                it.copy(
                    customDeckProfiles = updated,
                    activeCustomProfileId = null,
                    activeMacroProfile = MacroProfileId.WORK,
                    macros = fallbackMacros
                )
            } else {
                it.copy(customDeckProfiles = updated)
            }
        }
        scope.launch {
            prefsRepo.saveCustomDeckProfiles(updated)
            if (deletingActive) {
                prefsRepo.saveActiveCustomProfileId(null)
                prefsRepo.saveActiveMacroProfile(MacroProfileId.WORK)
            }
            showFeedback("Deleted profile \"${existing.name}\"")
        }
    }

    fun selectPowerProfile(preset: PowerProfilePreset) {
        uiState.update { state ->
            if (state.activePowerProfile == preset) state else state.copy(activePowerProfile = preset)
        }
        scope.launch {
            prefsRepo.saveActivePowerProfile(preset)
            val sent = bridgeClient.sendPowerProfileCommand(uiState.value.config, preset)
            val note = if (sent) {
                "Power plan set to ${preset.label} on ${uiState.value.config.pcName}"
            } else {
                "Power plan: ${preset.label} (Preview)"
            }
            showFeedback(note)
        }
    }

    fun triggerMacro(macro: MacroButton, onOpenSettings: () -> Unit) {
        if (macro.payload == "open_settings") {
            onOpenSettings()
            return
        }
        if (macro.actionType == MacroActionType.MEDIA && macro.payload == "toggle_mute") {
            toggleMute()
        }
        if (macro.payload == "toggle_mic") {
            toggleMicMute()
        }
        scope.launch {
            if (!ensureCapability(BridgeCapabilities.NOTCH_CONTROLS, "Notch Controls")) return@launch
            val sent = bridgeClient.sendMacroAction(uiState.value.config, macro)
            val note = if (sent) {
                "Sent to ${uiState.value.config.pcName}: ${macro.label}"
            } else {
                "Macro triggered (Preview): ${macro.label} -> ${macro.payload}"
            }
            showFeedback(note)
        }
    }

    fun saveMacro(macro: MacroButton) {
        scope.launch {
            val customId = uiState.value.activeCustomProfileId
            val customTarget = customId?.let { id ->
                uiState.value.customDeckProfiles.firstOrNull { it.id == id }
            }
            if (customTarget != null) {
                val exists = customTarget.macros.any { it.id == macro.id }
                val updatedDeck = if (exists) {
                    customTarget.macros.map { if (it.id == macro.id) macro else it }
                } else {
                    customTarget.macros + macro
                }
                val updatedCustom = uiState.value.customDeckProfiles.map {
                    if (it.id == customTarget.id) it.copy(macros = updatedDeck) else it
                }
                uiState.update { it.copy(customDeckProfiles = updatedCustom, macros = updatedDeck) }
                prefsRepo.saveCustomDeckProfiles(updatedCustom)
                showFeedback("Saved \"${macro.label}\" in ${customTarget.name} profile")
                return@launch
            }
            val profile = uiState.value.activeMacroProfile
            val current = uiState.value.macros
            val exists = current.any { it.id == macro.id }
            val updatedDeck = if (exists) {
                current.map { if (it.id == macro.id) macro else it }
            } else {
                current + macro
            }
            val updatedProfiles = uiState.value.macroProfiles.toMutableMap().apply {
                put(profile, updatedDeck)
            }
            uiState.update { it.copy(macroProfiles = updatedProfiles, macros = updatedDeck) }
            prefsRepo.saveMacroProfiles(updatedProfiles)
            showFeedback("Saved \"${macro.label}\" in ${profile.label} profile")
        }
    }

    fun deleteMacro(macroId: String) {
        scope.launch {
            val customId = uiState.value.activeCustomProfileId
            val customTarget = customId?.let { id ->
                uiState.value.customDeckProfiles.firstOrNull { it.id == id }
            }
            if (customTarget != null) {
                val updatedDeck = customTarget.macros.filterNot { it.id == macroId }
                val updatedCustom = uiState.value.customDeckProfiles.map {
                    if (it.id == customTarget.id) it.copy(macros = updatedDeck) else it
                }
                uiState.update { it.copy(customDeckProfiles = updatedCustom, macros = updatedDeck) }
                prefsRepo.saveCustomDeckProfiles(updatedCustom)
                showFeedback("Removed macro from ${customTarget.name} profile")
                return@launch
            }
            val profile = uiState.value.activeMacroProfile
            val updatedDeck = uiState.value.macros.filterNot { it.id == macroId }
            val updatedProfiles = uiState.value.macroProfiles.toMutableMap().apply {
                put(profile, updatedDeck)
            }
            uiState.update { it.copy(macroProfiles = updatedProfiles, macros = updatedDeck) }
            prefsRepo.saveMacroProfiles(updatedProfiles)
            showFeedback("Removed macro from ${profile.label} profile")
        }
    }

    fun resetDefaultMacros() {
        scope.launch {
            val customId = uiState.value.activeCustomProfileId
            val customTarget = customId?.let { id ->
                uiState.value.customDeckProfiles.firstOrNull { it.id == id }
            }
            if (customTarget != null) {
                val defaults = when (customTarget.preset) {
                    DeckProfilePreset.WORK -> DefaultDeskData.defaultMacros
                    DeckProfilePreset.GAMING -> DefaultDeskData.gamingMacros
                    DeckProfilePreset.CUSTOM -> DefaultDeskData.coreAppLauncherMacros
                }
                val updatedCustom = uiState.value.customDeckProfiles.map {
                    if (it.id == customTarget.id) it.copy(macros = defaults) else it
                }
                uiState.update { it.copy(customDeckProfiles = updatedCustom, macros = defaults) }
                prefsRepo.saveCustomDeckProfiles(updatedCustom)
                showFeedback("Restored ${customTarget.name} deck")
                return@launch
            }
            val profile = uiState.value.activeMacroProfile
            val defaults = DefaultDeskData.defaultMacrosByProfile[profile] ?: DefaultDeskData.defaultMacros
            val updatedProfiles = uiState.value.macroProfiles.toMutableMap().apply {
                put(profile, defaults)
            }
            uiState.update { it.copy(macroProfiles = updatedProfiles, macros = defaults) }
            prefsRepo.saveMacroProfiles(updatedProfiles)
            showFeedback("Restored default ${profile.label} deck")
        }
    }

    fun focusSession(session: AgentSession) {
        scope.launch {
            val macro = MacroButton(
                id = "session_${session.id}",
                label = session.name,
                iconKey = "terminal",
                accent = MacroAccent.SLATE,
                actionType = MacroActionType.SYSTEM,
                payload = "focus_session:${session.name}"
            )
            bridgeClient.sendMacroAction(uiState.value.config, macro)
            showFeedback("Focused session: ${session.name}")
        }
    }

    // --- Luixiang Desktop v1.2 Features: Agents, Stay Awake, Notes, Notch & Shelf ---

    fun replyToAgentPrompt(
        promptId: String,
        decision: AgentPromptDecision,
        choiceLabel: String? = null
    ) {
        val current = uiState.value.agentPrompts.firstOrNull { it.promptId == promptId } ?: return
        if (current.isSubmitting) return

        uiState.update { state ->
            state.copy(
                agentPrompts = state.agentPrompts.map {
                    if (it.promptId == promptId) it.copy(isSubmitting = true) else it
                }
            )
        }

        scope.launch {
            val sent = bridgeClient.sendAgentReply(
                config = uiState.value.config,
                promptId = promptId,
                decision = decision,
                choiceLabel = choiceLabel
            )
            uiState.update { state ->
                state.copy(
                    agentPrompts = state.agentPrompts.filterNot { it.promptId == promptId }
                )
            }
            val label = choiceLabel ?: decision.wireValue.replace('_', ' ')
            showFeedback(
                if (sent) "Sent agent reply: $label"
                else "Agent reply (Preview): $label"
            )
        }
    }

    fun setStayAwakeDuration(minutes: Int) {
        val clamped = minutes.coerceIn(15, 240)
        uiState.update { state ->
            val cur = state.stayAwake
            state.copy(
                stayAwake = cur.copy(
                    durationMinutes = clamped,
                    remainingSeconds = if (cur.enabled) cur.remainingSeconds else clamped * 60
                )
            )
        }
        scope.launch {
            prefsRepo.saveStayAwakeMinutes(clamped)
            if (uiState.value.stayAwake.enabled) {
                bridgeClient.sendStayAwakeSet(uiState.value.config, enabled = true, durationMinutes = clamped)
            }
        }
    }

    fun toggleStayAwake() {
        val cur = uiState.value.stayAwake
        val nextEnabled = !cur.enabled
        val mins = cur.durationMinutes.coerceIn(15, 240)
        uiState.update { state ->
            state.copy(
                stayAwake = StayAwakeState(
                    enabled = nextEnabled,
                    durationMinutes = mins,
                    remainingSeconds = mins * 60
                )
            )
        }
        scope.launch {
            val sent = bridgeClient.sendStayAwakeSet(uiState.value.config, nextEnabled, mins)
            val msg = if (nextEnabled) "Stay Awake active (${mins}m)" else "Stay Awake stopped"
            showFeedback(if (sent) msg else "$msg (Preview)")
        }
    }

    fun upsertNote(noteId: String?, title: String, body: String, pinned: Boolean) {
        val cleanTitle = title.trim().ifEmpty { "Quick Note" }
        val cleanBody = body.trim()
        val id = noteId?.takeIf { it.isNotBlank() } ?: UUID.randomUUID().toString().take(8)
        val note = DeskNote(
            noteId = id,
            title = cleanTitle,
            body = cleanBody,
            pinned = pinned,
            updatedAtMs = System.currentTimeMillis()
        )
        val updated = sortDeskNotes(uiState.value.notes.filterNot { it.noteId == id } + note)
        uiState.update { it.copy(notes = updated) }
        scope.launch {
            prefsRepo.saveNotes(updated)
            val sent = bridgeClient.sendNoteUpsert(uiState.value.config, note)
            showFeedback(if (sent) "Synced note \"$cleanTitle\"" else "Saved note \"$cleanTitle\" (Preview)")
        }
    }

    fun toggleNotePin(noteId: String) {
        val target = uiState.value.notes.firstOrNull { it.noteId == noteId } ?: return
        val toggled = target.copy(pinned = !target.pinned, updatedAtMs = System.currentTimeMillis())
        val updated = sortDeskNotes(uiState.value.notes.map { if (it.noteId == noteId) toggled else it })
        uiState.update { it.copy(notes = updated) }
        scope.launch {
            prefsRepo.saveNotes(updated)
            bridgeClient.sendNoteUpsert(uiState.value.config, toggled)
        }
    }

    fun deleteNote(noteId: String) {
        val target = uiState.value.notes.firstOrNull { it.noteId == noteId }
        val updated = uiState.value.notes.filterNot { it.noteId == noteId }
        uiState.update { it.copy(notes = updated) }
        scope.launch {
            prefsRepo.saveNotes(updated)
            val sent = if (target != null) {
                bridgeClient.sendNoteUpsert(
                    uiState.value.config,
                    target.copy(updatedAtMs = System.currentTimeMillis()),
                    deleted = true
                )
            } else {
                false
            }
            showFeedback(if (sent) "Deleted note on PC" else "Removed local note")
        }
    }

    fun triggerNotchControl(action: NotchControlAction, viewId: String? = null) {
        scope.launch {
            val sent = bridgeClient.sendNotchControl(uiState.value.config, action, viewId)
            showFeedback(
                if (sent) "Notch: ${action.label}"
                else "Notch: ${action.label} (Preview)"
            )
        }
    }

    fun pushQuickShelfItem(kind: String, title: String, content: String) {
        val cleanContent = content.trim()
        if (cleanContent.isEmpty()) return
        val cleanTitle = title.trim().ifEmpty { if (kind == "link") "Shared Link" else "Shared Snippet" }
        scope.launch {
            val sent = bridgeClient.sendShelfPush(uiState.value.config, kind, cleanTitle, cleanContent)
            showFeedback(
                if (sent) "Sent to Luixiang Shelf: $cleanTitle"
                else "Queued for Luixiang Shelf (Preview): $cleanTitle"
            )
        }
    }

    fun handleSharedText(subject: String?, content: String?) {
        val clean = content?.trim().orEmpty()
        if (clean.isEmpty()) return
        val label = subject?.trim()?.takeIf { it.isNotEmpty() }
            ?: if (clean.startsWith("http://", ignoreCase = true) ||
                clean.startsWith("https://", ignoreCase = true)
            ) "Shared Link" else "Shared Text"
        // SEC-H3: Never auto-send unconfirmed external ACTION_SEND intents; stage for explicit user tap.
        uiState.update { it.copy(pendingShelfDraft = clean) }
        showFeedback("Review in Shelf before sending: $label")
    }

    fun clearPendingShelfDraft() {
        uiState.update { if (it.pendingShelfDraft != null) it.copy(pendingShelfDraft = null) else it }
    }

    // --- Tasks, Rules & Studio On-Air ---

    fun toggleTodayTask(taskId: String) {
        scope.launch {
            val updated = uiState.value.todayTasks.map {
                if (it.id == taskId) it.copy(isDone = !it.isDone) else it
            }
            prefsRepo.saveTodayTasks(updated)
        }
    }

    fun addTodayTask(title: String) {
        val clean = title.trim()
        if (clean.isEmpty()) return
        scope.launch {
            val updated = uiState.value.todayTasks + DeskTask(
                id = UUID.randomUUID().toString(),
                title = clean,
                isDone = false
            )
            prefsRepo.saveTodayTasks(updated)
        }
    }

    fun toggleDevOpsTask(taskId: String) {
        scope.launch {
            val updated = uiState.value.devOpsTasks.map { task ->
                if (task.id == taskId) {
                    val nowDone = !task.isDone
                    task.copy(
                        isDone = nowDone,
                        tag = if (nowDone) "done" else "today",
                        accentKey = if (nowDone) "green" else "amber"
                    )
                } else task
            }
            prefsRepo.saveDevOpsTasks(updated)
        }
    }

    fun toggleRule(ruleId: String) {
        scope.launch {
            var toggledState = false
            val updated = uiState.value.rules.map { rule ->
                if (rule.id == ruleId) {
                    toggledState = !rule.isActive
                    rule.copy(isActive = toggledState)
                } else rule
            }
            prefsRepo.saveRules(updated)
            if (uiState.value.hasCapability(BridgeCapabilities.NOTCH_CONTROLS)) {
                bridgeClient.sendRuleToggle(uiState.value.config, ruleId, toggledState)
            }
        }
    }

    fun toggleRulesPaused() {
        uiState.update { it.copy(rulesPaused = !it.rulesPaused) }
    }

    fun toggleOnAir() {
        if (!ensureCapability(BridgeCapabilities.NOTCH_CONTROLS, "Notch Controls")) return
        val next = !uiState.value.isOnAir
        uiState.update {
            it.copy(
                isOnAir = next,
                onAirSubtitle = if (next) "OBS live" else "OBS standby"
            )
        }
        scope.launch {
            bridgeClient.sendObsToggle(uiState.value.config, next)
        }
    }
}
