package com.luixiang.deskdeck.data.preferences

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AutomationRule
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.DeskTask
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileDeck
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.squareup.moshi.Moshi
import com.squareup.moshi.Types
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withContext

private val Context.deskDataStore: DataStore<Preferences> by preferencesDataStore(name = "deskdeck_prefs")

/**
 * Shared preferences repository backed by DataStore + [SecureTokenVault].
 *
 * Uses a process-wide singleton via [getInstance] with lazily initialized Moshi adapters and
 * [Dispatchers.IO] execution for all deserialization/serialization so zero reflection or disk I/O
 * runs on the Android Main thread during cold launch or navigation.
 */
class DeskPreferencesRepository internal constructor(
    context: Context,
    private val customTokenVault: SecureTokenVault? = null
) {

    constructor(context: Context) : this(context, null)

    private val appContext = context.applicationContext

    companion object {
        private const val CURRENT_PAGES_SCHEMA_VERSION = 4
        internal const val CURRENT_MACROS_SCHEMA_VERSION = 2
        private const val STARTUP_PREFS_NAME = "luixiang_startup_prefs"
        private const val KEY_CACHED_SPLASH_STYLE = "splash_style"

        @Volatile
        private var instance: DeskPreferencesRepository? = null

        fun getInstance(context: Context): DeskPreferencesRepository {
            return instance ?: synchronized(this) {
                instance ?: DeskPreferencesRepository(context.applicationContext).also {
                    instance = it
                }
            }
        }

        /**
         * Reads the cached splash style from SharedPreferences. Prefer [readCachedSplashStyleAsync]
         * from UI/Activity paths so disk I/O never runs on the Main thread.
         */
        fun readCachedSplashStyle(context: Context): AppSplashStyle {
            val raw = runCatching {
                context.applicationContext
                    .getSharedPreferences(STARTUP_PREFS_NAME, Context.MODE_PRIVATE)
                    .getString(KEY_CACHED_SPLASH_STYLE, null)
            }.getOrNull()
            return raw?.let { name ->
                AppSplashStyle.entries.firstOrNull { it.name == name }
            } ?: AppSplashStyle.EDITORIAL_FULL_BLEED
        }

        /**
         * Offloads the SharedPreferences splash style read to [Dispatchers.IO] so cold start
         * does not trigger StrictMode disk-read violations on the Main thread.
         */
        suspend fun readCachedSplashStyleAsync(context: Context): AppSplashStyle =
            withContext(Dispatchers.IO) {
                readCachedSplashStyle(context)
            }

        internal fun cacheSplashStyle(context: Context, style: AppSplashStyle) {
            runCatching {
                context.applicationContext
                    .getSharedPreferences(STARTUP_PREFS_NAME, Context.MODE_PRIVATE)
                    .edit()
                    .putString(KEY_CACHED_SPLASH_STYLE, style.name)
                    .apply()
            }
        }
    }

    internal val tokenVault: SecureTokenVault by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        customTokenVault ?: SecureTokenVault(appContext)
    }

    private val moshi: Moshi by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        Moshi.Builder().build()
    }

    private val configAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter(BridgeConfig::class.java)
    }
    private val thresholdsAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter(AlertThresholds::class.java)
    }
    private val macroListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<MacroButton>>(
            Types.newParameterizedType(List::class.java, MacroButton::class.java)
        )
    }
    private val macroProfileDeckListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<MacroProfileDeck>>(
            Types.newParameterizedType(List::class.java, MacroProfileDeck::class.java)
        )
    }
    private val customDeckProfileListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<CustomDeckProfile>>(
            Types.newParameterizedType(List::class.java, CustomDeckProfile::class.java)
        )
    }
    private val taskListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<DeskTask>>(
            Types.newParameterizedType(List::class.java, DeskTask::class.java)
        )
    }
    private val ruleListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<AutomationRule>>(
            Types.newParameterizedType(List::class.java, AutomationRule::class.java)
        )
    }
    private val noteListAdapter by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        moshi.adapter<List<DeskNote>>(
            Types.newParameterizedType(List::class.java, DeskNote::class.java)
        )
    }

    private object Keys {
        val BRIDGE_CONFIG = stringPreferencesKey("bridge_config_json")
        val ALERT_THRESHOLDS = stringPreferencesKey("alert_thresholds_json")
        val MACROS = stringPreferencesKey("macros_json")
        val MACRO_PROFILES = stringPreferencesKey("macro_profiles_json")
        val MACROS_SCHEMA_VERSION = intPreferencesKey("macros_schema_version")
        val CUSTOM_DECK_PROFILES = stringPreferencesKey("custom_deck_profiles_json")
        val ACTIVE_CUSTOM_PROFILE_ID = stringPreferencesKey("active_custom_profile_id")
        val ACTIVE_MACRO_PROFILE = stringPreferencesKey("active_macro_profile")
        val ACTIVE_POWER_PROFILE = stringPreferencesKey("active_power_profile")
        val TODAY_TASKS = stringPreferencesKey("today_tasks_json")
        val DEVOPS_TASKS = stringPreferencesKey("devops_tasks_json")
        val RULES = stringPreferencesKey("rules_json")
        val NOTES = stringPreferencesKey("notes_json")
        val STAY_AWAKE_MINUTES = intPreferencesKey("stay_awake_minutes")
        val COUNTER = intPreferencesKey("counter_value")
    }

    val bridgeConfigFlow: Flow<BridgeConfig> = combine(
        appContext.deskDataStore.data
            .map { prefs -> prefs[Keys.BRIDGE_CONFIG] }
            .distinctUntilChanged(),
        tokenVault.tokenFlow
    ) { rawJson, vaultToken ->
        val raw = rawJson?.let { json ->
            runCatching { configAdapter.fromJson(json) }.getOrNull()
        } ?: BridgeConfig(pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION)
        val effectiveToken = vaultToken.ifBlank { raw.authToken }
        migrateBridgeConfig(raw.copy(authToken = effectiveToken))
    }
        .distinctUntilChanged()
        .flowOn(Dispatchers.IO)

    private fun migrateBridgeConfig(config: BridgeConfig): BridgeConfig {
        if (config.pagesSchemaVersion >= CURRENT_PAGES_SCHEMA_VERSION) return config
        val updatedPages = config.enabledPages.toMutableList()
        updatedPages.removeAll { it == DeskPageId.PRODUCTIVITY.name }
        if (!updatedPages.contains(DeskPageId.MUSIC.name)) {
            val homeIdx = updatedPages.indexOf(DeskPageId.HOME.name)
            val insertAt = if (homeIdx >= 0) homeIdx + 1 else 0
            updatedPages.add(insertAt.coerceAtMost(updatedPages.size), DeskPageId.MUSIC.name)
        }
        if (!updatedPages.contains(DeskPageId.PC_CONTROLS.name)) {
            val deckIdx = updatedPages.indexOf(DeskPageId.DECK_GAUGES.name)
            val insertAt = if (deckIdx >= 0) deckIdx + 1 else updatedPages.size.coerceAtMost(4)
            updatedPages.add(insertAt, DeskPageId.PC_CONTROLS.name)
        }
        val v12Pages = listOf(DeskPageId.AGENTS_NOTCH, DeskPageId.NOTCH_CONTROLS, DeskPageId.STAY_AWAKE, DeskPageId.NOTES)
        var insertCursor = updatedPages.indexOf(DeskPageId.PC_CONTROLS.name)
            .let { if (it >= 0) it + 1 else updatedPages.size }
        v12Pages.forEach { page ->
            if (!updatedPages.contains(page.name)) {
                updatedPages.add(insertCursor.coerceAtMost(updatedPages.size), page.name)
                insertCursor++
            }
        }
        return config.copy(
            enabledPages = updatedPages,
            pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION
        )
    }

    val alertThresholdsFlow: Flow<AlertThresholds> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.ALERT_THRESHOLDS] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { thresholdsAdapter.fromJson(it) }.getOrNull() } ?: AlertThresholds()
        }
        .distinctUntilChanged()
        .flowOn(Dispatchers.IO)

    val activeMacroProfileFlow: Flow<MacroProfileId> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.ACTIVE_MACRO_PROFILE] }
        .distinctUntilChanged()
        .map { name ->
            MacroProfileId.entries.firstOrNull { it.name == name } ?: MacroProfileId.WORK
        }
        .flowOn(Dispatchers.IO)

    val activePowerProfileFlow: Flow<PowerProfilePreset> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.ACTIVE_POWER_PROFILE] }
        .distinctUntilChanged()
        .map { name ->
            PowerProfilePreset.fromWire(name) ?: PowerProfilePreset.PERFORMANCE
        }
        .flowOn(Dispatchers.IO)

    val macroProfilesFlow: Flow<Map<MacroProfileId, List<MacroButton>>> = appContext.deskDataStore.data
        .map { prefs ->
            Triple(
                prefs[Keys.MACRO_PROFILES],
                prefs[Keys.MACROS],
                prefs[Keys.MACROS_SCHEMA_VERSION] ?: 1
            )
        }
        .distinctUntilChanged()
        .map { (profilesJson, legacyJson, schemaVersion) ->
            val storedDecks = profilesJson?.let { json ->
                runCatching { macroProfileDeckListAdapter.fromJson(json) }.getOrNull()
            }
            val resolved = if (!storedDecks.isNullOrEmpty()) {
                val map = DefaultDeskData.defaultMacrosByProfile.toMutableMap()
                storedDecks.forEach { deck ->
                    map[deck.profileId] = deck.macros
                }
                map
            } else {
                val legacyWorkMacros = legacyJson?.let { json ->
                    runCatching { macroListAdapter.fromJson(json) }.getOrNull()
                }
                DefaultDeskData.defaultMacrosByProfile.toMutableMap().apply {
                    if (!legacyWorkMacros.isNullOrEmpty()) {
                        put(MacroProfileId.WORK, legacyWorkMacros)
                    }
                }
            }
            if (schemaVersion < CURRENT_MACROS_SCHEMA_VERSION) {
                resolved[MacroProfileId.WORK] = migrateWorkMacrosV2(
                    resolved[MacroProfileId.WORK] ?: DefaultDeskData.defaultMacros
                )
            }
            resolved
        }
        .flowOn(Dispatchers.IO)

    val customDeckProfilesFlow: Flow<List<CustomDeckProfile>> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.CUSTOM_DECK_PROFILES] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { customDeckProfileListAdapter.fromJson(it) }.getOrNull() }
                ?: emptyList()
        }
        .flowOn(Dispatchers.IO)

    val activeCustomProfileIdFlow: Flow<String?> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.ACTIVE_CUSTOM_PROFILE_ID]?.takeIf { it.isNotBlank() } }
        .distinctUntilChanged()
        .flowOn(Dispatchers.IO)

    val todayTasksFlow: Flow<List<DeskTask>> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.TODAY_TASKS] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { taskListAdapter.fromJson(it) }.getOrNull() }
                ?: DefaultDeskData.defaultTodayTasks
        }
        .flowOn(Dispatchers.IO)

    val devOpsTasksFlow: Flow<List<DeskTask>> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.DEVOPS_TASKS] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { taskListAdapter.fromJson(it) }.getOrNull() }
                ?: DefaultDeskData.defaultDevOpsTasks
        }
        .flowOn(Dispatchers.IO)

    val rulesFlow: Flow<List<AutomationRule>> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.RULES] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { ruleListAdapter.fromJson(it) }.getOrNull() }
                ?: DefaultDeskData.defaultRules
        }
        .flowOn(Dispatchers.IO)

    val notesFlow: Flow<List<DeskNote>> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.NOTES] }
        .distinctUntilChanged()
        .map { json ->
            json?.let { runCatching { noteListAdapter.fromJson(it) }.getOrNull() }
                ?: DefaultDeskData.defaultNotes
        }
        .flowOn(Dispatchers.IO)

    val stayAwakeMinutesFlow: Flow<Int> = appContext.deskDataStore.data
        .map { prefs -> (prefs[Keys.STAY_AWAKE_MINUTES] ?: 60).coerceIn(15, 240) }
        .distinctUntilChanged()
        .flowOn(Dispatchers.IO)

    val counterFlow: Flow<Int> = appContext.deskDataStore.data
        .map { prefs -> prefs[Keys.COUNTER] ?: 0 }
        .distinctUntilChanged()
        .flowOn(Dispatchers.IO)

    suspend fun saveBridgeConfig(config: BridgeConfig) = withContext(Dispatchers.IO) {
        tokenVault.saveToken(config.authToken)
        cacheSplashStyle(appContext, config.splashStyle)
        // Strip plaintext Bearer token before persisting non-secret config to DataStore
        val sanitized = config.copy(
            authToken = "",
            pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION
        )
        val encoded = configAdapter.toJson(sanitized)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.BRIDGE_CONFIG] = encoded
        }
    }

    suspend fun saveBridgeDisplayPrefs(config: BridgeConfig) = withContext(Dispatchers.IO) {
        // Persist UI/display preferences without touching Android Keystore.
        cacheSplashStyle(appContext, config.splashStyle)
        val sanitized = config.copy(
            authToken = "",
            pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION
        )
        val encoded = configAdapter.toJson(sanitized)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.BRIDGE_CONFIG] = encoded
        }
    }

    /**
     * Persists a host-provisioned per-device credential returned in `hello_ack`:
     * encrypts [deviceToken] into [SecureTokenVault] (AES-256-GCM / Android Keystore)
     * and stores only the non-secret [deviceId] in DataStore while clearing any
     * ephemeral pairing session ID and stripping plaintext token fields.
     */
    suspend fun persistProvisionedDeviceCredentials(
        deviceId: String,
        deviceToken: String
    ) = withContext(Dispatchers.IO) {
        val trimmedToken = deviceToken.trim()
        if (trimmedToken.isEmpty()) return@withContext
        tokenVault.saveToken(trimmedToken)
        val trimmedId = deviceId.trim()
        appContext.deskDataStore.edit { prefs ->
            val existing = prefs[Keys.BRIDGE_CONFIG]?.let { json ->
                runCatching { configAdapter.fromJson(json) }.getOrNull()
            } ?: BridgeConfig(pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION)
            val updated = existing.copy(
                deviceId = trimmedId.ifEmpty { existing.deviceId },
                authToken = "",
                pairingSessionId = "",
                pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION
            )
            prefs[Keys.BRIDGE_CONFIG] = configAdapter.toJson(updated)
        }
    }

    /**
     * Clears persisted device credentials after the desktop host revokes this device.
     */
    suspend fun clearRevokedCredentials() = withContext(Dispatchers.IO) {
        tokenVault.saveToken("")
        appContext.deskDataStore.edit { prefs ->
            val existing = prefs[Keys.BRIDGE_CONFIG]?.let { json ->
                runCatching { configAdapter.fromJson(json) }.getOrNull()
            } ?: BridgeConfig(pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION)
            val updated = existing.copy(
                deviceId = "",
                authToken = "",
                pairingSessionId = "",
                pagesSchemaVersion = CURRENT_PAGES_SCHEMA_VERSION
            )
            prefs[Keys.BRIDGE_CONFIG] = configAdapter.toJson(updated)
        }
    }

    suspend fun saveAlertThresholds(thresholds: AlertThresholds) = withContext(Dispatchers.IO) {
        val encoded = thresholdsAdapter.toJson(thresholds)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.ALERT_THRESHOLDS] = encoded
        }
    }

    suspend fun saveActiveMacroProfile(profileId: MacroProfileId) = withContext(Dispatchers.IO) {
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.ACTIVE_MACRO_PROFILE] = profileId.name
        }
    }

    suspend fun saveActivePowerProfile(preset: PowerProfilePreset) = withContext(Dispatchers.IO) {
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.ACTIVE_POWER_PROFILE] = preset.name
        }
    }

    suspend fun saveMacroProfiles(profiles: Map<MacroProfileId, List<MacroButton>>) = withContext(Dispatchers.IO) {
        val decks = MacroProfileId.entries.map { id ->
            MacroProfileDeck(
                profileId = id,
                macros = profiles[id] ?: DefaultDeskData.defaultMacrosByProfile[id].orEmpty()
            )
        }
        val encoded = macroProfileDeckListAdapter.toJson(decks)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.MACRO_PROFILES] = encoded
            prefs[Keys.MACROS_SCHEMA_VERSION] = CURRENT_MACROS_SCHEMA_VERSION
        }
    }

    suspend fun saveCustomDeckProfiles(profiles: List<CustomDeckProfile>) = withContext(Dispatchers.IO) {
        val encoded = customDeckProfileListAdapter.toJson(profiles)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.CUSTOM_DECK_PROFILES] = encoded
        }
    }

    suspend fun saveActiveCustomProfileId(profileId: String?) = withContext(Dispatchers.IO) {
        appContext.deskDataStore.edit { prefs ->
            if (profileId.isNullOrBlank()) {
                prefs.remove(Keys.ACTIVE_CUSTOM_PROFILE_ID)
            } else {
                prefs[Keys.ACTIVE_CUSTOM_PROFILE_ID] = profileId
            }
        }
    }

    suspend fun saveTodayTasks(tasks: List<DeskTask>) = withContext(Dispatchers.IO) {
        val encoded = taskListAdapter.toJson(tasks)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.TODAY_TASKS] = encoded
        }
    }

    suspend fun saveDevOpsTasks(tasks: List<DeskTask>) = withContext(Dispatchers.IO) {
        val encoded = taskListAdapter.toJson(tasks)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.DEVOPS_TASKS] = encoded
        }
    }

    suspend fun saveRules(rules: List<AutomationRule>) = withContext(Dispatchers.IO) {
        val encoded = ruleListAdapter.toJson(rules)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.RULES] = encoded
        }
    }

    suspend fun saveNotes(notes: List<DeskNote>) = withContext(Dispatchers.IO) {
        val encoded = noteListAdapter.toJson(notes)
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.NOTES] = encoded
        }
    }

    suspend fun saveStayAwakeMinutes(minutes: Int) = withContext(Dispatchers.IO) {
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.STAY_AWAKE_MINUTES] = minutes.coerceIn(15, 240)
        }
    }

    suspend fun saveCounter(value: Int) = withContext(Dispatchers.IO) {
        appContext.deskDataStore.edit { prefs ->
            prefs[Keys.COUNTER] = value
        }
    }
}

/**
 * Pure, non-destructive migration appending Warp, Antigravity, and WhatsApp launchers to an
 * existing Work deck if they are not already present by id or payload.
 */
internal fun migrateWorkMacrosV2(existing: List<MacroButton>): List<MacroButton> {
    val existingIds = existing.map { it.id.lowercase() }.toSet()
    val existingPayloads = existing.map { it.payload.trim().lowercase() }.toSet()
    val missing = DefaultDeskData.coreAppLauncherMacros.filterNot { candidate ->
        existingIds.contains(candidate.id.lowercase()) ||
            existingPayloads.contains(candidate.payload.trim().lowercase())
    }
    return if (missing.isEmpty()) existing else existing + missing
}
