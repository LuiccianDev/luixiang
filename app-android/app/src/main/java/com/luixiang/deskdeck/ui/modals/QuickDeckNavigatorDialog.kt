package com.luixiang.deskdeck.ui.modals

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Dashboard
import androidx.compose.material.icons.rounded.DashboardCustomize
import androidx.compose.material.icons.rounded.EditNote
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.QueryStats
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.SmartToy
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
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
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import com.luixiang.deskdeck.ui.subtitleRes
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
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
import com.luixiang.deskdeck.ui.titleRes

/**
 * Pure Pages quick-jump dialog reachable from the floating dock / left rail.
 * Displays strictly the active pages (2 columns in portrait, 3 columns in landscape)
 * with zero duplicate theme, Aurora, bar visibility, or Settings controls.
 */
@Composable
fun QuickDeckNavigatorDialog(
    pages: List<DeskPageId>,
    currentPageIndex: Int,
    pcName: String,
    connectionStatus: ConnectionStatus,
    onSelectPage: (DeskPageId) -> Unit,
    onDismiss: () -> Unit
) {
    val dotColor = when (connectionStatus) {
        ConnectionStatus.CONNECTED -> AccentGreen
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
            BoxWithConstraints {
                val isWide = maxWidth >= 600.dp
                val columns = if (isWide) 3 else 2

                Box(
                    modifier = Modifier
                        .fillMaxWidth(0.94f)
                        .widthIn(max = if (isWide) 760.dp else 440.dp)
                        .deskGlassSurface(
                            shape = RoundedCornerShape(26.dp),
                            elevation = DeskCardElevation.HERO
                        )
                        .testTag("quick_navigator_dialog")
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(18.dp),
                        verticalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                                modifier = Modifier.weight(1f)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(34.dp)
                                        .clip(CircleShape)
                                        .background(OledActiveSoftTint),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.GridView,
                                        contentDescription = null,
                                        tint = OledActiveLimeInk,
                                        modifier = Modifier.size(17.dp)
                                    )
                                }
                                Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                                    Text(
                                        text = stringResource(R.string.pages_sheet_title),
                                        style = MaterialTheme.typography.titleMedium.copy(
                                            fontSize = 17.sp,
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
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .background(OledGlassControl)
                                    .testTag("quick_hub_close_btn")
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Close,
                                    contentDescription = stringResource(R.string.cd_close),
                                    tint = DeskTextSecondary,
                                    modifier = Modifier.size(17.dp)
                                )
                            }
                        }

                        LazyVerticalGrid(
                            columns = GridCells.Fixed(columns),
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f, fill = false)
                                .heightIn(min = 96.dp, max = if (isWide) 280.dp else 480.dp)
                                .testTag("quick_hub_pages_grid"),
                            contentPadding = PaddingValues(vertical = 2.dp),
                            horizontalArrangement = Arrangement.spacedBy(9.dp),
                            verticalArrangement = Arrangement.spacedBy(9.dp)
                        ) {
                            itemsIndexed(
                                items = pages,
                                key = { _, page -> page.name },
                                contentType = { _, _ -> "quick_page_tile" }
                            ) { index, page ->
                                val selected = index == currentPageIndex
                                val cardShape = RoundedCornerShape(16.dp)
                                val bg = if (selected) OledActiveSoftTint else Color(0xFFFFFFFF)
                                val borderColor = if (selected) Color(0xFFF6C9DA) else OledGlassBorder
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .minimumInteractiveComponentSize()
                                        .clip(cardShape)
                                        .background(bg)
                                        .border(BorderStroke(1.dp, borderColor), cardShape)
                                        .clickable {
                                            onSelectPage(page)
                                            onDismiss()
                                        }
                                        .padding(horizontal = 11.dp, vertical = 10.dp)
                                        .testTag("quick_jump_${page.name}"),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(9.dp)
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(30.dp)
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
                                                fontSize = 12.sp,
                                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                            ),
                                            color = DeskTextPrimary,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                        Text(
                                            text = stringResource(page.subtitleRes()),
                                            style = MaterialTheme.typography.bodySmall.copy(fontSize = 10.sp),
                                            color = DeskTextMuted,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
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
