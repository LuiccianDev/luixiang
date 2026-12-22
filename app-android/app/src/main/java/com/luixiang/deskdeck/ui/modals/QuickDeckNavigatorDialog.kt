package com.luixiang.deskdeck.ui.modals

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DashboardCustomize
import androidx.compose.material.icons.rounded.Dashboard
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.DeveloperBoard
import androidx.compose.material.icons.rounded.EditNote
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.MonitorHeart
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Podcasts
import androidx.compose.material.icons.rounded.QueryStats
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.SmartToy
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material.icons.rounded.Webhook
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.titleRes
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledGlassSurfaceSubtle
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum

/**
 * Global Quick Navigator modal reachable from any page via the discreet bottom bar.
 * Allows 1-tap jumps across all active pages, instant theme & aurora switching,
 * toggling Desk Mode bottom controls visibility, and opening full Bridge Settings.
 */
@Composable
fun QuickDeckNavigatorDialog(
    pages: List<DeskPageId>,
    currentPageIndex: Int,
    pcName: String,
    connectionStatus: ConnectionStatus,
    themeMode: AppThemeMode,
    ambientMotionEnabled: Boolean,
    showBottomQuickControls: Boolean,
    onSelectPage: (DeskPageId) -> Unit,
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetAmbientMotionEnabled: (Boolean) -> Unit,
    onSetShowBottomQuickControls: (Boolean) -> Unit,
    onOpenBridgeSettings: () -> Unit,
    onDismiss: () -> Unit
) {
    val dotColor = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> OledTelemetryPlatinum
        ConnectionStatus.CONNECTING,
        ConnectionStatus.PREVIEW -> AccentAmber
        ConnectionStatus.ERROR -> AccentCoral
    }
    val statusLabel = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> stringResource(R.string.quick_hub_live)
        ConnectionStatus.CONNECTING -> stringResource(R.string.status_sync)
        ConnectionStatus.PREVIEW -> stringResource(R.string.status_preview)
        ConnectionStatus.ERROR -> stringResource(R.string.status_offline)
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        com.luixiang.deskdeck.ui.theme.ProvideAppLocale {
        Box(
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .widthIn(max = 580.dp)
                .deskGlassSurface(
                    shape = RoundedCornerShape(24.dp),
                    elevation = DeskCardElevation.HERO
                )
                .testTag("quick_navigator_dialog")
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                // Header: Title + Host Status + Close button
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(9.dp),
                        modifier = Modifier.weight(1f)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(CircleShape)
                                .background(OledActiveLimeInk.copy(alpha = 0.14f)),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.GridView,
                                contentDescription = null,
                                tint = OledActiveLimeInk,
                                modifier = Modifier.size(16.dp)
                            )
                        }
                        Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text(
                                text = stringResource(R.string.quick_hub_title),
                                style = MaterialTheme.typography.titleMedium.copy(
                                    fontSize = 15.sp,
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = DeskTextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(6.dp)
                                        .clip(CircleShape)
                                        .background(dotColor)
                                )
                                Text(
                                    text = "$pcName · $statusLabel",
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontFamily = JetBrainsMono,
                                        fontSize = 10.sp
                                    ),
                                    color = DeskTextSecondary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }

                    IconButton(
                        onClick = onDismiss,
                        modifier = Modifier
                            .size(36.dp)
                            .clip(CircleShape)
                            .background(OledGlassControl)
                            .testTag("quick_hub_close_btn")
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = stringResource(R.string.cd_close),
                            tint = DeskTextSecondary,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }

                // Quick Theme Switcher (System · Light · Dark)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(CircleShape)
                        .background(DeskSurface)
                        .border(0.65.dp, OledGlassBorder, CircleShape)
                        .padding(3.dp)
                        .testTag("quick_hub_theme_switcher"),
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    AppThemeMode.entries.forEach { mode ->
                        val selected = themeMode == mode
                        val icon = when (mode) {
                            AppThemeMode.SYSTEM -> Icons.Rounded.BrightnessAuto
                            AppThemeMode.LIGHT -> Icons.Rounded.LightMode
                            AppThemeMode.DARK -> Icons.Rounded.DarkMode
                        }
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .height(32.dp)
                                .clip(CircleShape)
                                .background(if (selected) OledActiveLime else Color.Transparent)
                                .clickable { onSetThemeMode(mode) }
                                .padding(horizontal = 8.dp)
                                .testTag("quick_theme_mode_${mode.name}"),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.Center
                        ) {
                            Icon(
                                imageVector = icon,
                                contentDescription = null,
                                tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                                modifier = Modifier.size(13.5.dp)
                            )
                            Spacer(modifier = Modifier.width(4.dp))
                            Text(
                                text = stringResource(mode.labelRes()),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontSize = 11.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                ),
                                color = if (selected) OledOnActiveLime else DeskTextSecondary,
                                maxLines = 1
                            )
                        }
                    }
                }

                // Quick Toggles Row: Living Aurora + Desk Mode Visibility
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    QuickStatusChip(
                        icon = Icons.Rounded.AutoAwesome,
                        label = stringResource(R.string.quick_hub_aurora),
                        active = ambientMotionEnabled,
                        onClick = { onSetAmbientMotionEnabled(!ambientMotionEnabled) },
                        modifier = Modifier
                            .weight(1f)
                            .testTag("quick_hub_aurora_toggle")
                    )
                    QuickStatusChip(
                        icon = if (showBottomQuickControls) Icons.Rounded.Visibility else Icons.Rounded.VisibilityOff,
                        label = if (showBottomQuickControls) stringResource(R.string.quick_hub_bar_on) else stringResource(R.string.quick_hub_desk_only),
                        active = !showBottomQuickControls,
                        onClick = { onSetShowBottomQuickControls(!showBottomQuickControls) },
                        modifier = Modifier
                            .weight(1f)
                            .testTag("quick_hub_desk_mode_toggle")
                    )
                }

                // Active Pages Jump Grid
                Text(
                    text = stringResource(R.string.quick_hub_pages_header).uppercase(),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 10.sp,
                        letterSpacing = 0.8.sp
                    ),
                    color = DeskTextMuted
                )

                LazyVerticalGrid(
                    columns = GridCells.Adaptive(minSize = 148.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f, fill = false)
                        .heightIn(min = 96.dp, max = 264.dp)
                        .testTag("quick_hub_pages_grid"),
                    contentPadding = PaddingValues(vertical = 2.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    itemsIndexed(
                        items = pages,
                        key = { _, page -> page.name },
                        contentType = { _, _ -> "quick_page_tile" }
                    ) { index, page ->
                        val selected = index == currentPageIndex
                        val cardShape = RoundedCornerShape(14.dp)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .minimumInteractiveComponentSize()
                                .clip(cardShape)
                                .background(
                                    if (selected) OledActiveLime.copy(alpha = 0.16f)
                                    else OledGlassSurfaceSubtle
                                )
                                .border(
                                    width = if (selected) 1.dp else 0.6.dp,
                                    color = if (selected) OledActiveLimeInk.copy(alpha = 0.55f) else OledGlassBorder,
                                    shape = cardShape
                                )
                                .clickable {
                                    onSelectPage(page)
                                    onDismiss()
                                }
                                .padding(horizontal = 10.dp, vertical = 9.dp)
                                .testTag("quick_jump_${page.name}"),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(28.dp)
                                    .clip(CircleShape)
                                    .background(if (selected) OledActiveLime else OledGlassControl),
                                contentAlignment = Alignment.Center
                            ) {
                                Icon(
                                    imageVector = iconForDeskPage(page),
                                    contentDescription = null,
                                    tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                                    modifier = Modifier.size(15.dp)
                                )
                            }
                            Column(
                                modifier = Modifier.weight(1f),
                                verticalArrangement = Arrangement.spacedBy(1.dp)
                            ) {
                                Text(
                                    text = "${index + 1}. ${stringResource(page.titleRes())}",
                                    style = MaterialTheme.typography.labelMedium.copy(
                                        fontSize = 11.5.sp,
                                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                    ),
                                    color = DeskTextPrimary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    text = page.subtitle,
                                    style = MaterialTheme.typography.bodySmall.copy(fontSize = 9.5.sp),
                                    color = DeskTextMuted,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }
                }

                // Primary CTA to full Bridge & Deck Settings
                Button(
                    onClick = {
                        onDismiss()
                        onOpenBridgeSettings()
                    },
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = OledCtaWhite,
                        contentColor = OledOnCtaWhite
                    ),
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(36.dp)
                        .testTag("quick_hub_open_bridge_btn")
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Tune,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = stringResource(R.string.quick_hub_open_bridge),
                        style = MaterialTheme.typography.labelLarge.copy(
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold
                        )
                    )
                }
            }
        }
        }
    }
}

