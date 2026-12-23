package com.luixiang.deskdeck.ui.modals

import android.os.Build
import android.provider.Settings
import android.view.WindowManager
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutLinearInEasing
import androidx.compose.animation.core.tween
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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Lan
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Usb
import androidx.compose.material.icons.rounded.VerifiedUser
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.TextFieldDefaults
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
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskPageId
import androidx.compose.foundation.BorderStroke
import com.luixiang.deskdeck.ui.components.DeskModalMotionDefaults
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.components.computeModalEntranceTransform
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import kotlinx.coroutines.launch
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.AccentOrange
import com.luixiang.deskdeck.ui.theme.AccentViolet
import com.luixiang.deskdeck.ui.theme.DeskBorder
import com.luixiang.deskdeck.ui.theme.DeskOnAccent
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.IsDeskDarkTheme
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostMonitorSettingsState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState

/**
 * Backward-compatible overload accepting full [DeskUiState] and [HostTelemetryUiState]
 * for callers and UI tests. Delegates to the isolated [BridgeSettingsUiState] overload.
 */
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
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit = {},
    onSetAppLanguage: (AppLanguage) -> Unit = {},
    onSetAmbientMotionEnabled: (Boolean) -> Unit = {},
    onSetShowBottomQuickControls: (Boolean) -> Unit = {},
    onRetryReconnect: () -> Unit = {}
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
        onSetThemeMode = onSetThemeMode,
        onSetSplashStyle = onSetSplashStyle,
        onSetAppLanguage = onSetAppLanguage,
        onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
        onSetShowBottomQuickControls = onSetShowBottomQuickControls,
        onRetryReconnect = onRetryReconnect
    )
}

