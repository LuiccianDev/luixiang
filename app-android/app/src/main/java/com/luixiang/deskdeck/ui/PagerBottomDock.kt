package com.luixiang.deskdeck.ui

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassSurfaceSubtle

@Composable
internal fun PagerBottomDock(
    pages: List<DeskPageId>,
    currentPageIndexProvider: () -> Int,
    showQuickControls: Boolean,
    availableWidth: Dp,
    horizontalPadding: Dp,
    verticalPadding: Dp,
    onOpenQuickHub: () -> Unit,
    onOpenSettings: () -> Unit,
    onJumpToPageIndex: (Int) -> Unit
) {
    val currentPageIndex = currentPageIndexProvider()
    val currentPage = pages.getOrNull(currentPageIndex)
    val showWideLabels = availableWidth >= 560.dp
    val dotGap = if (availableWidth < 420.dp && showQuickControls) 4.dp else 6.dp

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = horizontalPadding, vertical = verticalPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        if (showQuickControls) {
            Row(
                modifier = Modifier
                    .height(30.dp)
                    .clip(CircleShape)
                    .background(OledGlassSurfaceSubtle)
                    .border(0.6.dp, OledGlassBorder, CircleShape)
                    .clickable(onClick = onOpenQuickHub)
                    .padding(horizontal = 10.dp)
                    .testTag("quick_pages_launcher"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.GridView,
                    contentDescription = stringResource(R.string.cd_open_quick_hub),
                    tint = OledActiveLimeInk,
                    modifier = Modifier.size(13.dp)
                )
                Text(
                    text = if (showWideLabels && currentPage != null) {
                        "${currentPageIndex + 1}/${pages.size} · ${currentPage.title}"
                    } else {
                        "${currentPageIndex + 1}/${pages.size}"
                    },
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        @OptIn(ExperimentalFoundationApi::class)
        Box(
            modifier = Modifier
                .weight(1f)
                .combinedClickable(
                    onClick = { if (!showQuickControls) onOpenQuickHub() },
                    onLongClick = onOpenQuickHub
                ),
            contentAlignment = Alignment.Center
        ) {
            Row(
                modifier = Modifier
                    .padding(horizontal = 6.dp, vertical = 4.dp)
                    .testTag("pager_floating_dock"),
                horizontalArrangement = Arrangement.spacedBy(dotGap, Alignment.CenterHorizontally),
                verticalAlignment = Alignment.CenterVertically
            ) {
                pages.forEachIndexed { idx, page ->
                    val selected = currentPageIndex == idx
                    val dotWidth by animateDpAsState(
                        targetValue = if (selected) 16.dp else 4.dp,
                        animationSpec = DeskPageMotionDefaults.silkyDpSpringSpec(),
                        label = "pager_dot_width"
                    )
                    Box(
                        modifier = Modifier
                            .height(4.dp)
                            .width(dotWidth)
                            .clip(CircleShape)
                            .background(
                                if (selected) OledCtaWhite else DeskTextPrimary.copy(alpha = 0.22f)
                            )
                            .clickable {
                                if (selected) {
                                    onOpenQuickHub()
                                } else {
                                    onJumpToPageIndex(idx)
                                }
                            }
                            .testTag("page_dot_${page.name}")
                    )
                }
            }
        }

        if (showQuickControls) {
            Row(
                modifier = Modifier
                    .height(30.dp)
                    .clip(CircleShape)
                    .background(OledGlassSurfaceSubtle)
                    .border(0.6.dp, OledGlassBorder, CircleShape)
                    .clickable(onClick = onOpenSettings)
                    .padding(horizontal = if (showWideLabels) 10.dp else 9.dp)
                    .testTag("quick_settings_launcher"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Tune,
                    contentDescription = stringResource(R.string.cd_open_bridge_settings),
                    tint = DeskTextSecondary,
                    modifier = Modifier.size(13.dp)
                )
                if (showWideLabels) {
                    Text(
                        text = stringResource(R.string.desk_tab_bridge_short),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 10.5.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary,
                        maxLines = 1
                    )
                }
            }
        }
    }
}
