package com.luixiang.deskdeck.ui.previews

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.data.bridge.EndpointValidationResult
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.ui.PagerBottomDock
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.components.IosSegmentedControl
import com.luixiang.deskdeck.ui.components.oledAmbientDuotoneBackground
import com.luixiang.deskdeck.ui.modals.BridgeConnectionTabContent
import com.luixiang.deskdeck.ui.modals.BridgeProtocolSpecCard
import com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog
import com.luixiang.deskdeck.ui.modals.PreferencesAppearanceSection
import com.luixiang.deskdeck.ui.modals.QuickDeckNavigatorDialog
import com.luixiang.deskdeck.ui.pages.AgentsNotchPage
import com.luixiang.deskdeck.ui.pages.ControlDeckGaugesPage
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.pages.MusicFocusOverlay
import com.luixiang.deskdeck.ui.pages.NotchControlsPage
import com.luixiang.deskdeck.ui.pages.PcControlsAudioPage
import com.luixiang.deskdeck.ui.pages.StayAwakePage
import com.luixiang.deskdeck.ui.screens.DashboardScreenContent
import com.luixiang.deskdeck.ui.theme.AiryLandscapeDeskSpacing
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.LocalDeskSpacing
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostMonitorSettingsState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState

private val PreviewPages = listOf(
    DeskPageId.HOME,
    DeskPageId.MUSIC,
    DeskPageId.TELEMETRY_DASHBOARD,
    DeskPageId.DECK_GAUGES,
    DeskPageId.PC_CONTROLS,
    DeskPageId.AGENTS_NOTCH,
    DeskPageId.NOTCH_CONTROLS,
    DeskPageId.STAY_AWAKE,
    DeskPageId.NOTES
)

@Preview(name = "Splash Editorial Cover", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun EditorialSplashCoverPreview() {
    DeskDeckTheme {
        EditorialSplashOverlay(
            style = AppSplashStyle.EDITORIAL_FULL_BLEED,
            isPreview = true,
            animationsEnabled = false,
            onFinished = {}
        )
    }
}

@Composable
private fun PortraitLightShell(
    activeIndex: Int,
    content: @Composable () -> Unit
) {
    DeskDeckTheme {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground()
        ) {
            Box(modifier = Modifier.weight(1f)) {
                content()
            }
            PagerBottomDock(
                pages = PreviewPages,
                currentPageIndexProvider = { activeIndex },
                showQuickControls = true,
                availableWidth = 412.dp,
                horizontalPadding = 22.dp,
                verticalPadding = 8.dp,
                isVerticalRail = false,
                onOpenQuickHub = {},
                onOpenSettings = {},
                onJumpToPageIndex = {}
            )
        }
    }
}

@Composable
private fun LandscapeLightShell(
    activeIndex: Int,
    content: @Composable () -> Unit
) {
    DeskDeckTheme {
        CompositionLocalProvider(LocalDeskSpacing provides AiryLandscapeDeskSpacing) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .oledAmbientDuotoneBackground()
            ) {
                PagerBottomDock(
                    pages = PreviewPages,
                    currentPageIndexProvider = { activeIndex },
                    showQuickControls = true,
                    availableWidth = 915.dp,
                    horizontalPadding = 0.dp,
                    verticalPadding = 0.dp,
                    isVerticalRail = true,
                    onOpenQuickHub = {},
                    onOpenSettings = {},
                    onJumpToPageIndex = {}
                )
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                ) {
                    content()
                }
            }
        }
    }
}

