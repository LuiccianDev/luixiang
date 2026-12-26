package com.luixiang.deskdeck

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerDefaults
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.bridge.BridgeCommandAck
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.PcAudioMixerState
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.components.VolumeMixerCard
import com.luixiang.deskdeck.ui.pages.ControlDeckGaugesPage
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.pages.PcControlsAudioPage
import com.luixiang.deskdeck.ui.pages.ProductivityToolkitPage
import com.luixiang.deskdeck.ui.screens.DashboardScreenContent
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
class PagesLayoutRobolectricTest {

    @get:Rule
    val composeRule = createComposeRule()

    private fun verifyPageInBothOrientations(
        pageContent: @androidx.compose.runtime.Composable () -> Unit
    ) {
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    pageContent()
                }
            }
        }
        composeRule.waitForIdle()
    }

    private fun verifyPageLandscape(
        width: Dp = 840.dp,
        height: Dp = 400.dp,
        pageContent: @androidx.compose.runtime.Composable () -> Unit
    ) {
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = width, height = height)) {
                    pageContent()
                }
            }
        }
        composeRule.waitForIdle()
    }

    @Test
    fun productivityPage_portrait_rendersWithoutInfiniteScrollCrash() {
        val state = DeskUiState()
        verifyPageInBothOrientations {
            ProductivityToolkitPage(
                state = state,
                onAdjustCounter = {},
                onResetCounter = {},
                onStartQuickTimer = {},
                onToggleQuickTimer = {},
                onToggleStopwatch = {},
                onResetStopwatch = {}
            )
        }
        composeRule.onNode(hasTestTag("productivity_toolkit_page")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("add_task_button")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("today_task_t1")).assertDoesNotExist()
    }



    @Test
    fun homeOverviewPage_portrait_rendersCleanly() {
        val state = DeskUiState()
        verifyPageInBothOrientations {
            HomeOverviewPage(
                state = state,
                onPlayPause = {},
                onNext = {},
                onPrevious = {},
                onSeek = {},
                onVolumeChange = {},
                onToggleMute = {},
                onOpenSettings = {},
                onOpenCharts = {}
            )
        }
        composeRule.onNode(hasTestTag("home_hardware_health_strip")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("home_open_charts_btn")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("home_settings_icon_btn")).assertDoesNotExist()
    }

    @Test
    fun controlDeckGaugesPage_portrait_rendersCleanly() {
        val state = DeskUiState()
        verifyPageInBothOrientations {
            ControlDeckGaugesPage(
                state = state,
                onMacroClick = {},
                onMacroLongPress = {},
                onPlayPause = {},
                onNext = {},
                onPrevious = {},
                onToggleMute = {}
            )
        }
    }

    @Test
    fun dashboardPage_portrait_rendersCleanly() {
        val hostState = HostTelemetryUiState()
        verifyPageInBothOrientations {
            DashboardScreenContent(
                hostState = hostState,
                onToggleMonitorService = {},
                onRefreshNow = {},
                onUpdateThresholds = {}
            )
        }
        composeRule.onNode(hasTestTag("cpu_realtime_chart")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("dashboard_metric_RAM")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("ram_realtime_chart")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("dashboard_metric_GPU")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("gpu_realtime_chart")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("dashboard_metric_NET")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("network_realtime_chart")).performScrollTo().assertIsDisplayed()
    }



    @Test
    fun productivityPage_landscape_rendersCleanly() {
        val state = DeskUiState()
        verifyPageLandscape {
            ProductivityToolkitPage(
                state = state,
                onAdjustCounter = {},
                onResetCounter = {},
                onStartQuickTimer = {},
                onToggleQuickTimer = {},
                onToggleStopwatch = {},
                onResetStopwatch = {}
            )
        }
        composeRule.onNode(hasTestTag("productivity_toolkit_page")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("add_task_button")).assertDoesNotExist()
    }



    @Test
    fun dashboardSettingsPanel_hasNoThemeSwitcher() {
        val hostState = HostTelemetryUiState()

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    DashboardScreenContent(
                        hostState = hostState,
                        onToggleMonitorService = {},
                        onRefreshNow = {},
                        onUpdateThresholds = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dashboard_thresholds_toggle_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dashboard_theme_switcher")).assertDoesNotExist()
    }

    @Test
    fun bridgeSettingsDialog_showsThreeModulesWithoutDarkBadge() {
        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                    state = DeskUiState(),
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { _, _ -> },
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
        composeRule.onNode(hasTestTag("settings_oled_mode_badge")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("settings_tab_0")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_tab_1")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_tab_2")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_appearance_section")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("theme_mode_LIGHT")).assertDoesNotExist()
    }

    @Test
    fun deskDeckTheme_locksPorcelainLightOnlyPalette() {
        var observedSurface = androidx.compose.ui.graphics.Color.Unspecified
        var observedBg = androidx.compose.ui.graphics.Color.Unspecified
        var observedCta = androidx.compose.ui.graphics.Color.Unspecified
        var observedDock = androidx.compose.ui.graphics.Color.Unspecified

        composeRule.setContent {
            DeskDeckTheme {
                observedSurface = com.luixiang.deskdeck.ui.theme.DeskSurface
                observedBg = com.luixiang.deskdeck.ui.theme.DeskBackground
                observedCta = com.luixiang.deskdeck.ui.theme.OledCtaWhite
                observedDock = com.luixiang.deskdeck.ui.theme.FloatingDockSurface
                com.luixiang.deskdeck.ui.components.DeskCard(modifier = Modifier.size(120.dp)) {}
            }
        }
        composeRule.waitForIdle()
        assertEquals(com.luixiang.deskdeck.ui.theme.LightDeskSurface, observedSurface)
        assertEquals(com.luixiang.deskdeck.ui.theme.LightDeskBg, observedBg)
        assertEquals(com.luixiang.deskdeck.ui.theme.LightCtaCarbon, observedCta)
        assertEquals(com.luixiang.deskdeck.ui.theme.LightFloatingDockSurface, observedDock)
    }

    @Test
    fun pcControlsAudioPage_portrait_rendersAndConfirmsPowerAction() {
        var micToggled = false
        var selectedBrightness = -1
        var triggeredPower: PcPowerAction? = null

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    PcControlsAudioPage(
                        state = DeskUiState(),
                        onAppVolumeChange = { _, _ -> },
                        onToggleAppMute = {},
                        onMicVolumeChange = {},
                        onToggleMicMute = { micToggled = true },
                        onBrightnessChange = { selectedBrightness = it },
                        onTriggerPowerAction = { triggeredPower = it }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("pc_mic_mute_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertTrue(micToggled)

        composeRule.onNode(hasTestTag("brightness_preset_30")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals(30, selectedBrightness)

        composeRule.onNode(hasTestTag("power_action_SLEEP")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("power_confirm_dialog")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("power_confirm_btn")).performClick()
        composeRule.waitForIdle()
        assertEquals(PcPowerAction.SLEEP, triggeredPower)
    }

    @Test
    fun pcControlsAudioPage_landscape_rendersCleanly() {
        verifyPageLandscape {
            PcControlsAudioPage(
                state = DeskUiState(),
                onAppVolumeChange = { _, _ -> },
                onToggleAppMute = {},
                onMicVolumeChange = {},
                onToggleMicMute = {},
                onBrightnessChange = {},
                onTriggerPowerAction = {}
            )
        }
    }

    @Test
    fun controlDeckGaugesPage_switchesMacroProfile() {
        var selectedProfile = MacroProfileId.WORK
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    ControlDeckGaugesPage(
                        state = DeskUiState(activeMacroProfile = selectedProfile),
                        onMacroClick = {},
                        onMacroLongPress = {},
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onToggleMute = {},
                        onSelectMacroProfile = { selectedProfile = it }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("macro_profile_GAMING"))
        composeRule.onNode(hasTestTag("macro_profile_GAMING")).performClick()
        composeRule.waitForIdle()
        assertEquals(MacroProfileId.GAMING, selectedProfile)

        composeRule.onNode(hasTestTag("macro_profile_STREAMING")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_deck_grid"))
            .performScrollToNode(hasTestTag("macro_profile_WORK"))
        composeRule.onNode(hasTestTag("macro_profile_WORK")).performClick()
        composeRule.waitForIdle()
        assertEquals(MacroProfileId.WORK, selectedProfile)
    }



    @Test
    fun dashboardScreen_showsThermalThresholdBreachBanner() {
        val hotHostState = HostTelemetryUiState(
            telemetry = SystemTelemetry(
                cpuPercent = 40,
                cpuTempC = 89,
                gpuTempC = 84
            ),
            thresholds = AlertThresholds(
                alertsEnabled = true,
                cpuThresholdPercent = 85,
                ramThresholdPercent = 85,
                cpuTempThresholdC = 82,
                gpuTempThresholdC = 80
            )
        )
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    DashboardScreenContent(
                        hostState = hotHostState,
                        onToggleMonitorService = {},
                        onRefreshNow = {},
                        onUpdateThresholds = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("threshold_breach_banner")).assertIsDisplayed()
    }

    @Test
    fun volumeMixerCard_lightTheme_rendersSlidersAndTogglesMutes() {
        var micMutedToggled = false
        var lastMutedAppId: String? = null
        val mixer = PcAudioMixerState(
            micVolumePercent = 78,
            isMicMuted = false,
            channels = listOf(
                AppAudioChannel(id = "spotify", appName = "Spotify", iconKey = "music", volumePercent = 70),
                AppAudioChannel(id = "discord", appName = "Discord", iconKey = "chat", volumePercent = 90)
            )
        )

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    VolumeMixerCard(
                        mixer = mixer,
                        pcName = "WORKSTATION",
                        onAppVolumeChange = { _, _ -> },
                        onToggleAppMute = { lastMutedAppId = it },
                        onMicVolumeChange = {},
                        onToggleMicMute = { micMutedToggled = true },
                        scrollable = true
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("volume_mixer_card")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("volume_mixer_mic_section")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("pc_mic_slider")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("app_volume_spotify")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("app_volume_discord")).performScrollTo().assertIsDisplayed()

        composeRule.onNode(hasTestTag("pc_mic_mute_btn")).performClick()
        composeRule.waitForIdle()
        assertTrue(micMutedToggled)

        composeRule.onNode(hasTestTag("app_mute_spotify")).performScrollTo().performClick()
        composeRule.waitForIdle()
        assertEquals("spotify", lastMutedAppId)
        composeRule.onNode(hasTestTag("app_channel_row_discord")).performScrollTo().assertIsDisplayed()
    }

    @Test
    fun volumeMixerCard_emptyApps_rendersEmptyStateCleanly() {
        val emptyMixer = PcAudioMixerState(
            micVolumePercent = 64,
            isMicMuted = true,
            channels = emptyList()
        )
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 360.dp, height = 640.dp)) {
                    VolumeMixerCard(
                        mixer = emptyMixer,
                        pcName = "DESKTOP",
                        onAppVolumeChange = { _, _ -> },
                        onToggleAppMute = {},
                        onMicVolumeChange = {},
                        onToggleMicMute = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("volume_mixer_card")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("pc_mic_slider")).assertIsDisplayed()
    }

    @Test
    fun bridgeSettingsDialog_validatesLocalHostShowsAckAndSavesAutoReconnect() {
        var savedConfig: com.luixiang.deskdeck.data.model.BridgeConfig? = null
        val stateWithAck = DeskUiState(
            lastCommandAck = BridgeCommandAck(
                requestId = "abc123def456",
                commandType = "audio",
                ok = true,
                message = "Spotify: 72%"
            )
        )

        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                    state = stateWithAck,
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { cfg, _ -> savedConfig = cfg },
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

        composeRule.onNode(hasTestTag("bridge_security_banner")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("bridge_last_ack_card")).performScrollTo().assertIsDisplayed()

        // Toggle Auto-Reconnect off and save over USB
        composeRule.onNode(hasTestTag("auto_reconnect_switch")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("connect_pc_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()
        org.junit.Assert.assertEquals(false, savedConfig?.autoReconnect)

        // Switch to Wi-Fi LAN and enter a public IP -> Connect & Ping buttons must be disabled
        composeRule.onNode(hasTestTag("mode_WIFI_LAN")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("bridge_host_input")).performScrollTo().performTextClearance()
        composeRule.onNode(hasTestTag("bridge_host_input")).performTextInput("8.8.8.8")
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("connect_pc_btn")).performScrollTo().assertIsNotEnabled()
        composeRule.onNode(hasTestTag("test_bridge_btn")).performScrollTo().assertIsNotEnabled()
    }

    @Test
    fun quickDeckNavigatorDialog_isPurePagesSelectorWithoutDuplicates() {
        var selectedPage: com.luixiang.deskdeck.data.model.DeskPageId? = null
        var dismissedCount = 0

        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.QuickDeckNavigatorDialog(
                    pages = com.luixiang.deskdeck.data.model.DeskPageId.entries,
                    currentPageIndex = com.luixiang.deskdeck.data.model.DeskPageId.entries.lastIndex,
                    pcName = "WORKSTATION",
                    connectionStatus = com.luixiang.deskdeck.data.model.ConnectionStatus.PREVIEW,
                    onSelectPage = { selectedPage = it },
                    onDismiss = { dismissedCount += 1 }
                )
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("quick_navigator_dialog")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("quick_theme_mode_LIGHT")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("quick_hub_aurora_toggle")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("quick_hub_desk_mode_toggle")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("quick_hub_open_bridge_btn")).assertDoesNotExist()

        composeRule.onNode(hasTestTag("quick_jump_HOME")).performClick()
        composeRule.waitForIdle()
        assertEquals(com.luixiang.deskdeck.data.model.DeskPageId.HOME, selectedPage)
        assertEquals(1, dismissedCount)
    }

    @Test
    fun bridgeSettingsDialog_togglesQuickControlsVisibilitySwitch() {
        var quickControlsEnabled = true

        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                    state = DeskUiState(
                        config = com.luixiang.deskdeck.data.model.BridgeConfig(showBottomQuickControls = quickControlsEnabled)
                    ),
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { _, _ -> },
                    onDisconnect = {},
                    onTestHealth = {},
                    onResetMacros = {},
                    onAddMacroClick = {},
                    onToggleMonitorService = {},
                    onUpdateThresholds = {},
                    onSetShowBottomQuickControls = { quickControlsEnabled = it }
                )
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("settings_tab_2")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_quick_controls_switch")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_quick_controls_switch")).performClick()
        composeRule.waitForIdle()
        assertEquals(false, quickControlsEnabled)
    }

    @Test
    fun pagerSpringScaleAndFadeTransition_rendersAndTransitionsCleanly() {
        val pages = com.luixiang.deskdeck.data.model.DeskPageId.entries
        var requestedJump by mutableStateOf<Int?>(null)

        composeRule.setContent {
            DeskDeckTheme {
                val pagerState = rememberPagerState(
                    initialPage = 0,
                    pageCount = { pages.size }
                )
                val flingBehavior = PagerDefaults.flingBehavior(
                    state = pagerState,
                    snapAnimationSpec = com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults.silkySpringSpec()
                )
                LaunchedEffect(requestedJump) {
                    val target = requestedJump ?: return@LaunchedEffect
                    pagerState.animateScrollToPage(
                        page = target,
                        animationSpec = com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults.silkySpringSpec()
                    )
                }
                HorizontalPager(
                    state = pagerState,
                    beyondViewportPageCount = 0,
                    flingBehavior = flingBehavior,
                    modifier = Modifier.size(width = 360.dp, height = 640.dp)
                ) { pageIndex ->
                    Box(
                        modifier = Modifier
                            .size(width = 360.dp, height = 640.dp)
                            .graphicsLayer {
                                val offset = (pagerState.currentPage - pageIndex) +
                                    pagerState.currentPageOffsetFraction
                                val t = com.luixiang.deskdeck.ui.components.computePageTransitionTransform(
                                    offsetDistance = offset,
                                    motionEnabled = true
                                )
                                scaleX = t.scale
                                scaleY = t.scale
                                alpha = t.alpha
                            }
                            .testTag("pager_page_$pageIndex")
                    ) {}
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("pager_page_0")).assertIsDisplayed()

        requestedJump = 2
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("pager_page_2")).assertIsDisplayed()
    }

    @Test
    fun bridgeSettingsDialog_landscape_displaysMasterDetailAndSaveButton() {
        var saved = false
        var dismissed = false

        verifyPageLandscape(width = 840.dp, height = 380.dp) {
            com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                state = DeskUiState(),
                hostState = HostTelemetryUiState(),
                onDismiss = { dismissed = true },
                onSaveConfig = { _, _ -> saved = true },
                onDisconnect = {},
                onTestHealth = {},
                onResetMacros = {},
                onAddMacroClick = {},
                onToggleMonitorService = {},
                onUpdateThresholds = {}
            )
        }

        composeRule.onNode(hasTestTag("settings_tab_0")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_tab_1")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_tab_2")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("mode_USB_ADB")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("mode_WIFI_LAN")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("save_preferences_btn")).assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        assertTrue(saved)
        assertTrue(dismissed)
    }

    @Test
    fun bridgeSettingsDialog_closeButton_animatesOutAndCallsOnDismiss() {
        var dismissed = false

        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                    state = DeskUiState(),
                    hostState = HostTelemetryUiState(),
                    onDismiss = { dismissed = true },
                    onSaveConfig = { _, _ -> },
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
        composeRule.onNode(hasTestTag("bridge_settings_dialog")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("close_settings_btn")).performClick()
        composeRule.waitForIdle()
        assertTrue(dismissed)
    }

    @Test
    fun pagerBottomDock_opensSettingsInPortraitAndLandscapeRail() {
        var settingsClicks = 0
        var verticalRail by mutableStateOf(false)
        composeRule.setContent {
            DeskDeckTheme {
                Box(
                    modifier = Modifier.size(
                        width = if (verticalRail) 80.dp else 412.dp,
                        height = if (verticalRail) 380.dp else 100.dp
                    )
                ) {
                    com.luixiang.deskdeck.ui.PagerBottomDock(
                        pages = com.luixiang.deskdeck.data.model.DeskPageId.entries,
                        currentPageIndexProvider = { 0 },
                        showQuickControls = true,
                        availableWidth = if (verticalRail) 80.dp else 412.dp,
                        horizontalPadding = if (verticalRail) 4.dp else 16.dp,
                        verticalPadding = 8.dp,
                        onOpenQuickHub = {},
                        onOpenSettings = { settingsClicks += 1 },
                        onJumpToPageIndex = {},
                        isVerticalRail = verticalRail,
                        isSettingsOpen = verticalRail
                    )
                }
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dock_open_settings")).assertIsDisplayed().performClick()
        assertEquals(1, settingsClicks)

        verticalRail = true
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dock_open_settings")).assertIsDisplayed().performClick()
        assertEquals(2, settingsClicks)
    }

    @Test
    fun bridgeSettingsDialog_workspaceTabCreatesCustomDeckProfileWithChosenPreset() {
        var createdName = ""
        var createdPreset: com.luixiang.deskdeck.data.model.DeckProfilePreset? = null
        var createdMacros: List<com.luixiang.deskdeck.data.model.MacroButton> = emptyList()

        composeRule.setContent {
            DeskDeckTheme {
                com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog(
                    state = DeskUiState(),
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { _, _ -> },
                    onDisconnect = {},
                    onTestHealth = {},
                    onResetMacros = {},
                    onAddMacroClick = {},
                    onToggleMonitorService = {},
                    onUpdateThresholds = {},
                    onCreateCustomProfile = { name, preset, macros ->
                        createdName = name
                        createdPreset = preset
                        createdMacros = macros
                    }
                )
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("settings_tab_1")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_deck_profiles_section")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("settings_create_profile_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("deck_profile_editor_dialog")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("profile_name_input")).performTextInput("Focus AI")
        composeRule.onNode(hasTestTag("profile_preset_WORK")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("save_custom_profile_btn")).performScrollTo().performClick()
        composeRule.waitForIdle()

        assertEquals("Focus AI", createdName)
        assertEquals(com.luixiang.deskdeck.data.model.DeckProfilePreset.WORK, createdPreset)
        assertTrue(createdMacros.any { it.payload == "warp" })
        assertTrue(createdMacros.any { it.payload == "antigravity" })
        assertTrue(createdMacros.any { it.payload == "whatsapp" })
    }
}
