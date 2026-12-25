package com.luixiang.deskdeck.ui.modals

import android.os.Build
import android.provider.Settings
import android.view.WindowManager
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutLinearInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.ui.components.DeskModalMotionDefaults
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.components.IosSegmentedControl
import com.luixiang.deskdeck.ui.components.computeModalEntranceTransform
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.DeskBackground
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostMonitorSettingsState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import kotlinx.coroutines.launch

@Composable
fun BridgeSettingsDialog(
    state: DeskUiState,
    hostState: HostTelemetryUiState,
    onDismiss: () -> Unit,
    onSaveConfig: (BridgeConfig, Boolean) -> Unit,
    onDisconnect: () -> Unit,
    onTestHealth: (BridgeConfig) -> Unit,
    onResetMacros: () -> Unit,
    onAddMacroClick: () -> Unit,
    onToggleMonitorService: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit = {},
    onSetAppLanguage: (AppLanguage) -> Unit = {},
    onSetAmbientMotionEnabled: (Boolean) -> Unit = {},
    onSetShowBottomQuickControls: (Boolean) -> Unit = {},
    onRetryReconnect: () -> Unit = {},
    onSelectMacroProfile: (MacroProfileId) -> Unit = {},
    onSelectCustomProfile: (String) -> Unit = {},
    onCreateCustomProfile: (String, DeckProfilePreset, List<MacroButton>) -> Unit = { _, _, _ -> },
    onDeleteCustomProfile: (String) -> Unit = {}
) {
    val bridgeState = remember(
        state.config,
        state.connectionStatus,
        state.connectionMessage,
        state.isTestingHealth,
        state.healthTestResult,
        state.reconnectState,
        state.lastCommandAck,
        state.negotiatedProtocolVersion,
        state.enabledCapabilities
    ) {
        BridgeSettingsUiState(
            config = state.config,
            connectionStatus = state.connectionStatus,
            connectionMessage = state.connectionMessage,
            isTestingHealth = state.isTestingHealth,
            healthTestResult = state.healthTestResult,
            reconnectState = state.reconnectState,
            lastCommandAck = state.lastCommandAck,
            negotiatedProtocolVersion = state.negotiatedProtocolVersion,
            enabledCapabilities = state.enabledCapabilities
        )
    }
    val hostSettings = remember(hostState.monitorStatus, hostState.thresholds) {
        HostMonitorSettingsState(
            monitorStatus = hostState.monitorStatus,
            thresholds = hostState.thresholds
        )
    }
    BridgeSettingsDialog(
        bridgeState = bridgeState,
        hostSettings = hostSettings,
        onDismiss = onDismiss,
        onSaveConfig = onSaveConfig,
        onDisconnect = onDisconnect,
        onTestHealth = onTestHealth,
        onResetMacros = onResetMacros,
        onAddMacroClick = onAddMacroClick,
        onToggleMonitorService = onToggleMonitorService,
        onUpdateThresholds = onUpdateThresholds,
        onSetSplashStyle = onSetSplashStyle,
        onSetAppLanguage = onSetAppLanguage,
        onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
        onSetShowBottomQuickControls = onSetShowBottomQuickControls,
        onRetryReconnect = onRetryReconnect,
        activeMacroProfile = state.activeMacroProfile,
        activeCustomProfileId = state.activeCustomProfileId,
        customDeckProfiles = state.customDeckProfiles,
        macroProfiles = state.macroProfiles,
        onSelectMacroProfile = onSelectMacroProfile,
        onSelectCustomProfile = onSelectCustomProfile,
        onCreateCustomProfile = onCreateCustomProfile,
        onDeleteCustomProfile = onDeleteCustomProfile
    )
}

/**
 * Light-Only Modular Settings dialog with 3 clean domains:
 * 0. Connection (USB / Wi-Fi TLS 1.3 / Bluetooth, QR, Host/Port, Token, Test & Connect)
 * 1. Workspace (Deck profiles, monitor service, alert thresholds, visible pages, macros)
 * 2. Preferences (Language, startup cover, screen behavior, city, dock visibility, protocol v1.2)
 *
 * Uses a single-column segmented layout in portrait (< 600.dp) and a 2-column master-detail
 * layout in landscape (>= 600.dp).
 */
