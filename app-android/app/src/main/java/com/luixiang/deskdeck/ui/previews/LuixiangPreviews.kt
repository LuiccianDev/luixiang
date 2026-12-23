package com.luixiang.deskdeck.ui.previews

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.data.bridge.EndpointValidationResult
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.components.oledAmbientDuotoneBackground
import com.luixiang.deskdeck.ui.modals.BridgeConnectionTabContent
import com.luixiang.deskdeck.ui.modals.BridgeProtocolSpecCard
import com.luixiang.deskdeck.ui.modals.ThemeAppearanceSection
import com.luixiang.deskdeck.ui.pages.AgentsNotchPage
import com.luixiang.deskdeck.ui.pages.NotchControlsPage
import com.luixiang.deskdeck.ui.pages.ControlDeckGaugesPage
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.pages.MusicFocusOverlay
import com.luixiang.deskdeck.ui.pages.NotesSyncPage
import com.luixiang.deskdeck.ui.pages.PcControlsAudioPage
import com.luixiang.deskdeck.ui.pages.StayAwakePage
import com.luixiang.deskdeck.ui.screens.DashboardScreenContent
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.IsDeskDarkTheme
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import com.luixiang.deskdeck.viewmodel.DeskUiState

@Preview(name = "Splash Editorial Cover", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun EditorialSplashCoverPreview() {
    DeskDeckTheme(darkTheme = false) {
        EditorialSplashOverlay(
            style = AppSplashStyle.EDITORIAL_FULL_BLEED,
            isDarkTheme = false,
            isPreview = true,
            animationsEnabled = false,
            onFinished = {}
        )
    }
}

@Preview(name = "Home Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun HomeDarkPreview() {
    DeskDeckTheme(darkTheme = true) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground(isDark = true)
        ) {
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
}

@Preview(name = "Home Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun HomeLightPreview() {
    DeskDeckTheme(darkTheme = false) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground(isDark = false)
        ) {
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
}

@Preview(name = "Home Dark Landscape", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun HomeDarkLandscapePreview() {
    DeskDeckTheme(darkTheme = true) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground(isDark = true)
        ) {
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
}

@Preview(name = "Home Light Landscape", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun HomeLightLandscapePreview() {
    DeskDeckTheme(darkTheme = false) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground(isDark = false)
        ) {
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
}

@Preview(name = "Settings Display Light", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun SettingsDisplayLightPreview() {
    DeskDeckTheme(darkTheme = false) {
        SettingsPreviewShell(
            selectedTab = 1,
            title = "Ajustes",
            status = "Vista previa"
        ) {
            ThemeAppearanceSection(
                themeMode = AppThemeMode.LIGHT,
                splashStyle = AppSplashStyle.EDITORIAL_FULL_BLEED,
                language = AppLanguage.SPANISH,
                ambientMotionEnabled = true,
                showBottomQuickControls = true,
                onSetThemeMode = {},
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

@Preview(name = "Settings Connect Dark", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun SettingsConnectionDarkPreview() {
    val samplePin = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF"
    DeskDeckTheme(darkTheme = true) {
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
            .oledAmbientDuotoneBackground(isDark = IsDeskDarkTheme)
            .padding(horizontal = 14.dp, vertical = 28.dp)
    ) {
        Surface(
            color = DeskSurface,
            shape = RoundedCornerShape(26.dp),
            border = BorderStroke(0.75.dp, OledGlassBorder),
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
                        border = BorderStroke(0.65.dp, OledGlassBorder),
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

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(CircleShape)
                        .background(DeskSurfaceElevated)
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(3.dp)
                ) {
                    listOf("Conexión", "Pantalla", "Info").forEachIndexed { idx, label ->
                        val active = idx == selectedTab
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(34.dp)
                                .clip(CircleShape)
                                .background(if (active) OledActiveLime else Color.Transparent),
                            contentAlignment = Alignment.Center
                        ) {
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelLarge.copy(
                                    fontSize = 12.sp,
                                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium
                                ),
                                color = if (active) OledOnActiveLime else DeskTextSecondary
                            )
                        }
                    }
                }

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

@Composable
private fun PagePreviewBackdrop(
    darkTheme: Boolean,
    content: @Composable () -> Unit
) {
    DeskDeckTheme(darkTheme = darkTheme) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .oledAmbientDuotoneBackground(isDark = darkTheme)
        ) {
            content()
        }
    }
}

@Preview(name = "Music Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun MusicDarkPreview() {
    val state = DeskUiState()
    PagePreviewBackdrop(darkTheme = true) {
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

@Preview(name = "Music Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun MusicLightPreview() {
    val state = DeskUiState()
    PagePreviewBackdrop(darkTheme = false) {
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

@Preview(name = "Live Charts Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun LiveChartsDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
        DashboardScreenContent(
            hostState = HostTelemetryUiState(),
            onToggleMonitorService = {},
            onRefreshNow = {},
            onUpdateThresholds = {},
            themeMode = AppThemeMode.DARK
        )
    }
}

@Preview(name = "Live Charts Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun LiveChartsLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
        DashboardScreenContent(
            hostState = HostTelemetryUiState(),
            onToggleMonitorService = {},
            onRefreshNow = {},
            onUpdateThresholds = {},
            themeMode = AppThemeMode.LIGHT
        )
    }
}

@Preview(name = "Control Deck Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun ControlDeckDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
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

@Preview(name = "Control Deck Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun ControlDeckLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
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

@Preview(name = "PC Controls Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun PcControlsDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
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

@Preview(name = "PC Controls Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun PcControlsLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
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

@Preview(name = "Agents Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun AgentsNotchDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
        AgentsNotchPage(
            state = DeskUiState(),
            onReplyAgentPrompt = { _, _, _ -> },
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Agents Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun AgentsNotchLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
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
    PagePreviewBackdrop(darkTheme = false) {
        AgentsNotchPage(
            state = DeskUiState(),
            onReplyAgentPrompt = { _, _, _ -> },
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Notch & Shelf Landscape Light", showBackground = true, widthDp = 915, heightDp = 412)
@Composable
fun NotchShelfLandscapeLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
        NotchControlsPage(
            state = DeskUiState(),
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Notch & Shelf Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun NotchShelfDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
        NotchControlsPage(
            state = DeskUiState(),
            onTriggerNotchControl = { _, _ -> },
            onPushShelfItem = { _, _, _ -> }
        )
    }
}

@Preview(name = "Stay Awake Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun StayAwakeDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
        StayAwakePage(
            state = DeskUiState(),
            onSetDurationMinutes = {},
            onToggleStayAwake = {}
        )
    }
}

@Preview(name = "Stay Awake Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun StayAwakeLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
        StayAwakePage(
            state = DeskUiState(),
            onSetDurationMinutes = {},
            onToggleStayAwake = {}
        )
    }
}

@Preview(name = "Notes Dark OLED", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun NotesDarkPreview() {
    PagePreviewBackdrop(darkTheme = true) {
        NotesSyncPage(
            state = DeskUiState(),
            onUpsertNote = { _, _, _, _ -> },
            onTogglePin = {},
            onDeleteNote = {}
        )
    }
}

@Preview(name = "Notes Light Ivory", showBackground = true, widthDp = 412, heightDp = 915)
@Composable
fun NotesLightPreview() {
    PagePreviewBackdrop(darkTheme = false) {
        NotesSyncPage(
            state = DeskUiState(),
            onUpsertNote = { _, _, _, _ -> },
            onTogglePin = {},
            onDeleteNote = {}
        )
    }
}
