package com.luixiang.deskdeck

import android.app.Application
import android.util.Base64
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.preferences.SecureTokenVault
import com.luixiang.deskdeck.data.preferences.TokenCipher
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.data.telemetry.TelemetrySamplePayload
import com.luixiang.deskdeck.ui.components.ControlCardCategory
import com.luixiang.deskdeck.ui.components.DeskControlCardItem
import com.luixiang.deskdeck.ui.components.SlimProgressBar
import com.luixiang.deskdeck.ui.components.UtilizationArcGauge
import com.luixiang.deskdeck.ui.components.buildDynamicControlCards
import com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.AiryDeskSpacing
import com.luixiang.deskdeck.ui.theme.AiryLandscapeDeskSpacing
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.ui.theme.LocaleContextHelper
import com.luixiang.deskdeck.ui.theme.FallbackDarkDeskPalette
import com.luixiang.deskdeck.ui.theme.FallbackLightDeskPalette
import com.luixiang.deskdeck.ui.theme.LocalDeskColors
import com.luixiang.deskdeck.ui.theme.LocalDeskSpacing
import com.luixiang.deskdeck.ui.theme.deskSpacingForHeight
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.service.HostMonitorService
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.ClockSnapshot
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.DeskViewModel
import com.luixiang.deskdeck.viewmodel.HostMonitorSettingsState
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel
import com.luixiang.deskdeck.viewmodel.areUiStatesEquivalentForPage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class PerformanceAndAnrOptimizationTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun preferencesRepository_isProcessSingleton_andSecureTokenVaultCachesRepeatedDecrypts() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val first = DeskPreferencesRepository.getInstance(app)
        val second = DeskPreferencesRepository.getInstance(app)
        assertSame(first, second)

        val fakeCipher = object : TokenCipher {
            override fun encrypt(plainText: String): String =
                "AKSv1:" + Base64.encodeToString(plainText.toByteArray(Charsets.UTF_8), Base64.NO_WRAP)

            override fun decrypt(stored: String): String =
                String(Base64.decode(stored.removePrefix("AKSv1:"), Base64.NO_WRAP), Charsets.UTF_8)
        }
        val vault = SecureTokenVault(app, fakeCipher)
        val encoded = fakeCipher.encrypt("secret-bridge-token")

        val r1 = vault.decryptWithCache(encoded)
        val r2 = vault.decryptWithCache(encoded)
        val r3 = vault.decryptWithCache(encoded)

        assertEquals("secret-bridge-token", r1)
        assertEquals("secret-bridge-token", r2)
        assertEquals("secret-bridge-token", r3)
        assertEquals(1, vault.decryptInvocationCount.get())
    }

    @Test
    fun deskViewModel_stopwatchLoopHasZeroIdleWakeups_andTelemetryPublishesWithoutTouchingSlowFlows() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vm = DeskViewModel(app)

        // Stopwatch is paused by default -> zero 100ms wakeups while idle
        assertFalse(vm.uiState.value.stopwatch.isRunning)
        assertEquals(0, vm.stopwatchLoopWakeups.get())

        val beforeAppearance = vm.appearanceState.value
        val beforeBridge = vm.bridgeSettingsState.value

        HostTelemetryRepository.publishSample(
            TelemetrySamplePayload(cpuPercent = 47, ramUsedGb = 14.2f, ramTotalGb = 32f)
        )

        val afterTelemetry = HostTelemetryRepository.telemetry.value
        assertEquals(47, afterTelemetry.cpuPercent)
        assertTrue(afterTelemetry.cpuHistory.isNotEmpty())
        assertEquals(beforeAppearance, vm.appearanceState.value)
        assertEquals(beforeBridge, vm.bridgeSettingsState.value)
    }

    @Test
    fun deskDeckTheme_locksOledDarkPaletteWithoutUnnecessaryRecompositions() {
        var darkTheme by mutableStateOf(true)
        var unrelatedTick by mutableIntStateOf(0)
        var observedIsDark = true
        var observedBackground = androidx.compose.ui.graphics.Color.Unspecified

        composeRule.setContent {
            DeskDeckTheme(darkTheme = darkTheme) {
                observedIsDark = LocalDeskColors.current.isDark
                observedBackground = LocalDeskColors.current.background
                Text(
                    text = "tick=$unrelatedTick dark=$observedIsDark",
                    modifier = Modifier.testTag("theme_probe")
                )
            }
        }
        composeRule.waitForIdle()
        assertTrue(observedIsDark)
        assertEquals(com.luixiang.deskdeck.ui.theme.DarkDeskBg, observedBackground)

        // Advancing an unrelated 1s tick keeps OLED dark palette intact
        unrelatedTick = 1
        composeRule.waitForIdle()
        assertTrue(observedIsDark)
        composeRule.onNode(hasTestTag("theme_probe")).assertTextContains("tick=1 dark=true")

        // Switching darkTheme=false transitions cleanly to Ivory Light Mode
        darkTheme = false
        composeRule.waitForIdle()
        org.junit.Assert.assertFalse(observedIsDark)
        assertEquals(com.luixiang.deskdeck.ui.theme.LightDeskBg, observedBackground)
        composeRule.onNode(hasTestTag("theme_probe")).assertTextContains("dark=false", substring = true)
    }

    @Test
    fun bridgeSettingsDialog_preservesUnsavedEditsAcrossThemeSwitchAndTabSwitches() {
        var bridgeState by mutableStateOf(
            BridgeSettingsUiState(
                config = BridgeConfig(
                    mode = ConnectionMode.WIFI_LAN,
                    host = "192.168.1.42",
                    authToken = "initial-token",
                    themeMode = AppThemeMode.DARK
                )
            )
        )
        var savedConfig: BridgeConfig? = null

        composeRule.setContent {
            DeskDeckTheme(darkTheme = bridgeState.config.themeMode != AppThemeMode.LIGHT) {
                BridgeSettingsDialog(
                    bridgeState = bridgeState,
                    hostSettings = HostMonitorSettingsState(),
                    onDismiss = {},
                    onSaveConfig = { cfg, _ -> savedConfig = cfg },
                    onDisconnect = {},
                    onTestHealth = {},
                    onResetMacros = {},
                    onAddMacroClick = {},
                    onToggleMonitorService = {},
                    onUpdateThresholds = {},
                    onSetThemeMode = { mode ->
                        bridgeState = bridgeState.copy(config = bridgeState.config.copy(themeMode = mode))
                    }
                )
            }
        }
        composeRule.waitForIdle()

        // Theme badge is shown in header
        composeRule.onNode(hasTestTag("settings_oled_mode_badge")).assertIsDisplayed()

        // Edit host and token without saving yet
        composeRule.onNode(hasTestTag("bridge_host_input")).performTextClearance()
        composeRule.onNode(hasTestTag("bridge_host_input")).performTextInput("192.168.1.88")
        composeRule.onNode(hasTestTag("bridge_token_input")).performScrollTo().performTextClearance()
        composeRule.onNode(hasTestTag("bridge_token_input")).performTextInput("unsaved-live-token")
        composeRule.waitForIdle()

        // Switch to Preferences tab, toggle Light Mode live, and return to Connection tab
        composeRule.onNode(hasTestTag("settings_tab_1")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_appearance_section")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("theme_mode_LIGHT")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_tab_0")).performClick()
        composeRule.waitForIdle()

        // Verify unsaved edits were NOT wiped by live Light Mode switch or tab navigation
        composeRule.onNode(hasTestTag("bridge_host_input")).assertTextContains("192.168.1.88")
        // SEC-M12: Token field is masked by default; reveal toggle exposes the preserved unsaved edit.
        composeRule.onNode(androidx.compose.ui.test.hasContentDescription("Show token"))
            .performScrollTo()
            .performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("bridge_token_input")).assertTextContains("unsaved-live-token")
        composeRule.onNode(hasTestTag("mode_USB_ADB")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("connect_pc_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()

        assertEquals("192.168.1.88", savedConfig?.host)
        assertEquals("unsaved-live-token", savedConfig?.authToken)
        assertEquals(AppThemeMode.LIGHT, savedConfig?.themeMode)
    }

    @Test
    fun homeOverviewPage_portraitRendersLightweightLyricsPanelCleanly() {
        val state = DeskUiState(
            media = MediaState(
                title = "Midnight Circuit",
                artist = "Neon Harbor",
                lyrics = listOf("Line 1", "Line 2", "Line 3", "Line 4", "Line 5"),
                activeLyricIndex = 2
            )
        )

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                CompositionLocalProvider(LocalDeskSpacing provides deskSpacingForHeight(820.dp)) {
                    Box(modifier = Modifier.size(width = 412.dp, height = 820.dp)) {
                        HomeOverviewPage(
                            state = state,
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
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("status_bridge_strip")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("media_play_pause_button")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("media_volume_slider")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("media_lyrics_panel")).performScrollTo().assertIsDisplayed()
        assertEquals(DeskPageId.entries.size - 1, state.activePages.size)
        assertFalse(state.activePages.contains(DeskPageId.PRODUCTIVITY))
    }

    @Test
    fun deskSpacingTokens_selectAiryPortraitAndLandscapeProfilesByHeight() {
        val portrait = deskSpacingForHeight(820.dp)
        val landscape = deskSpacingForHeight(400.dp)

        assertEquals(AiryDeskSpacing, portrait)
        assertEquals(AiryLandscapeDeskSpacing, landscape)
        assertTrue(portrait.screenHorizontal > landscape.screenHorizontal)
        assertTrue(portrait.cardPadding > landscape.cardPadding)
        assertTrue(portrait.bottomScrollPadding > landscape.bottomScrollPadding)
    }

    @Test
    fun deskViewModel_clockLoopSuspendsInBackgroundWhenIdle_andResumesForActiveTimers() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vm = DeskViewModel(app)

        vm.setAppForeground(true)
        assertTrue(vm.isClockLoopActive())

        // Backgrounded & disconnected with no active timers -> loop suspends completely
        vm.setAppForeground(false)
        assertFalse(vm.isClockLoopActive())

        // Starting Focus timer keeps local countdown alive while backgrounded
        vm.toggleFocusTimer()
        assertTrue(vm.isClockLoopActive())
        vm.toggleFocusTimer()
        assertFalse(vm.isClockLoopActive())

        // Starting Stay Awake keeps countdown alive while backgrounded
        vm.toggleStayAwake()
        assertTrue(vm.isClockLoopActive())
        vm.toggleStayAwake()
        assertFalse(vm.isClockLoopActive())

        // Returning to foreground resumes the clock loop immediately
        vm.setAppForeground(true)
        assertTrue(vm.isClockLoopActive())
    }

    @Test
    fun hostTelemetryViewModel_settingsState_stripsVolatileLatencyAndTimestampTicks() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vm = HostTelemetryViewModel(app)

        HostTelemetryRepository.updateStatus(
            isRunning = true,
            transportMode = TelemetryTransportMode.WEBSOCKET,
            latencyMs = 12L,
            detail = "Live WebSocket"
        )
        val firstSnapshot = vm.settingsState.value
        assertNull(firstSnapshot.monitorStatus.latencyMs)
        assertEquals(0L, firstSnapshot.monitorStatus.lastUpdatedMs)

        // Updating only latency & timestamp must keep settingsState structurally identical
        HostTelemetryRepository.updateStatus(
            isRunning = true,
            transportMode = TelemetryTransportMode.WEBSOCKET,
            latencyMs = 28L,
            detail = "Live WebSocket"
        )
        val secondSnapshot = vm.settingsState.value
        assertEquals(firstSnapshot, secondSnapshot)
    }

    @Test
    fun hostMonitorService_notificationSummary_deduplicatesIdenticalMetrics() {
        val sampleA = SystemTelemetry(cpuPercent = 34, cpuTempC = 54, ramUsedGb = 16.0f, ramTotalGb = 32.0f)
        val sampleSame = sampleA.copy(pingMs = 19)
        val sampleDifferent = sampleA.copy(cpuPercent = 35)

        val textA = HostMonitorService.formatOngoingNotificationSummary(
            telemetry = sampleA,
            mode = TelemetryTransportMode.WEBSOCKET,
            pcName = "LUIXIANG-PC"
        )
        val textSame = HostMonitorService.formatOngoingNotificationSummary(
            telemetry = sampleSame,
            mode = TelemetryTransportMode.WEBSOCKET,
            pcName = "LUIXIANG-PC"
        )
        val textDifferent = HostMonitorService.formatOngoingNotificationSummary(
            telemetry = sampleDifferent,
            mode = TelemetryTransportMode.WEBSOCKET,
            pcName = "LUIXIANG-PC"
        )

        assertEquals(textA, textSame)
        assertNotEquals(textA, textDifferent)
    }

    @Test
    fun deskViewModel_areUiStatesEquivalentForPage_isolatesClockAndMediaSeekTicks() {
        val base = DeskUiState(
            clock = ClockSnapshot(hour24 = 20, minute = 31, second = 10),
            media = MediaState(title = "Track A", artist = "Artist", positionSec = 10)
        )
        val clockTickOnly = base.copy(
            clock = base.clock.copy(second = 11)
        )
        val mediaSeekOnly = base.copy(
            media = base.media.copy(positionSec = 11)
        )

        val telemetryTickOnly = base.copy(
            telemetry = base.telemetry.copy(cpuPercent = (base.telemetry.cpuPercent + 7) % 100)
        )

        // 1s clock ticks are isolated via leaf clockProvider on HOME / PRODUCTIVITY
        // and ignored completely on non-clock pages like DECK_GAUGES / NOTES / PC_CONTROLS
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.HOME, base, clockTickOnly))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, clockTickOnly))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.PRODUCTIVITY, base, clockTickOnly))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.NOTES, base, clockTickOnly))

        // Control Deck and HOME both isolate 1s media seek and telemetry ticks (HOME via leaf providers)
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, mediaSeekOnly))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.HOME, base, mediaSeekOnly))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.HOME, base, telemetryTickOnly))

        // Real page-relevant edits still propagate
        val changedOnAir = base.copy(isOnAir = !base.isOnAir)
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.DECK_GAUGES, base, changedOnAir))

        // Canonical ownership checks after 8-page deduplication:
        // 1. PRODUCTIVITY ignores todayTasks edits; PC_CONTROLS observes mic mute
        val changedTasks = base.copy(todayTasks = emptyList())
        val changedMic = base.copy(audioMixer = base.audioMixer.copy(isMicMuted = !base.audioMixer.isMicMuted))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.PRODUCTIVITY, base, changedTasks))
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.PC_CONTROLS, base, changedMic))

        // 2. AGENTS_NOTCH owns sessions & prompts (quota ring removed); NOTCH_CONTROLS owns notchStyle
        val changedQuota = base.copy(sessionQuotaPercent = (base.sessionQuotaPercent + 10) % 100)
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.AGENTS_NOTCH, base, changedQuota))
        val changedNotchStyle = base.copy(notchStyle = "island")
        assertFalse(areUiStatesEquivalentForPage(DeskPageId.NOTCH_CONTROLS, base, changedNotchStyle))
        assertTrue(areUiStatesEquivalentForPage(DeskPageId.STAY_AWAKE, base, changedQuota))
    }

    @Test
    fun hostTelemetryRepository_publishSample_keepsBoundedHistoryWindow() {
        repeat(35) { index ->
            HostTelemetryRepository.publishSample(
                TelemetrySamplePayload(
                    cpuPercent = 20 + (index % 50),
                    ramUsedGb = 8f + (index % 8),
                    ramTotalGb = 32f
                )
            )
        }
        val latest = HostTelemetryRepository.telemetry.value
        assertEquals(30, latest.cpuHistory.size)
        assertEquals(30, latest.ramHistory.size)
    }

    @Test
    fun slimProgressBar_andUtilizationArcGauge_renderInDrawPhaseWithoutErrors() {
        var barProgress by mutableStateOf(0.45f)
        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 220.dp, height = 140.dp)) {
                    SlimProgressBar(
                        progress = barProgress,
                        color = AccentCyan,
                        modifier = Modifier.testTag("slim_progress_probe")
                    )
                    UtilizationArcGauge(
                        progress = barProgress,
                        accentColor = AccentCyan,
                        modifier = Modifier
                            .size(72.dp)
                            .testTag("arc_gauge_probe")
                    ) {
                        Text("45%")
                    }
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("slim_progress_probe")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("arc_gauge_probe")).assertIsDisplayed()

        barProgress = 0.85f
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("slim_progress_probe")).assertIsDisplayed()
    }

    @Test
    fun buildDynamicControlCards_filtersWithoutConstructingExcludedCategories() {
        val state = DeskUiState()
        val macrosOnly = buildDynamicControlCards(state, ControlCardCategory.MACROS)
        assertEquals(state.macros.size, macrosOnly.size)
        assertTrue(macrosOnly.all { it is DeskControlCardItem.MacroTriggerCard })

        val togglesOnly = buildDynamicControlCards(state, ControlCardCategory.TOGGLES)
        assertTrue(togglesOnly.isNotEmpty())
        assertTrue(togglesOnly.all { it is DeskControlCardItem.LiveToggleCard })
        assertTrue(togglesOnly.none { it is DeskControlCardItem.MacroTriggerCard })
    }

    @Test
    fun editorialVioletPalette_harmonizesLightAndDarkModesWithWcagContrastAndDistinctTelemetry() {
        fun contrastRatio(a: Color, b: Color): Float {
            val l1 = maxOf(a.luminance(), b.luminance())
            val l2 = minOf(a.luminance(), b.luminance())
            return (l1 + 0.05f) / (l2 + 0.05f)
        }

        val light = FallbackLightDeskPalette
        val dark = FallbackDarkDeskPalette

        // Primary active accents are Violet/Lavender (blue-dominant, never acid lime / olive green)
        assertTrue("Light active accent should be violet-dominant", light.activeLime.blue > light.activeLime.green)
        assertTrue("Light ink accent should be violet-dominant", light.activeLimeInk.blue > light.activeLimeInk.green)
        assertTrue("Dark active accent should be lavender-dominant", dark.activeLime.blue > dark.activeLime.green)

        // WCAG AA+ contrast on active pills, switches, and primary accent buttons in both modes
        assertTrue("Light active pill contrast >= 4.5", contrastRatio(light.activeLime, light.onActiveLime) >= 4.5f)
        assertTrue("Light accent button contrast >= 4.5", contrastRatio(light.accentCyan, light.onAccent) >= 4.5f)
        assertTrue("Light ink on white surface >= 4.5", contrastRatio(light.activeLimeInk, light.surface) >= 4.5f)
        assertTrue("Dark active pill contrast >= 7.0", contrastRatio(dark.activeLime, dark.onActiveLime) >= 7.0f)
        assertTrue("Dark ink on smoked glass >= 7.0", contrastRatio(dark.activeLimeInk, dark.surface) >= 7.0f)

        // CPU (Platinum), RAM (Lavender), GPU (Orchid), and Alert (Coral) are all visually distinct
        assertEquals(
            4,
            setOf(light.telemetryPlatinum, light.telemetryLavender, light.telemetryOrchid, light.accentCoral).size
        )
        assertEquals(
            4,
            setOf(dark.telemetryPlatinum, dark.telemetryLavender, dark.telemetryOrchid, dark.accentCoral).size
        )

        // Subtle cool mint for OK status (never yellow-olive where red exceeds blue)
        assertTrue("Light OK mint should be cool sage/jade, not olive", light.accentGreen.blue >= light.accentGreen.red)
        assertTrue("Dark OK mint should be cool soft mint, not yellow-lime", dark.accentGreen.blue >= dark.accentGreen.red)
        assertTrue("Light OK mint contrast on white >= 4.5", contrastRatio(light.accentGreen, light.surface) >= 4.5f)
    }

    @Test
    fun localeContextHelper_switchesLanguageLiveWhilePreservingBaseContext() {
        var language by mutableStateOf(AppLanguage.ENGLISH)

        composeRule.setContent {
            val baseContext = LocalContext.current
            val (localizedContext, localizedConfig) = remember(baseContext, language) {
                LocaleContextHelper.wrapActivityContext(baseContext, language)
            }
            if (language == AppLanguage.SPANISH) {
                assertTrue(localizedContext is android.content.ContextWrapper)
                assertEquals(baseContext, (localizedContext as android.content.ContextWrapper).baseContext)
            }
            CompositionLocalProvider(
                LocalContext provides localizedContext,
                LocalConfiguration provides localizedConfig
            ) {
                DeskDeckTheme(darkTheme = true) {
                    Text(
                        text = stringResource(R.string.language_mode_label),
                        modifier = Modifier.testTag("language_label_probe")
                    )
                }
            }
        }

        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("language_label_probe")).assertTextContains("Language")

        language = AppLanguage.SPANISH
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("language_label_probe")).assertTextContains("Idioma")

        language = AppLanguage.ENGLISH
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("language_label_probe")).assertTextContains("Language")
    }

    @Test
    fun deskViewModel_dateCacheAndValidationErrorsRespondToLanguageSwitch() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vm = com.luixiang.deskdeck.viewmodel.DeskViewModel(app)

        vm.setAppLanguage(AppLanguage.ENGLISH)
        val enDate = vm.uiState.value.clock.dateFormatted
        val enMonth = vm.uiState.value.clock.monthYearLabel

        vm.setAppLanguage(AppLanguage.SPANISH)
        val esDate = vm.uiState.value.clock.dateFormatted
        val esMonth = vm.uiState.value.clock.monthYearLabel

        assertEquals(AppLanguage.SPANISH, vm.appearanceState.value.language)
        assertTrue(
            "Expected localized date/month to differ between EN ($enDate / $enMonth) and ES ($esDate / $esMonth)",
            enDate != esDate || enMonth != esMonth
        )

        val esWrapped = LocaleContextHelper.wrapServiceContext(app, AppLanguage.SPANISH)
        val enWrapped = LocaleContextHelper.wrapServiceContext(app, AppLanguage.ENGLISH)
        assertEquals(
            "El puerto debe estar entre 1 y 65535.",
            com.luixiang.deskdeck.ui.localizedValidationReason(esWrapped, "InvalidPort", "fallback")
        )
        assertEquals(
            "Port must be between 1 and 65535.",
            com.luixiang.deskdeck.ui.localizedValidationReason(enWrapped, "InvalidPort", "fallback")
        )
    }
}
