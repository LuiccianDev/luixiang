package com.example.ui.previews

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
import com.example.data.bridge.EndpointValidationResult
import com.example.data.model.AppLanguage
import com.example.data.model.AppSplashStyle
import com.example.data.model.AppThemeMode
import com.example.data.model.BridgeConfig
import com.example.data.model.ConnectionMode
import com.example.ui.components.EditorialSplashOverlay
import com.example.ui.components.oledAmbientDuotoneBackground
import com.example.ui.modals.BridgeConnectionTabContent
import com.example.ui.modals.BridgeProtocolSpecCard
import com.example.ui.modals.ThemeAppearanceSection
import com.example.ui.pages.HomeOverviewPage
import com.example.ui.theme.DeskDeckTheme
import com.example.ui.theme.DeskSurface
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.IsDeskDarkTheme
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledOnActiveLime
import com.example.viewmodel.BridgeSettingsUiState
import com.example.viewmodel.DeskUiState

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