@Composable
private fun QuickStatusChip(
    icon: ImageVector,
    label: String,
    active: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(12.dp),
        color = if (active) OledActiveLime.copy(alpha = 0.16f) else OledGlassSurfaceSubtle,
        border = BorderStroke(
            width = 0.65.dp,
            color = if (active) OledActiveLimeInk.copy(alpha = 0.48f) else OledGlassBorder
        ),
        modifier = modifier.height(36.dp)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = if (active) OledActiveLimeInk else DeskTextSecondary,
                modifier = Modifier.size(14.dp)
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 11.sp,
                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

private fun iconForDeskPage(page: DeskPageId): ImageVector = when (page) {
    DeskPageId.HOME -> Icons.Rounded.Home
    DeskPageId.MUSIC -> Icons.Rounded.MusicNote
    DeskPageId.TELEMETRY_DASHBOARD -> Icons.Rounded.QueryStats
    DeskPageId.DECK_GAUGES -> Icons.Rounded.Dashboard
    DeskPageId.PC_CONTROLS -> Icons.Rounded.Equalizer
    DeskPageId.AGENTS_NOTCH -> Icons.Rounded.SmartToy
    DeskPageId.NOTCH_CONTROLS -> Icons.Rounded.DashboardCustomize
    DeskPageId.STAY_AWAKE -> Icons.Rounded.Schedule
    DeskPageId.NOTES -> Icons.Rounded.EditNote
    DeskPageId.PRODUCTIVITY -> Icons.Rounded.Timer
}