@Preview(name = "Home Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun HomeWithDockLightPreview() {
    PortraitLightShell(activeIndex = 0) {
        HomeOverviewPage(
            state = DeskUiState(),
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

@Preview(name = "Home Landscape Light + Rail", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun HomeLightLandscapePreview() {
    LandscapeLightShell(activeIndex = 0) {
        HomeOverviewPage(
            state = DeskUiState(),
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

@Preview(name = "Music Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun MusicWithDockLightPreview() {
    val state = DeskUiState()
    PortraitLightShell(activeIndex = 1) {
        MusicFocusOverlay(
            media = state.media,
            showLyricsSupport = true,
            onPlayPause = {},
            onNext = {},
            onPrevious = {},
            onSeek = {},
            onVolumeChange = {},
            onToggleMute = {},
            onSelectOutputDevice = {},
            onClose = {}
        )
    }
}

@Preview(name = "Music Landscape Light + Rail", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun MusicLandscapeLightPreview() {
    val state = DeskUiState()
    LandscapeLightShell(activeIndex = 1) {
        MusicFocusOverlay(
            media = state.media,
            showLyricsSupport = true,
            onPlayPause = {},
            onNext = {},
            onPrevious = {},
            onSeek = {},
            onVolumeChange = {},
            onToggleMute = {},
            onSelectOutputDevice = {},
            onClose = {}
        )
    }
}

@Preview(name = "Live Charts Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun LiveChartsLightPreview() {
    PortraitLightShell(activeIndex = 2) {
        DashboardScreenContent(
            hostState = HostTelemetryUiState(),
            onToggleMonitorService = {},
            onRefreshNow = {},
            onUpdateThresholds = {}
        )
    }
}

@Preview(name = "Live Charts Landscape Light + Rail", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun LiveChartsLandscapeLightPreview() {
    LandscapeLightShell(activeIndex = 2) {
        DashboardScreenContent(
            hostState = HostTelemetryUiState(),
            onToggleMonitorService = {},
            onRefreshNow = {},
            onUpdateThresholds = {}
        )
    }
}

@Preview(name = "Control Deck Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun ControlDeckWithDockLightPreview() {
    PortraitLightShell(activeIndex = 3) {
        ControlDeckGaugesPage(
            state = DeskUiState(),
            onMacroClick = {},
            onMacroLongPress = {},
            onPlayPause = {},
            onNext = {},
            onPrevious = {},
            onToggleMute = {},
            animationsEnabled = false
        )
    }
}

@Preview(name = "Control Deck Landscape Light + Rail", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun ControlDeckLandscapeLightPreview() {
    LandscapeLightShell(activeIndex = 3) {
        ControlDeckGaugesPage(
            state = DeskUiState(),
            onMacroClick = {},
            onMacroLongPress = {},
            onPlayPause = {},
            onNext = {},
            onPrevious = {},
            onToggleMute = {},
            animationsEnabled = false
        )
    }
}

@Preview(name = "Pages Pure Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun QuickDeckNavigatorLightPreview() {
    DeskDeckTheme {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground()
        ) {
            QuickDeckNavigatorDialog(
                pages = PreviewPages,
                currentPageIndex = 0,
                pcName = "WORKSTATION",
                connectionStatus = ConnectionStatus.CONNECTED,
                onSelectPage = {},
                onDismiss = {}
            )
        }
    }
}

@Preview(name = "Settings Connect Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun SettingsConnectionLightPreview() {
    val samplePin = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF"
    DeskDeckTheme {
        SettingsPreviewShell(
            selectedTab = 0,
            title = "Ajustes",
            status = "Conectado · Wi-Fi TLS 1.3"
        ) {
            BridgeConnectionTabContent(
                bridgeState = BridgeSettingsUiState(
                    config = BridgeConfig(
                        mode = ConnectionMode.WIFI_LAN,
                        host = "192.168.1.42",
                        port = 8765,
                        certSha256 = samplePin
                    )
                ),
                mode = ConnectionMode.WIFI_LAN,
                onModeChange = {},
                pcName = "WORKSTATION",
                onPcNameChange = {},
                portText = "8765",
                onPortTextChange = {},
                host = "192.168.1.42",
                onHostChange = {},
                certSha256 = samplePin,
                onCertSha256Change = {},
                token = "",
                onTokenChange = {},
                autoReconnect = true,
                onAutoReconnectChange = {},
                endpointCheck = EndpointValidationResult(
                    isAllowed = true,
                    scopeLabel = "LAN TLS 1.3",
                    reason = "Conexión local cifrada verificada."
                ),
                onOpenQrTab = {},
                onTestHealth = {},
                onSaveAndConnect = {},
                onDisconnect = {},
                onRetryReconnect = {},
                itemGap = 12.dp,
                controlHeight = 38.dp
            )
        }
    }
}

@Preview(name = "Settings Preferences Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun SettingsPreferencesLightPreview() {
    DeskDeckTheme {
        SettingsPreviewShell(
            selectedTab = 2,
            title = "Ajustes",
            status = "Vista previa"
        ) {
            PreferencesAppearanceSection(
                splashStyle = AppSplashStyle.EDITORIAL_FULL_BLEED,
                language = AppLanguage.SPANISH,
                ambientMotionEnabled = true,
                showBottomQuickControls = true,
                onSetSplashStyle = {},
                onPreviewSplashStyle = {},
                onSetAppLanguage = {},
                onSetAmbientMotionEnabled = {},
                onSetShowBottomQuickControls = {}
            )
            Spacer(modifier = Modifier.height(12.dp))
            BridgeProtocolSpecCard()
        }
    }
}

@Preview(name = "Settings Landscape 2-Column Light", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun SettingsLandscapeLightPreview() {
    DeskDeckTheme {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground()
        ) {
            BridgeSettingsDialog(
                bridgeState = BridgeSettingsUiState(
                    config = BridgeConfig(
                        mode = ConnectionMode.WIFI_LAN,
                        host = "192.168.1.42",
                        port = 8765,
                        pcName = "WORKSTATION"
                    )
                ),
                hostSettings = HostMonitorSettingsState(),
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
}

@Preview(name = "PC Controls Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun PcControlsLightPreview() {
    PortraitLightShell(activeIndex = 4) {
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

@Preview(name = "Agents Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun AgentsNotchLightPreview() {
    PortraitLightShell(activeIndex = 5) {
        AgentsNotchPage(
            state = DeskUiState(),
            onReplyAgentPrompt = { _, _, _ -> },
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Agents Landscape Light", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun AgentsLandscapeLightPreview() {
    LandscapeLightShell(activeIndex = 5) {
        AgentsNotchPage(
            state = DeskUiState(),
            onReplyAgentPrompt = { _, _, _ -> },
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Notch & Shelf Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun NotchShelfLightPreview() {
    PortraitLightShell(activeIndex = 6) {
        NotchControlsPage(
            state = DeskUiState(),
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Stay Awake Portrait Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun StayAwakeLightPreview() {
    PortraitLightShell(activeIndex = 7) {
        StayAwakePage(
            state = DeskUiState(),
            onSetDurationMinutes = {},
            onToggleStayAwake = {}
        )
    }
}

@Composable
private fun SettingsPreviewShell(
    selectedTab: Int,
    title: String,
    status: String,
    content: @Composable () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .oledAmbientDuotoneBackground()
            .padding(horizontal = 14.dp, vertical = 28.dp)
    ) {
        Surface(
            color = DeskSurface,
            shape = RoundedCornerShape(26.dp),
            border = BorderStroke(1.dp, OledGlassBorder),
            modifier = Modifier.fillMaxSize()
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(18.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Column {
                        Text(
                            text = title,
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold),
                            color = DeskTextPrimary
                        )
                        Text(
                            text = status,
                            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.5.sp),
                            color = DeskTextSecondary
                        )
                    }
                    Surface(
                        shape = CircleShape,
                        color = OledGlassControl,
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        modifier = Modifier.size(32.dp)
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                Icons.Rounded.Close,
                                contentDescription = null,
                                tint = DeskTextSecondary,
                                modifier = Modifier.size(16.dp)
                            )
                        }
                    }
                }

                Spacer(modifier = Modifier.height(12.dp))

                IosSegmentedControl(
                    options = listOf("Conexión", "Espacio", "Preferencias"),
                    selectedIndex = selectedTab,
                    onSelect = {},
                    height = 34.dp
                )

                Spacer(modifier = Modifier.height(12.dp))

                Column(
                    modifier = Modifier
                        .weight(1f)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    content()
                }
            }
        }
    }
}
