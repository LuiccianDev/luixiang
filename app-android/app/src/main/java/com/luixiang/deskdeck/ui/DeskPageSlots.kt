package com.luixiang.deskdeck.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import com.luixiang.deskdeck.ui.pages.AgentsNotchPage
import com.luixiang.deskdeck.ui.pages.NotchControlsPage
import com.luixiang.deskdeck.ui.pages.ControlDeckGaugesPage
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.pages.MusicFocusOverlay
import com.luixiang.deskdeck.ui.pages.NotesSyncPage
import com.luixiang.deskdeck.ui.pages.PcControlsAudioPage
import com.luixiang.deskdeck.ui.pages.ProductivityToolkitPage
import com.luixiang.deskdeck.ui.pages.StayAwakePage
import com.luixiang.deskdeck.ui.screens.DashboardScreen
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.DeskViewModel
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel

@Composable
internal fun DeskPageSlot(
    pageId: DeskPageId,
    viewModel: DeskViewModel,
    hostTelemetryViewModel: HostTelemetryViewModel,
    bridgeSettings: BridgeSettingsUiState,
    thresholds: AlertThresholds,
    isPageActive: Boolean,
    onOpenSettings: () -> Unit,
    onEditMacro: (MacroButton) -> Unit,
    onNavigateToPage: (DeskPageId) -> Unit,
    onToggleMonitorService: () -> Unit,
    onOpenMusicFocus: () -> Unit = {}
) {
    when (pageId) {
        DeskPageId.TELEMETRY_DASHBOARD -> DashboardScreen(
            hostTelemetryViewModel = hostTelemetryViewModel,
            onToggleMonitorService = onToggleMonitorService,
            themeMode = bridgeSettings.config.themeMode,
            onSetThemeMode = viewModel::setThemeMode
        )

        else -> DeskStatePageSlot(
            pageId = pageId,
            viewModel = viewModel,
            thresholds = thresholds,
            isPageActive = isPageActive,
            onOpenSettings = onOpenSettings,
            onEditMacro = onEditMacro,
            onNavigateToPage = onNavigateToPage,
            onOpenMusicFocus = onOpenMusicFocus
        )
    }
}