@Composable
fun BridgeSettingsDialog(
    bridgeState: BridgeSettingsUiState,
    hostSettings: HostMonitorSettingsState,
    onDismiss: () -> Unit,
    onSaveConfig: (BridgeConfig, Boolean) -> Unit,
    onDisconnect: () -> Unit,
    onTestHealth: (BridgeConfig) -> Unit,
    onResetMacros: () -> Unit,
    onAddMacroClick: () -> Unit,
    onToggleMonitorService: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit = {},
    onSetAppLanguage: (AppLanguage) -> Unit = {},
    onSetAmbientMotionEnabled: (Boolean) -> Unit = {},
    onSetShowBottomQuickControls: (Boolean) -> Unit = {},
    onRetryReconnect: () -> Unit = {},
    activeMacroProfile: MacroProfileId = MacroProfileId.WORK,
    activeCustomProfileId: String? = null,
    customDeckProfiles: List<CustomDeckProfile> = emptyList(),
    macroProfiles: Map<MacroProfileId, List<MacroButton>> = emptyMap(),
    onSelectMacroProfile: (MacroProfileId) -> Unit = {},
    onSelectCustomProfile: (String) -> Unit = {},
    onCreateCustomProfile: (String, DeckProfilePreset, List<MacroButton>) -> Unit = { _, _, _ -> },
    onDeleteCustomProfile: (String) -> Unit = {}
) {
    var selectedTab by remember { mutableIntStateOf(0) }
    var previewSplashStyle by remember { mutableStateOf<AppSplashStyle?>(null) }
    var host by remember { mutableStateOf(bridgeState.config.host) }
    var portText by remember { mutableStateOf(bridgeState.config.port.toString()) }
    var pcName by remember { mutableStateOf(bridgeState.config.pcName) }
    var token by remember { mutableStateOf(bridgeState.config.authToken) }
    var certSha256 by remember { mutableStateOf(bridgeState.config.certSha256) }
    var pairingSessionId by remember { mutableStateOf(bridgeState.config.pairingSessionId) }
    var btAddress by remember { mutableStateOf(bridgeState.config.bluetoothDeviceAddress) }
    var btDeviceName by remember { mutableStateOf(bridgeState.config.bluetoothDeviceName) }
    var mode by remember { mutableStateOf(bridgeState.config.mode) }
    var qrDialogInitialTab by remember { mutableStateOf<Int?>(null) }
    var autoReconnect by remember { mutableStateOf(bridgeState.config.autoReconnect) }
    var keepScreenOn by remember { mutableStateOf(bridgeState.config.keepScreenOn) }
    var landscapeLock by remember { mutableStateOf(bridgeState.config.landscapeLock) }
    var cityName by remember { mutableStateOf(bridgeState.config.cityName) }
    var enabledPages by remember { mutableStateOf(bridgeState.config.enabledPages) }
    var alertsEnabled by remember { mutableStateOf(hostSettings.thresholds.alertsEnabled) }
    var cpuLimit by remember { mutableIntStateOf(hostSettings.thresholds.cpuThresholdPercent) }
    var ramLimit by remember { mutableIntStateOf(hostSettings.thresholds.ramThresholdPercent) }
    var diskLimit by remember { mutableIntStateOf(hostSettings.thresholds.diskThresholdPercent) }
    var cpuTempLimit by remember { mutableIntStateOf(hostSettings.thresholds.cpuTempThresholdC) }
    var gpuTempLimit by remember { mutableIntStateOf(hostSettings.thresholds.gpuTempThresholdC) }

    fun currentEditedConfig(): BridgeConfig = bridgeState.config.copy(
        host = host.trim().ifEmpty { "192.168.1.42" },
        port = portText.toIntOrNull()?.coerceIn(1, 65535) ?: 8765,
        pcName = pcName.trim().ifEmpty { "LUIXIANG-PC" },
        authToken = token.trim(),
        certSha256 = BridgeEndpointValidator.normalizeSha256(certSha256) ?: certSha256.trim(),
        pairingSessionId = pairingSessionId.trim(),
        bluetoothDeviceAddress = BridgeEndpointValidator.normalizeBluetoothMac(btAddress) ?: btAddress.trim(),
        bluetoothDeviceName = btDeviceName.trim(),
        mode = mode,
        autoReconnect = autoReconnect,
        keepScreenOn = keepScreenOn,
        landscapeLock = landscapeLock,
        cityName = cityName.trim().ifEmpty { "Tallinn" },
        enabledPages = enabledPages.ifEmpty { listOf(DeskPageId.HOME.name) }
    )

    val endpointCheck by remember {
        derivedStateOf {
            BridgeEndpointValidator.validate(
                BridgeConfig(
                    host = host.trim().ifEmpty { "192.168.1.42" },
                    port = portText.toIntOrNull()?.coerceIn(1, 65535) ?: 8765,
                    certSha256 = BridgeEndpointValidator.normalizeSha256(certSha256) ?: certSha256.trim(),
                    bluetoothDeviceAddress = btAddress.trim(),
                    bluetoothDeviceName = btDeviceName.trim(),
                    mode = mode
                )
            )
        }
    }

    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val systemAnimationsEnabled = remember(context) {
        runCatching {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f
            ) > 0f
        }.getOrDefault(true)
    }
    val modalProgress = remember { Animatable(if (systemAnimationsEnabled) 0f else 1f) }
    var isDismissing by remember { mutableStateOf(false) }

    LaunchedEffect(systemAnimationsEnabled) {
        if (systemAnimationsEnabled) {
            modalProgress.animateTo(
                targetValue = 1f,
                animationSpec = DeskModalMotionDefaults.modalSpringSpec()
            )
        } else {
            modalProgress.snapTo(1f)
        }
    }

    val requestDismiss: () -> Unit = {
        if (!isDismissing) {
            isDismissing = true
            if (!systemAnimationsEnabled) {
                onDismiss()
            } else {
                scope.launch {
                    modalProgress.animateTo(
                        targetValue = 0f,
                        animationSpec = tween(
                            durationMillis = DeskModalMotionDefaults.DISMISS_DURATION_MS,
                            easing = FastOutLinearInEasing
                        )
                    )
                    onDismiss()
                }
            }
        }
    }

    Dialog(
        onDismissRequest = requestDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        com.luixiang.deskdeck.ui.theme.ProvideAppLocale(language = bridgeState.config.language) {
            val dialogWindowProvider = LocalView.current.parent as? DialogWindowProvider
            SideEffect {
                dialogWindowProvider?.window?.let { win ->
                    runCatching {
                        win.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                        win.setDimAmount(0.32f)
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                            win.addFlags(WindowManager.LayoutParams.FLAG_BLUR_BEHIND)
                            win.attributes = win.attributes.apply {
                                blurBehindRadius = 24
                            }
                        }
                    }
                }
            }

            BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
                val isWide = maxWidth >= 600.dp
                val isCompactHeight = maxHeight < 480.dp

                Surface(
                    color = if (isWide) DeskBackground else DeskSurface,
                    shape = RoundedCornerShape(26.dp),
                    border = BorderStroke(1.dp, OledGlassBorder),
                    modifier = Modifier
                        .align(Alignment.Center)
                        .fillMaxWidth(0.95f)
                        .widthIn(max = if (isWide) 840.dp else 640.dp)
                        .fillMaxHeight(if (isWide) 0.92f else 0.90f)
                        .graphicsLayer {
                            val t = computeModalEntranceTransform(
                                progress = modalProgress.value,
                                motionEnabled = systemAnimationsEnabled
                            )
                            scaleX = t.scale
                            scaleY = t.scale
                            alpha = t.alpha
                            translationY = t.translationYOffsetDp * density
                        }
                        .testTag("bridge_settings_dialog")
                ) {
                    val settingsTabLabels = listOf(
                        stringResource(R.string.bridge_tab_connection),
                        stringResource(R.string.settings_tab_workspace),
                        stringResource(R.string.settings_tab_preferences)
                    )
                    val settingsTabIcons = listOf(
                        LucideR.drawable.lucide_ic_wifi,
                        LucideR.drawable.lucide_ic_layers,
                        LucideR.drawable.lucide_ic_sliders_horizontal
                    )
                    val statusDot = when (bridgeState.connectionStatus) {
                        ConnectionStatus.CONNECTED -> AccentGreen
                        ConnectionStatus.CONNECTING -> AccentAmber
                        ConnectionStatus.PREVIEW -> AccentAmber
                        ConnectionStatus.ERROR -> AccentCoral
                    }
                    val itemGap = if (isCompactHeight) 10.dp else 12.dp
                    val controlHeight = if (isCompactHeight) 36.dp else 38.dp
                    val listState = rememberLazyListState()
                    LaunchedEffect(selectedTab) {
                        listState.scrollToItem(0)
                    }

                    val moduleList: @Composable (Modifier) -> Unit = { listMod ->
                        LazyColumn(
                            state = listState,
                            modifier = listMod,
                            verticalArrangement = Arrangement.spacedBy(itemGap)
                        ) {
                            when (selectedTab) {
                                0 -> {
                                    item(key = "connection_tab_form", contentType = "connection_form") {
                                        BridgeConnectionTabContent(
                                            bridgeState = bridgeState,
                                            mode = mode,
                                            onModeChange = { mode = it },
                                            pcName = pcName,
                                            onPcNameChange = { pcName = it },
                                            portText = portText,
                                            onPortTextChange = { portText = it },
                                            host = host,
                                            onHostChange = { host = it },
                                            certSha256 = certSha256,
                                            onCertSha256Change = { certSha256 = it },
                                            btAddress = btAddress,
                                            onBtAddressChange = { btAddress = it },
                                            btDeviceName = btDeviceName,
                                            onBtDeviceSelected = { name, addr ->
                                                btDeviceName = name
                                                btAddress = addr
                                                pcName = name
                                            },
                                            token = token,
                                            onTokenChange = { token = it },
                                            autoReconnect = autoReconnect,
                                            onAutoReconnectChange = { autoReconnect = it },
                                            endpointCheck = endpointCheck,
                                            onOpenQrTab = { qrDialogInitialTab = it },
                                            onTestHealth = { onTestHealth(currentEditedConfig()) },
                                            onSaveAndConnect = { onSaveConfig(currentEditedConfig(), true) },
                                            onDisconnect = onDisconnect,
                                            onRetryReconnect = onRetryReconnect,
                                            itemGap = itemGap,
                                            controlHeight = controlHeight
                                        )
                                    }
                                }
                                1 -> {
                                    bridgeWorkspaceAlertsTabItems(
                                        hostSettings = hostSettings,
                                        alertsEnabled = alertsEnabled,
                                        onAlertsEnabledChange = { alertsEnabled = it },
                                        cpuLimit = cpuLimit,
                                        onCpuLimitChange = { cpuLimit = it },
                                        ramLimit = ramLimit,
                                        onRamLimitChange = { ramLimit = it },
                                        diskLimit = diskLimit,
                                        onDiskLimitChange = { diskLimit = it },
                                        cpuTempLimit = cpuTempLimit,
                                        onCpuTempLimitChange = { cpuTempLimit = it },
                                        gpuTempLimit = gpuTempLimit,
                                        onGpuTempLimitChange = { gpuTempLimit = it },
                                        enabledPages = enabledPages,
                                        onEnabledPagesChange = { enabledPages = it },
                                        onToggleMonitorService = onToggleMonitorService,
                                        onUpdateThresholds = onUpdateThresholds,
                                        onAddMacroClick = onAddMacroClick,
                                        onResetMacros = onResetMacros,
                                        activeMacroProfile = activeMacroProfile,
                                        activeCustomProfileId = activeCustomProfileId,
                                        customDeckProfiles = customDeckProfiles,
                                        macroProfiles = macroProfiles,
                                        onSelectMacroProfile = onSelectMacroProfile,
                                        onSelectCustomProfile = onSelectCustomProfile,
                                        onCreateCustomProfile = onCreateCustomProfile,
                                        onDeleteCustomProfile = onDeleteCustomProfile,
                                        controlHeight = controlHeight
                                    )
                                }
                                else -> {
                                    bridgePreferencesTabItems(
                                        bridgeState = bridgeState,
                                        cityName = cityName,
                                        onCityNameChange = { cityName = it },
                                        keepScreenOn = keepScreenOn,
                                        onKeepScreenOnChange = { keepScreenOn = it },
                                        landscapeLock = landscapeLock,
                                        onLandscapeLockChange = { landscapeLock = it },
                                        onSetSplashStyle = onSetSplashStyle,
                                        onPreviewSplashStyle = { previewSplashStyle = it },
                                        onSetAppLanguage = onSetAppLanguage,
                                        onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
                                        onSetShowBottomQuickControls = onSetShowBottomQuickControls
                                    )
                                }
                            }
                        }
                    }

                    if (isWide) {
                        // Landscape 2-column Master-Detail layout
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .fillMaxHeight()
                                .padding(14.dp),
                            horizontalArrangement = Arrangement.spacedBy(12.dp)
                        ) {
                            Surface(
                                color = DeskSurface,
                                shape = RoundedCornerShape(20.dp),
                                border = BorderStroke(1.dp, OledGlassBorder),
                                modifier = Modifier
                                    .width(210.dp)
                                    .fillMaxHeight()
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxHeight()
                                        .padding(14.dp),
                                    verticalArrangement = Arrangement.SpaceBetween
                                ) {
                                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                            Text(
                                                text = stringResource(R.string.bridge_dialog_title),
                                                style = MaterialTheme.typography.titleLarge.copy(
                                                    fontSize = 18.sp,
                                                    fontWeight = FontWeight.Bold
                                                ),
                                                color = DeskTextPrimary
                                            )
                                            Row(
                                                verticalAlignment = Alignment.CenterVertically,
                                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                                            ) {
                                                Box(
                                                    modifier = Modifier
                                                        .size(6.dp)
                                                        .clip(CircleShape)
                                                        .background(statusDot)
                                                )
                                                Text(
                                                    text = bridgeState.config.pcName,
                                                    style = MaterialTheme.typography.labelSmall.copy(
                                                        fontFamily = JetBrainsMono,
                                                        fontSize = 9.5.sp
                                                    ),
                                                    color = DeskTextSecondary,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis
                                                )
                                            }
                                        }

                                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                            settingsTabLabels.forEachIndexed { idx, label ->
                                                val selected = selectedTab == idx
                                                Row(
                                                    modifier = Modifier
                                                        .fillMaxWidth()
                                                        .clip(RoundedCornerShape(12.dp))
                                                        .background(if (selected) OledActiveSoftTint else Color.Transparent)
                                                        .clickable { selectedTab = idx }
                                                        .padding(horizontal = 11.dp, vertical = 9.dp)
                                                        .testTag("settings_tab_$idx"),
                                                    verticalAlignment = Alignment.CenterVertically,
                                                    horizontalArrangement = Arrangement.spacedBy(9.dp)
                                                ) {
                                                    Icon(
                                                        painter = painterResource(settingsTabIcons[idx]),
                                                        contentDescription = null,
                                                        tint = if (selected) OledActiveLimeInk else DeskTextSecondary,
                                                        modifier = Modifier.size(16.dp)
                                                    )
                                                    Text(
                                                        text = label,
                                                        style = MaterialTheme.typography.labelLarge.copy(
                                                            fontSize = 12.5.sp,
                                                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                                        ),
                                                        color = if (selected) OledActiveLimeInk else DeskTextPrimary,
                                                        maxLines = 1,
                                                        overflow = TextOverflow.Ellipsis
                                                    )
                                                }
                                            }
                                        }
                                    }

                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                                        modifier = Modifier.padding(horizontal = 4.dp)
                                    ) {
                                        Icon(
                                            painter = painterResource(LucideR.drawable.lucide_ic_lock),
                                            contentDescription = null,
                                            tint = AccentGreen,
                                            modifier = Modifier.size(12.dp)
                                        )
                                        Text(
                                            text = stringResource(R.string.bridge_info_footer),
                                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                                            color = DeskTextMuted,
                                            maxLines = 1
                                        )
                                    }
                                }
                            }

                            Surface(
                                color = DeskSurface,
                                shape = RoundedCornerShape(20.dp),
                                border = BorderStroke(1.dp, OledGlassBorder),
                                modifier = Modifier
                                    .weight(1f)
                                    .fillMaxHeight()
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxHeight()
                                        .padding(14.dp)
                                ) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.SpaceBetween
                                    ) {
                                        Text(
                                            text = settingsTabLabels[selectedTab],
                                            style = MaterialTheme.typography.titleMedium.copy(
                                                fontSize = 16.sp,
                                                fontWeight = FontWeight.SemiBold
                                            ),
                                            color = DeskTextPrimary
                                        )
                                        Surface(
                                            onClick = requestDismiss,
                                            shape = CircleShape,
                                            color = OledGlassControl,
                                            border = BorderStroke(0.75.dp, OledGlassBorder),
                                            modifier = Modifier
                                                .size(30.dp)
                                                .testTag("close_settings_btn")
                                        ) {
                                            Box(contentAlignment = Alignment.Center) {
                                                Icon(
                                                    Icons.Rounded.Close,
                                                    contentDescription = stringResource(R.string.cd_close),
                                                    tint = DeskTextSecondary,
                                                    modifier = Modifier.size(16.dp)
                                                )
                                            }
                                        }
                                    }

                                    Spacer(modifier = Modifier.height(10.dp))

                                    moduleList(
                                        Modifier
                                            .fillMaxWidth()
                                            .weight(1f)
                                    )

                                    Spacer(modifier = Modifier.height(10.dp))

                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.End
                                    ) {
                                        Button(
                                            onClick = {
                                                onSaveConfig(currentEditedConfig(), false)
                                                requestDismiss()
                                            },
                                            shape = CircleShape,
                                            contentPadding = PaddingValues(horizontal = 18.dp, vertical = 0.dp),
                                            colors = ButtonDefaults.buttonColors(
                                                containerColor = OledActiveLime,
                                                contentColor = OledOnActiveLime
                                            ),
                                            modifier = Modifier
                                                .height(controlHeight)
                                                .testTag("save_preferences_btn")
                                        ) {
                                            Text(
                                                stringResource(R.string.bridge_save_preferences_btn),
                                                fontWeight = FontWeight.SemiBold,
                                                fontSize = 12.sp
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        // Portrait single-column segmented layout
                        Column(
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 16.dp)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Column(
                                    modifier = Modifier.weight(1f),
                                    verticalArrangement = Arrangement.spacedBy(2.dp)
                                ) {
                                    Text(
                                        text = stringResource(R.string.bridge_dialog_title),
                                        style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold),
                                        color = DeskTextPrimary
                                    )
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .size(6.dp)
                                                .clip(CircleShape)
                                                .background(statusDot)
                                        )
                                        Text(
                                            text = bridgeState.connectionMessage,
                                            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.5.sp),
                                            color = DeskTextSecondary,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                }
                                Spacer(modifier = Modifier.width(8.dp))
                                Surface(
                                    onClick = requestDismiss,
                                    shape = CircleShape,
                                    color = OledGlassControl,
                                    border = BorderStroke(0.75.dp, OledGlassBorder),
                                    modifier = Modifier
                                        .size(32.dp)
                                        .testTag("close_settings_btn")
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            Icons.Rounded.Close,
                                            contentDescription = stringResource(R.string.cd_close),
                                            tint = DeskTextSecondary,
                                            modifier = Modifier.size(16.dp)
                                        )
                                    }
                                }
                            }

                            Spacer(modifier = Modifier.height(12.dp))

                            IosSegmentedControl(
                                options = settingsTabLabels,
                                selectedIndex = selectedTab,
                                onSelect = { selectedTab = it },
                                itemTestTags = listOf("settings_tab_0", "settings_tab_1", "settings_tab_2"),
                                height = 34.dp
                            )

                            Spacer(modifier = Modifier.height(12.dp))

                            moduleList(
                                Modifier
                                    .fillMaxWidth()
                                    .weight(1f)
                            )

                            Spacer(modifier = Modifier.height(12.dp))

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.End
                            ) {
                                Button(
                                    onClick = {
                                        onSaveConfig(currentEditedConfig(), false)
                                        requestDismiss()
                                    },
                                    shape = CircleShape,
                                    contentPadding = PaddingValues(horizontal = 18.dp, vertical = 0.dp),
                                    colors = ButtonDefaults.buttonColors(
                                        containerColor = OledActiveLime,
                                        contentColor = OledOnActiveLime
                                    ),
                                    modifier = Modifier
                                        .height(controlHeight)
                                        .testTag("save_preferences_btn")
                                ) {
                                    Text(
                                        stringResource(R.string.bridge_save_preferences_btn),
                                        fontWeight = FontWeight.SemiBold,
                                        fontSize = 12.sp
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    qrDialogInitialTab?.let { initialTab ->
        QrPairingDialog(
            initialTab = initialTab,
            onDismiss = { qrDialogInitialTab = null },
            onParsed = { payload ->
                mode = ConnectionMode.WIFI_LAN
                host = payload.host
                portText = payload.port.toString()
                certSha256 = BridgeEndpointValidator.normalizeSha256(payload.certSha256) ?: payload.certSha256
                pairingSessionId = payload.sessionId
                qrDialogInitialTab = null
            }
        )
    }

    previewSplashStyle?.let { style ->
        Dialog(
            onDismissRequest = { previewSplashStyle = null },
            properties = DialogProperties(
                usePlatformDefaultWidth = false,
                decorFitsSystemWindows = false
            )
        ) {
            EditorialSplashOverlay(
                style = style,
                isPreview = true,
                onFinished = { previewSplashStyle = null }
            )
        }
    }
}