/**
 * Primary high-performance Bridge Settings dialog driven exclusively by slow-changing
 * [BridgeSettingsUiState] and [HostMonitorSettingsState].
 *
 * Local form state is initialized once per dialog opening so toggling Dark/Light theme or
 * Dynamic Color never wipes unsaved text edits.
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
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit = {},
    onSetAppLanguage: (AppLanguage) -> Unit = {},
    onSetAmbientMotionEnabled: (Boolean) -> Unit = {},
    onSetShowBottomQuickControls: (Boolean) -> Unit = {},
    onRetryReconnect: () -> Unit = {}
) {
    var selectedTab by remember { mutableIntStateOf(0) }
    var previewSplashStyle by remember { mutableStateOf<AppSplashStyle?>(null) }
    // Keep editable form fields unkeyed on bridgeState.config so instant theme toggles preserve unsaved edits.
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

    val clipboard = LocalClipboardManager.current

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
        enabledPages = enabledPages.ifEmpty { listOf(DeskPageId.HOME.name) },
        themeMode = bridgeState.config.themeMode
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
                    // SEC-M12: Prevent screenshots/Recents snapshots from capturing the decrypted Bearer token.
                    win.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                    win.setDimAmount(0.38f)
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        win.addFlags(WindowManager.LayoutParams.FLAG_BLUR_BEHIND)
                        win.attributes = win.attributes.apply {
                            blurBehindRadius = 24
                        }
                    }
                }
            }
        }

        Surface(
            color = DeskSurface,
            shape = RoundedCornerShape(26.dp),
            border = BorderStroke(0.75.dp, OledGlassBorder),
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .widthIn(max = 680.dp)
                .fillMaxHeight(0.90f)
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
            BoxWithConstraints {
                val isCompactHeight = maxHeight < 480.dp
                val outerHPadding = if (isCompactHeight) 16.dp else 18.dp
                val outerVPadding = if (isCompactHeight) 12.dp else 16.dp
                val sectionGap = if (isCompactHeight) 10.dp else 12.dp
                val itemGap = if (isCompactHeight) 10.dp else 12.dp
                val controlHeight = if (isCompactHeight) 36.dp else 38.dp
                val tabHeight = if (isCompactHeight) 32.dp else 34.dp

                Column(
                    modifier = Modifier.padding(horizontal = outerHPadding, vertical = outerVPadding)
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
                                style = (if (isCompactHeight) MaterialTheme.typography.titleMedium else MaterialTheme.typography.titleLarge)
                                    .copy(fontWeight = FontWeight.SemiBold),
                                color = DeskTextPrimary
                            )
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                val dot = when (bridgeState.connectionStatus) {
                                    ConnectionStatus.CONNECTED -> AccentGreen
                                    ConnectionStatus.CONNECTING -> AccentAmber
                                    ConnectionStatus.PREVIEW -> AccentCyan
                                    ConnectionStatus.ERROR -> AccentCoral
                                }
                                Box(
                                    modifier = Modifier
                                        .size(6.dp)
                                        .clip(CircleShape)
                                        .background(dot)
                                )
                                Text(
                                    text = bridgeState.connectionMessage,
                                    style = MaterialTheme.typography.bodyMedium.copy(
                                        fontSize = if (isCompactHeight) 10.5.sp else 11.5.sp
                                    ),
                                    color = DeskTextSecondary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                        Spacer(modifier = Modifier.width(8.dp))
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            val isDark = IsDeskDarkTheme
                            val badgeIcon = when (bridgeState.config.themeMode) {
                                AppThemeMode.SYSTEM -> Icons.Rounded.BrightnessAuto
                                AppThemeMode.LIGHT -> Icons.Rounded.LightMode
                                AppThemeMode.DARK -> Icons.Rounded.DarkMode
                            }
                            val badgeLabel = when (bridgeState.config.themeMode) {
                                AppThemeMode.SYSTEM -> if (isDark) stringResource(R.string.bridge_badge_auto_dark) else stringResource(R.string.bridge_badge_auto_light)
                                AppThemeMode.LIGHT -> stringResource(R.string.bridge_badge_ivory_light)
                                AppThemeMode.DARK -> stringResource(R.string.bridge_badge_oled_dark)
                            }
                            Surface(
                                color = OledGlassControl,
                                border = BorderStroke(0.65.dp, OledGlassBorder),
                                shape = CircleShape,
                                modifier = Modifier.testTag("settings_oled_mode_badge")
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                                ) {
                                    Icon(
                                        imageVector = badgeIcon,
                                        contentDescription = null,
                                        tint = OledActiveLimeInk,
                                        modifier = Modifier.size(12.dp)
                                    )
                                    Text(
                                        text = badgeLabel,
                                        style = MaterialTheme.typography.labelSmall.copy(
                                            fontFamily = JetBrainsMono,
                                            fontSize = 9.sp,
                                            fontWeight = FontWeight.SemiBold
                                        ),
                                        color = DeskTextPrimary
                                    )
                                }
                            }
                            Surface(
                                onClick = requestDismiss,
                                shape = CircleShape,
                                color = OledGlassControl,
                                border = BorderStroke(0.65.dp, OledGlassBorder),
                                modifier = Modifier
                                    .size(if (isCompactHeight) 30.dp else 32.dp)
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
                    }

                    Spacer(modifier = Modifier.height(sectionGap))

                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(CircleShape)
                            .background(DeskSurfaceElevated)
                            .padding(3.dp),
                        horizontalArrangement = Arrangement.spacedBy(3.dp)
                    ) {
                        listOf(
                            stringResource(R.string.bridge_tab_connection),
                            stringResource(R.string.bridge_tab_deck_display),
                            stringResource(R.string.bridge_tab_protocol_spec)
                        ).forEachIndexed { idx, label ->
                            val active = selectedTab == idx
                            Box(
                                modifier = Modifier
                                    .weight(1f)
                                    .height(tabHeight)
                                    .clip(CircleShape)
                                    .background(if (active) OledActiveLime else Color.Transparent)
                                    .clickable { selectedTab = idx }
                                    .padding(horizontal = 8.dp)
                                    .testTag("settings_tab_$idx"),
                                contentAlignment = Alignment.Center
                            ) {
                                Text(
                                    text = label,
                                    style = MaterialTheme.typography.labelLarge.copy(
                                        fontSize = 12.sp,
                                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium
                                    ),
                                    color = if (active) OledOnActiveLime else DeskTextSecondary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }

                    Spacer(modifier = Modifier.height(sectionGap))

                    val listState = rememberLazyListState()
                    LaunchedEffect(selectedTab) {
                        listState.scrollToItem(0)
                    }

                    LazyColumn(
                        state = listState,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f),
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
                                bridgeDeckDisplayTabItems(
                                    bridgeState = bridgeState,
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
                                    cityName = cityName,
                                    onCityNameChange = { cityName = it },
                                    keepScreenOn = keepScreenOn,
                                    onKeepScreenOnChange = { keepScreenOn = it },
                                    landscapeLock = landscapeLock,
                                    onLandscapeLockChange = { landscapeLock = it },
                                    enabledPages = enabledPages,
                                    onEnabledPagesChange = { enabledPages = it },
                                    onToggleMonitorService = onToggleMonitorService,
                                    onUpdateThresholds = onUpdateThresholds,
                                    onAddMacroClick = onAddMacroClick,
                                    onResetMacros = onResetMacros,
                                    onSetThemeMode = onSetThemeMode,
                                    onSetSplashStyle = onSetSplashStyle,
                                    onPreviewSplashStyle = { previewSplashStyle = it },
                                    onSetAppLanguage = onSetAppLanguage,
                                    onSetAmbientMotionEnabled = onSetAmbientMotionEnabled,
                                    onSetShowBottomQuickControls = onSetShowBottomQuickControls,
                                    controlHeight = controlHeight
                                )
                            }
                            2 -> {
                                item(key = "protocol_spec_card", contentType = "protocol_spec") {
                                    BridgeProtocolSpecCard()
                                }
                            }
                        }
                    }

                Spacer(modifier = Modifier.height(sectionGap))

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
                        Text(stringResource(R.string.bridge_save_preferences_btn), fontWeight = FontWeight.SemiBold, fontSize = 12.sp)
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
        val isDark = IsDeskDarkTheme
        Dialog(
            onDismissRequest = { previewSplashStyle = null },
            properties = DialogProperties(
                usePlatformDefaultWidth = false,
                decorFitsSystemWindows = false
            )
        ) {
            EditorialSplashOverlay(
                style = style,
                isDarkTheme = isDark,
                isPreview = true,
                onFinished = { previewSplashStyle = null }
            )
        }
    }
}