@Composable
private fun DeskStatePageSlot(
    pageId: DeskPageId,
    viewModel: DeskViewModel,
    thresholds: AlertThresholds,
    isPageActive: Boolean,
    onOpenSettings: () -> Unit,
    onEditMacro: (MacroButton) -> Unit,
    onNavigateToPage: (DeskPageId) -> Unit,
    onOpenMusicFocus: () -> Unit = {}
) {
    val state by remember(viewModel, pageId) {
        viewModel.observePageState(pageId)
    }.collectAsStateWithLifecycle(initialValue = viewModel.uiState.value)

    when (pageId) {
        DeskPageId.HOME -> HomeOverviewPage(
            state = state,
            onPlayPause = viewModel::togglePlayPause,
            onNext = viewModel::skipNextTrack,
            onPrevious = viewModel::skipPrevTrack,
            onSeek = viewModel::seekMedia,
            onVolumeChange = viewModel::setVolume,
            onToggleMute = viewModel::toggleMute,
            onOpenSettings = onOpenSettings,
            onOpenCharts = { onNavigateToPage(DeskPageId.TELEMETRY_DASHBOARD) },
            onSelectOutputDevice = viewModel::selectAudioOutputDevice,
            onOpenMusicFocus = { onNavigateToPage(DeskPageId.MUSIC) },
            clockProvider = {
                val liveClock by viewModel.clockState.collectAsStateWithLifecycle()
                liveClock
            },
            mediaProvider = {
                val liveMedia by viewModel.mediaState.collectAsStateWithLifecycle()
                liveMedia
            },
            telemetryProvider = {
                val liveTelemetry by viewModel.telemetryState.collectAsStateWithLifecycle()
                liveTelemetry
            }
        )

        DeskPageId.MUSIC -> MusicFocusOverlay(
            media = state.media,
            showLyricsSupport = state.hasCapability(BridgeCapabilities.MEDIA_LYRICS),
            onPlayPause = viewModel::togglePlayPause,
            onNext = viewModel::skipNextTrack,
            onPrevious = viewModel::skipPrevTrack,
            onSeek = viewModel::seekMedia,
            onVolumeChange = viewModel::setVolume,
            onToggleMute = viewModel::toggleMute,
            onSelectOutputDevice = viewModel::selectAudioOutputDevice,
            onClose = { onNavigateToPage(DeskPageId.HOME) }
        )

        DeskPageId.DECK_GAUGES -> ControlDeckGaugesPage(
            state = state,
            onSelectMacroProfile = viewModel::selectMacroProfile,
            onSelectPowerProfile = viewModel::selectPowerProfile,
            onMacroClick = { macro ->
                viewModel.triggerMacro(macro, onOpenSettings)
            },
            onMacroLongPress = onEditMacro,
            onPlayPause = viewModel::togglePlayPause,
            onNext = viewModel::skipNextTrack,
            onPrevious = viewModel::skipPrevTrack,
            onToggleMute = viewModel::toggleMute,
            onToggleMicMute = viewModel::toggleMicMute,
            onToggleOnAir = viewModel::toggleOnAir,
            onTriggerPowerAction = viewModel::triggerPowerAction,
            onOpenBridgeSettings = onOpenSettings,
            onRetryReconnect = viewModel::retryBridgeNow,
            thresholds = thresholds,
            onOpenTelemetry = { onNavigateToPage(DeskPageId.TELEMETRY_DASHBOARD) },
            animationsEnabled = isPageActive
        )

        DeskPageId.PC_CONTROLS -> PcControlsAudioPage(
            state = state,
            onAppVolumeChange = viewModel::setAppChannelVolume,
            onToggleAppMute = viewModel::toggleAppChannelMute,
            onMicVolumeChange = viewModel::setMicVolume,
            onToggleMicMute = viewModel::toggleMicMute,
            onBrightnessChange = viewModel::setDisplayBrightness,
            onTriggerPowerAction = viewModel::triggerPowerAction,
            onMasterVolumeChange = viewModel::setMasterVolume,
            onToggleMasterMute = viewModel::toggleMute
        )

        DeskPageId.AGENTS_NOTCH -> AgentsNotchPage(
            state = state,
            onReplyAgentPrompt = viewModel::replyToAgentPrompt,
            onTriggerNotchControl = viewModel::triggerNotchControl,
            onPushShelfItem = viewModel::pushQuickShelfItem,
            onSessionClick = viewModel::focusSession
        )

        DeskPageId.NOTCH_CONTROLS -> NotchControlsPage(
            state = state,
            onTriggerNotchControl = viewModel::triggerNotchControl,
            onPushShelfItem = viewModel::pushQuickShelfItem,
            onConsumePendingShelfDraft = viewModel::clearPendingShelfDraft
        )

        DeskPageId.STAY_AWAKE -> StayAwakePage(
            state = state,
            onSetDurationMinutes = viewModel::setStayAwakeDuration,
            onToggleStayAwake = viewModel::toggleStayAwake,
            onToggleFocus = viewModel::toggleFocusTimer,
            onResetFocus = viewModel::resetFocusTimer,
            onSkipFocus = viewModel::skipFocusTimer
        )

        DeskPageId.NOTES -> NotesSyncPage(
            state = state,
            onUpsertNote = viewModel::upsertNote,
            onTogglePin = viewModel::toggleNotePin,
            onDeleteNote = viewModel::deleteNote
        )

        DeskPageId.PRODUCTIVITY -> ProductivityToolkitPage(
            state = state,
            onAdjustCounter = viewModel::adjustCounter,
            onResetCounter = viewModel::resetCounter,
            onStartQuickTimer = viewModel::startQuickTimerMinutes,
            onToggleQuickTimer = viewModel::toggleQuickTimer,
            onToggleStopwatch = viewModel::toggleStopwatch,
            onResetStopwatch = viewModel::resetStopwatch,
            clockProvider = {
                val liveClock by viewModel.clockState.collectAsStateWithLifecycle()
                liveClock
            },
            quickTimerProvider = {
                val liveTimer by viewModel.quickTimerState.collectAsStateWithLifecycle()
                liveTimer
            },
            stopwatchProvider = {
                val liveSw by viewModel.stopwatchState.collectAsStateWithLifecycle()
                liveSw
            }
        )

        DeskPageId.TELEMETRY_DASHBOARD -> Unit
    }
}

@Composable
internal fun FeedbackBannerOverlay(
    viewModel: DeskViewModel,
    modifier: Modifier = Modifier
) {
    val bannerMessage by viewModel.feedbackBannerState.collectAsStateWithLifecycle()
    AnimatedVisibility(
        visible = bannerMessage != null,
        enter = fadeIn(),
        exit = fadeOut(),
        modifier = modifier
    ) {
        bannerMessage?.let { msg ->
            Box(
                modifier = Modifier.deskGlassSurface(
                    shape = RoundedCornerShape(14.dp),
                    elevation = DeskCardElevation.HERO
                )
            ) {
                Text(
                    text = msg,
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                    color = DeskTextPrimary,
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp)
                )
            }
        }
    }
}
