package com.luixiang.deskdeck.ui

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutLinearInEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerDefaults
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.BlurEffect
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.ui.components.AuroraTouchState
import com.luixiang.deskdeck.ui.components.DeskModalMotionDefaults
import com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults
import com.luixiang.deskdeck.ui.components.ambientPointerTracker
import com.luixiang.deskdeck.ui.components.computePageTransitionTransform
import com.luixiang.deskdeck.ui.components.livingAmbientDuotoneBackground
import com.luixiang.deskdeck.ui.components.shouldUseDistantJumpTransition
import com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog
import com.luixiang.deskdeck.ui.modals.MacroEditorDialog
import com.luixiang.deskdeck.ui.modals.QuickDeckNavigatorDialog
import com.luixiang.deskdeck.ui.theme.LocalDeskSpacing
import com.luixiang.deskdeck.ui.theme.deskSpacingForHeight
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.DeskViewModel
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private class PageJumpCoordinator {
    var job: Job? = null
    var seq: Long = 0L
}

@Composable
fun DeskDeckApp(
    viewModel: DeskViewModel,
    hostTelemetryViewModel: HostTelemetryViewModel
) {
    val context = LocalContext.current
    // Collect ONLY slow-changing bridge & monitor settings at the root so 1-second clock,
    // lyrics, and telemetry updates never recompose the HorizontalPager shell, page dots,
    // or open BridgeSettingsDialog.
    val bridgeSettings by viewModel.bridgeSettingsState.collectAsStateWithLifecycle()
    val hostSettings by hostTelemetryViewModel.settingsState.collectAsStateWithLifecycle()

    val pages = remember(
        bridgeSettings.config.enabledPages,
        bridgeSettings.connectionStatus,
        bridgeSettings.negotiatedProtocolVersion,
        bridgeSettings.enabledCapabilities
    ) {
        bridgeSettings.activePages
    }
    val pagerState = rememberPagerState(initialPage = 0, pageCount = { pages.size })
    val scope = rememberCoroutineScope()

    // Safely clamp currentPage if pages are toggled off or v1.1 protocol degradation shrinks the list.
    LaunchedEffect(pages.size) {
        if (pages.isNotEmpty() && pagerState.currentPage >= pages.size) {
            pagerState.scrollToPage(pages.lastIndex)
        }
    }

    var showSettingsModal by remember { mutableStateOf(false) }
    var showQuickHub by remember { mutableStateOf(false) }
    var editingMacro by remember { mutableStateOf<MacroButton?>(null) }
    var showCreateMacro by remember { mutableStateOf(false) }
    val anyModalOpen = showSettingsModal || showQuickHub || editingMacro != null || showCreateMacro

    val lifecycleOwner = LocalLifecycleOwner.current
    var isLifecycleResumed by remember { mutableStateOf(true) }
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_RESUME -> isLifecycleResumed = true
                Lifecycle.Event.ON_PAUSE,
                Lifecycle.Event.ON_STOP -> isLifecycleResumed = false
                else -> Unit
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    LaunchedEffect(isLifecycleResumed) {
        viewModel.setAppForeground(isLifecycleResumed)
    }

    val notificationPermissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) {
        hostTelemetryViewModel.startMonitoring()
    }

    val toggleBackgroundMonitor = remember(context, hostTelemetryViewModel, hostSettings.monitorStatus.isServiceRunning) {
        {
            if (hostSettings.monitorStatus.isServiceRunning) {
                hostTelemetryViewModel.stopMonitoring()
            } else {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    val granted = ContextCompat.checkSelfPermission(
                        context,
                        Manifest.permission.POST_NOTIFICATIONS
                    ) == PackageManager.PERMISSION_GRANTED
                    if (granted) {
                        hostTelemetryViewModel.startMonitoring()
                    } else {
                        notificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                    }
                } else {
                    hostTelemetryViewModel.startMonitoring()
                }
            }
        }
    }

    val systemAnimationsEnabled = remember(context) {
        runCatching {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f
            ) > 0f
        }.getOrDefault(true)
    }
    val jumpScale = remember { Animatable(1f) }
    val jumpAlpha = remember { Animatable(1f) }
    val jumpCoordinator = remember { PageJumpCoordinator() }

    val jumpToPageIndex: (Int) -> Unit = remember(pages, pagerState, scope, systemAnimationsEnabled) {
        { idx ->
            if (idx in pages.indices) {
                val mySeq = ++jumpCoordinator.seq
                jumpCoordinator.job?.cancel()
                jumpCoordinator.job = scope.launch {
                    try {
                        if (!systemAnimationsEnabled) {
                            jumpScale.snapTo(1f)
                            jumpAlpha.snapTo(1f)
                            pagerState.scrollToPage(idx)
                        } else if (shouldUseDistantJumpTransition(pagerState.currentPage, idx)) {
                            coroutineScope {
                                launch {
                                    jumpScale.animateTo(
                                        targetValue = DeskPageMotionDefaults.MIN_PAGE_SCALE,
                                        animationSpec = tween(
                                            durationMillis = DeskPageMotionDefaults.DISTANT_FADE_OUT_MS,
                                            easing = FastOutLinearInEasing
                                        )
                                    )
                                }
                                launch {
                                    jumpAlpha.animateTo(
                                        targetValue = 0f,
                                        animationSpec = tween(
                                            durationMillis = DeskPageMotionDefaults.DISTANT_FADE_OUT_MS,
                                            easing = FastOutLinearInEasing
                                        )
                                    )
                                }
                            }
                            pagerState.scrollToPage(idx)
                            coroutineScope {
                                launch {
                                    jumpScale.animateTo(
                                        targetValue = 1f,
                                        animationSpec = DeskPageMotionDefaults.silkySpringSpec()
                                    )
                                }
                                launch {
                                    jumpAlpha.animateTo(
                                        targetValue = 1f,
                                        animationSpec = DeskPageMotionDefaults.silkySpringSpec()
                                    )
                                }
                            }
                        } else {
                            jumpScale.snapTo(1f)
                            jumpAlpha.snapTo(1f)
                            pagerState.animateScrollToPage(
                                page = idx,
                                animationSpec = DeskPageMotionDefaults.silkySpringSpec()
                            )
                        }
                    } finally {
                        if (jumpCoordinator.seq == mySeq) {
                            withContext(NonCancellable) {
                                jumpScale.snapTo(1f)
                                jumpAlpha.snapTo(1f)
                            }
                        }
                    }
                }
            }
        }
    }

    val navigateToPage: (DeskPageId) -> Unit = remember(pages, jumpToPageIndex) {
        { target ->
            val idx = pages.indexOf(target)
            if (idx >= 0) {
                jumpToPageIndex(idx)
            }
        }
    }

    BackHandler(enabled = showQuickHub || showSettingsModal || editingMacro != null || showCreateMacro) {
        when {
            editingMacro != null -> editingMacro = null
            showCreateMacro -> showCreateMacro = false
            showSettingsModal -> showSettingsModal = false
            showQuickHub -> showQuickHub = false
        }
    }

    val backdropProgressState = animateFloatAsState(
        targetValue = if (showSettingsModal) 1f else 0f,
        animationSpec = if (systemAnimationsEnabled) {
            DeskModalMotionDefaults.modalSpringSpec()
        } else {
            snap()
        },
        label = "settings_backdrop_blur_progress"
    )

    val ambientTouchState = remember { AuroraTouchState() }
    Box(
        modifier = Modifier
            .fillMaxSize()
            .ambientPointerTracker(
                touchState = ambientTouchState,
                enabled = bridgeSettings.config.ambientMotionEnabled && systemAnimationsEnabled
            )
    ) {
        DeskAmbientBackdropLayer(
            motionEnabled = bridgeSettings.config.ambientMotionEnabled,
            isPaused = anyModalOpen || !isLifecycleResumed,
            pagerState = pagerState,
            touchState = ambientTouchState
        )

        BoxWithConstraints(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.safeDrawing)
        ) {
        val responsiveSpacing = deskSpacingForHeight(maxHeight)
        val availableWidth = maxWidth
        val isWide = isWideDeskLayout(maxWidth, maxHeight)
        CompositionLocalProvider(LocalDeskSpacing provides responsiveSpacing) {
            val contentModifier = Modifier
                .fillMaxSize()
                .widthIn(max = 1120.dp)
                .align(Alignment.Center)
                .graphicsLayer {
                    val progress = backdropProgressState.value
                    val depthScale = if (systemAnimationsEnabled) {
                        lerp(1f, DeskModalMotionDefaults.BACKDROP_DEPTH_SCALE, progress)
                    } else {
                        1f
                    }
                    scaleX = depthScale
                    scaleY = depthScale
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        val blurPx = DeskModalMotionDefaults.BACKDROP_BLUR_RADIUS.toPx() * progress
                        renderEffect = if (blurPx > 0.5f) {
                            BlurEffect(
                                radiusX = blurPx,
                                radiusY = blurPx,
                                edgeTreatment = TileMode.Decal
                            )
                        } else {
                            null
                        }
                    }
                }

            val pagerFlingBehavior = PagerDefaults.flingBehavior(
                state = pagerState,
                snapAnimationSpec = if (systemAnimationsEnabled) {
                    DeskPageMotionDefaults.silkySpringSpec()
                } else {
                    snap()
                }
            )

            val pagerContent: @Composable (Modifier) -> Unit = { pagerMod ->
                HorizontalPager(
                    state = pagerState,
                    beyondViewportPageCount = 1,
                    flingBehavior = pagerFlingBehavior,
                    key = { index -> pages.getOrNull(index)?.name ?: index },
                    modifier = pagerMod.testTag("desk_pager")
                ) { pageIndex ->
                    val pageId = pages.getOrNull(pageIndex) ?: return@HorizontalPager
                    val isPageActive by remember(pagerState, pageIndex) {
                        derivedStateOf { pagerState.currentPage == pageIndex }
                    }
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .graphicsLayer {
                                val offsetDistance = (pagerState.currentPage - pageIndex) +
                                    pagerState.currentPageOffsetFraction
                                val swipeTransform = computePageTransitionTransform(
                                    offsetDistance = offsetDistance,
                                    motionEnabled = systemAnimationsEnabled
                                )
                                scaleX = swipeTransform.scale * jumpScale.value
                                scaleY = swipeTransform.scale * jumpScale.value
                                alpha = (swipeTransform.alpha * jumpAlpha.value).coerceIn(0f, 1f)
                            }
                    ) {
                        DeskPageSlot(
                            pageId = pageId,
                            viewModel = viewModel,
                            hostTelemetryViewModel = hostTelemetryViewModel,
                            bridgeSettings = bridgeSettings,
                            thresholds = hostSettings.thresholds,
                            isPageActive = isPageActive && !anyModalOpen,
                            onOpenSettings = { showSettingsModal = true },
                            onEditMacro = { macro -> editingMacro = macro },
                            onNavigateToPage = navigateToPage,
                            onToggleMonitorService = toggleBackgroundMonitor,
                            onOpenMusicFocus = { navigateToPage(DeskPageId.MUSIC) }
                        )
                    }
                }
            }

            if (isWide) {
                Row(modifier = contentModifier) {
                    PagerBottomDock(
                        pages = pages,
                        currentPageIndexProvider = { pagerState.targetPage },
                        showQuickControls = bridgeSettings.config.showBottomQuickControls,
                        availableWidth = availableWidth,
                        horizontalPadding = 0.dp,
                        verticalPadding = 0.dp,
                        isVerticalRail = true,
                        isSettingsOpen = showSettingsModal,
                        onOpenQuickHub = { showQuickHub = true },
                        onOpenSettings = { showSettingsModal = true },
                        onJumpToPageIndex = jumpToPageIndex
                    )
                    pagerContent(
                        Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                }
            } else {
                Column(modifier = contentModifier) {
                    pagerContent(
                        Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    )
                    PagerBottomDock(
                        pages = pages,
                        currentPageIndexProvider = { pagerState.targetPage },
                        showQuickControls = bridgeSettings.config.showBottomQuickControls,
                        availableWidth = availableWidth,
                        horizontalPadding = responsiveSpacing.screenHorizontal,
                        verticalPadding = if (responsiveSpacing.isCompactHeight) 4.dp else 8.dp,
                        isVerticalRail = false,
                        isSettingsOpen = showSettingsModal,
                        onOpenQuickHub = { showQuickHub = true },
                        onOpenSettings = { showSettingsModal = true },
                        onJumpToPageIndex = jumpToPageIndex
                    )
                }
            }
        }

        // Subtle Feedback Banner isolated in its own child composable
        FeedbackBannerOverlay(
            viewModel = viewModel,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .padding(top = 10.dp, start = 16.dp, end = 16.dp)
        )
        }
    }

    if (showSettingsModal) {
        val deckProfiles by viewModel.deckProfilesState.collectAsStateWithLifecycle()
        BridgeSettingsDialog(
            bridgeState = bridgeSettings,
            hostSettings = hostSettings,
            onDismiss = { showSettingsModal = false },
            onSaveConfig = { cfg, connectNow ->
                viewModel.saveBridgeConfig(cfg, connectNow)
            },
            onDisconnect = viewModel::disconnectToPreview,
            onTestHealth = viewModel::testBridgeHealth,
            onResetMacros = viewModel::resetDefaultMacros,
            onAddMacroClick = {
                showSettingsModal = false
                showCreateMacro = true
            },
            onToggleMonitorService = toggleBackgroundMonitor,
            onUpdateThresholds = hostTelemetryViewModel::updateThresholds,
            onSetSplashStyle = viewModel::setSplashStyle,
            onSetAppLanguage = viewModel::setAppLanguage,
            onSetAmbientMotionEnabled = viewModel::setAmbientMotionEnabled,
            onSetShowBottomQuickControls = viewModel::setShowBottomQuickControls,
            onRetryReconnect = viewModel::retryBridgeNow,
            activeMacroProfile = deckProfiles.activeMacroProfile,
            activeCustomProfileId = deckProfiles.activeCustomProfileId,
            customDeckProfiles = deckProfiles.customDeckProfiles,
            macroProfiles = deckProfiles.macroProfiles,
            onSelectMacroProfile = viewModel::selectMacroProfile,
            onSelectCustomProfile = viewModel::selectCustomDeckProfile,
            onCreateCustomProfile = viewModel::createCustomDeckProfile,
            onDeleteCustomProfile = viewModel::deleteCustomDeckProfile
        )
    }

    if (showQuickHub) {
        QuickDeckNavigatorDialog(
            pages = pages,
            currentPageIndex = pagerState.currentPage,
            pcName = bridgeSettings.config.pcName,
            connectionStatus = bridgeSettings.connectionStatus,
            onSelectPage = navigateToPage,
            onDismiss = { showQuickHub = false }
        )
    }

    if (editingMacro != null) {
        MacroEditorDialog(
            initialMacro = editingMacro,
            onDismiss = { editingMacro = null },
            onSave = viewModel::saveMacro,
            onDelete = viewModel::deleteMacro
        )
    }

    if (showCreateMacro) {
        MacroEditorDialog(
            initialMacro = null,
            onDismiss = { showCreateMacro = false },
            onSave = viewModel::saveMacro,
            onDelete = null
        )
    }
}

@Composable
private fun DeskAmbientBackdropLayer(
    motionEnabled: Boolean,
    isPaused: Boolean,
    pagerState: PagerState,
    touchState: AuroraTouchState,
    modifier: Modifier = Modifier
) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .graphicsLayer()
            .livingAmbientDuotoneBackground(
                motionEnabled = motionEnabled,
                isPaused = isPaused || pagerState.isScrollInProgress,
                touchState = touchState
            )
            .testTag("ambient_backdrop_layer")
    )
}
