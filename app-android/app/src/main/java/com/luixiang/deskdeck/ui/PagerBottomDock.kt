package com.luixiang.deskdeck.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.FloatingDockActiveBubble
import com.luixiang.deskdeck.ui.theme.FloatingDockActiveIcon
import com.luixiang.deskdeck.ui.theme.FloatingDockBorder
import com.luixiang.deskdeck.ui.theme.FloatingDockInactiveIcon
import com.luixiang.deskdeck.ui.theme.FloatingDockSurface
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime

private data class DockShortcut(
    val pageId: DeskPageId,
    val drawableRes: Int,
    val contentDescriptionRes: Int
)

private val PrimaryDockShortcuts = listOf(
    DockShortcut(DeskPageId.HOME, LucideR.drawable.lucide_ic_house, R.string.cd_dock_home),
    DockShortcut(DeskPageId.MUSIC, LucideR.drawable.lucide_ic_music, R.string.cd_dock_music),
    DockShortcut(
        DeskPageId.TELEMETRY_DASHBOARD,
        LucideR.drawable.lucide_ic_chart_no_axes_column_increasing,
        R.string.cd_dock_charts
    ),
    DockShortcut(DeskPageId.DECK_GAUGES, LucideR.drawable.lucide_ic_zap, R.string.cd_dock_deck)
)

/**
 * Floating Frosted Porcelain Light navigation dock with 6 unique Lucide slots:
 * Home · Music · Live Charts · Control Deck | Pages · Settings.
 *
 * - Portrait (`isVerticalRail = false`): centered bottom pill (`48.dp` height).
 * - Landscape (`isVerticalRail = true`): left vertical rail (`52.dp` width) freeing 100% vertical space.
 */
@OptIn(ExperimentalFoundationApi::class)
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
    onJumpToPageIndex: (Int) -> Unit,
    isVerticalRail: Boolean = false,
    isSettingsOpen: Boolean = false,
    modifier: Modifier = Modifier
) {
    val currentPageIndex = currentPageIndexProvider()
    val currentPage = pages.getOrNull(currentPageIndex)
    val isCompact = !isVerticalRail && (availableWidth < 360.dp || verticalPadding <= 4.dp)
    val capsuleHeight = if (isCompact) 44.dp else 48.dp
    val slotSize = when {
        isVerticalRail -> 38.dp
        isCompact -> 34.dp
        else -> 38.dp
    }
    val iconSize = if (isCompact) 16.dp else 18.dp
    val innerPad = if (isCompact) 3.dp else 4.dp
    val slotGap = if (isCompact) 2.dp else 3.dp

    val dockSurface = FloatingDockSurface
    val dockBorder = FloatingDockBorder
    val activeBubble = FloatingDockActiveBubble
    val activeIconColor = FloatingDockActiveIcon
    val inactiveIconColor = FloatingDockInactiveIcon

    val capsuleModifier = Modifier
        .shadow(
            elevation = if (isVerticalRail) 8.dp else 10.dp,
            shape = CircleShape,
            clip = false,
            ambientColor = Color(0x14111113),
            spotColor = Color(0x14111113)
        )
        .clip(CircleShape)
        .background(dockSurface)
        .border(width = 1.dp, color = dockBorder, shape = CircleShape)

    val activeShortcutIndex = PrimaryDockShortcuts.indexOfFirst { it.pageId == currentPage }
    val isPrimaryShortcutActive = !isSettingsOpen && activeShortcutIndex >= 0
    val isSecondaryPageActive = !isSettingsOpen && currentPage != null && activeShortcutIndex < 0
    val primaryStep = if (isVerticalRail) slotSize + 4.dp else slotSize + slotGap
    val slidingPrimaryIndex = if (activeShortcutIndex >= 0) activeShortcutIndex else 0
    val slidingOffset by animateDpAsState(
        targetValue = primaryStep * slidingPrimaryIndex,
        animationSpec = DeskPageMotionDefaults.dockIndicatorSpringSpec(),
        label = "dock_sliding_pill_offset"
    )
    val slidingAlpha by animateFloatAsState(
        targetValue = if (isPrimaryShortcutActive) 1f else 0f,
        animationSpec = DeskPageMotionDefaults.silkySpringSpec(),
        label = "dock_sliding_pill_alpha"
    )

    if (isVerticalRail) {
        Box(
            modifier = modifier
                .fillMaxHeight()
                .padding(start = 10.dp, top = 8.dp, bottom = 8.dp),
            contentAlignment = Alignment.Center
        ) {
            if (!showQuickControls) {
                Column(
                    modifier = Modifier
                        .width(46.dp)
                        .then(capsuleModifier)
                        .combinedClickable(
                            onClick = onOpenQuickHub,
                            onLongClick = onOpenSettings
                        )
                        .padding(vertical = 12.dp)
                        .testTag("pager_floating_dock"),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        painter = painterResource(LucideR.drawable.lucide_ic_layout_grid),
                        contentDescription = stringResource(R.string.cd_open_quick_hub),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(16.dp)
                    )
                    Text(
                        text = "${currentPageIndex + 1}/${pages.size.coerceAtLeast(1)}",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 9.5.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary
                    )
                }
            } else {
                Column(
                    modifier = Modifier
                        .width(52.dp)
                        .fillMaxHeight()
                        .then(capsuleModifier)
                        .padding(vertical = 6.dp)
                        .testTag("pager_floating_dock"),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.SpaceBetween
                ) {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Box {
                            Box(
                                modifier = Modifier
                                    .offset(y = slidingOffset)
                                    .size(slotSize)
                                    .graphicsLayer { alpha = slidingAlpha }
                                    .clip(CircleShape)
                                    .background(activeBubble)
                            )
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(4.dp)
                            ) {
                                PrimaryDockShortcuts.forEach { shortcut ->
                                    val targetIdx = pages.indexOf(shortcut.pageId)
                                    val isSelected = !isSettingsOpen && currentPage == shortcut.pageId
                                    DockIconSlot(
                                        drawableRes = shortcut.drawableRes,
                                        contentDescription = stringResource(shortcut.contentDescriptionRes),
                                        selected = isSelected,
                                        enabled = targetIdx >= 0,
                                        showSecondaryDot = false,
                                        drawOwnBubble = false,
                                        size = slotSize,
                                        iconSize = iconSize,
                                        activeBubble = activeBubble,
                                        activeIconColor = activeIconColor,
                                        inactiveIconColor = inactiveIconColor,
                                        onClick = {
                                            if (targetIdx >= 0) onJumpToPageIndex(targetIdx) else onOpenQuickHub()
                                        },
                                        modifier = Modifier.testTag("dock_nav_${shortcut.pageId.name}")
                                    )
                                }
                            }
                        }

                        DockIconSlot(
                            drawableRes = LucideR.drawable.lucide_ic_layout_grid,
                            contentDescription = stringResource(R.string.cd_open_quick_hub),
                            selected = isSecondaryPageActive,
                            enabled = true,
                            showSecondaryDot = isSecondaryPageActive,
                            drawOwnBubble = true,
                            size = slotSize,
                            iconSize = iconSize,
                            activeBubble = activeBubble,
                            activeIconColor = activeIconColor,
                            inactiveIconColor = inactiveIconColor,
                            onClick = onOpenQuickHub,
                            modifier = Modifier.testTag("quick_pages_launcher")
                        )
                    }

                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .width(22.dp)
                                .height(1.dp)
                                .background(dockBorder)
                        )
                        DockIconSlot(
                            drawableRes = LucideR.drawable.lucide_ic_settings,
                            contentDescription = stringResource(R.string.cd_dock_settings),
                            selected = isSettingsOpen,
                            enabled = true,
                            showSecondaryDot = false,
                            size = slotSize,
                            iconSize = iconSize,
                            activeBubble = activeBubble,
                            activeIconColor = activeIconColor,
                            inactiveIconColor = inactiveIconColor,
                            onClick = onOpenSettings,
                            modifier = Modifier.testTag("dock_open_settings")
                        )
                    }
                }
            }
        }
        return
    }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = horizontalPadding, vertical = verticalPadding),
        contentAlignment = Alignment.Center
    ) {
        if (!showQuickControls) {
            Row(
                modifier = Modifier
                    .height(40.dp)
                    .then(capsuleModifier)
                    .combinedClickable(
                        onClick = onOpenQuickHub,
                        onLongClick = onOpenSettings
                    )
                    .padding(horizontal = 14.dp)
                    .testTag("pager_floating_dock"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    painter = painterResource(LucideR.drawable.lucide_ic_layout_grid),
                    contentDescription = stringResource(R.string.cd_open_quick_hub),
                    tint = DeskTextPrimary,
                    modifier = Modifier.size(16.dp)
                )
                Text(
                    text = "${currentPageIndex + 1}/${pages.size.coerceAtLeast(1)}",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 11.5.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextPrimary
                )
            }
        } else {
            Row(
                modifier = Modifier
                    .height(capsuleHeight)
                    .then(capsuleModifier)
                    .padding(innerPad)
                    .testTag("pager_floating_dock"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(slotGap)
            ) {
                Box {
                    Box(
                        modifier = Modifier
                            .offset(x = slidingOffset)
                            .size(slotSize)
                            .graphicsLayer { alpha = slidingAlpha }
                            .clip(CircleShape)
                            .background(activeBubble)
                    )
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(slotGap)
                    ) {
                        PrimaryDockShortcuts.forEach { shortcut ->
                            val targetIdx = pages.indexOf(shortcut.pageId)
                            val isSelected = !isSettingsOpen && currentPage == shortcut.pageId
                            DockIconSlot(
                                drawableRes = shortcut.drawableRes,
                                contentDescription = stringResource(shortcut.contentDescriptionRes),
                                selected = isSelected,
                                enabled = targetIdx >= 0,
                                showSecondaryDot = false,
                                drawOwnBubble = false,
                                size = slotSize,
                                iconSize = iconSize,
                                activeBubble = activeBubble,
                                activeIconColor = activeIconColor,
                                inactiveIconColor = inactiveIconColor,
                                onClick = {
                                    if (targetIdx >= 0) onJumpToPageIndex(targetIdx) else onOpenQuickHub()
                                },
                                modifier = Modifier.testTag("dock_nav_${shortcut.pageId.name}")
                            )
                        }
                    }
                }

                Spacer(
                    modifier = Modifier
                        .width(1.dp)
                        .height(20.dp)
                        .background(dockBorder)
                )

                DockIconSlot(
                    drawableRes = LucideR.drawable.lucide_ic_layout_grid,
                    contentDescription = stringResource(R.string.cd_open_quick_hub),
                    selected = isSecondaryPageActive,
                    enabled = true,
                    showSecondaryDot = isSecondaryPageActive,
                    size = slotSize,
                    iconSize = iconSize,
                    activeBubble = activeBubble,
                    activeIconColor = activeIconColor,
                    inactiveIconColor = inactiveIconColor,
                    onClick = onOpenQuickHub,
                    modifier = Modifier.testTag("quick_pages_launcher")
                )

                DockIconSlot(
                    drawableRes = LucideR.drawable.lucide_ic_settings,
                    contentDescription = stringResource(R.string.cd_dock_settings),
                    selected = isSettingsOpen,
                    enabled = true,
                    showSecondaryDot = false,
                    size = slotSize,
                    iconSize = iconSize,
                    activeBubble = activeBubble,
                    activeIconColor = activeIconColor,
                    inactiveIconColor = inactiveIconColor,
                    onClick = onOpenSettings,
                    modifier = Modifier.testTag("dock_open_settings")
                )
            }
        }
    }
}

@Composable
private fun DockIconSlot(
    drawableRes: Int,
    contentDescription: String,
    selected: Boolean,
    enabled: Boolean,
    showSecondaryDot: Boolean,
    size: Dp,
    iconSize: Dp,
    activeBubble: Color,
    activeIconColor: Color,
    inactiveIconColor: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    drawOwnBubble: Boolean = true
) {
    val interactionSource = remember { MutableInteractionSource() }
    val isPressed by interactionSource.collectIsPressedAsState()
    val pressScale by animateFloatAsState(
        targetValue = if (isPressed) 0.90f else 1f,
        animationSpec = DeskPageMotionDefaults.dockPressSpringSpec(),
        label = "dock_slot_press_scale"
    )
    val containerColor by animateColorAsState(
        targetValue = if (drawOwnBubble && selected) activeBubble else Color.Transparent,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioNoBouncy,
            stiffness = DeskPageMotionDefaults.DOCK_INDICATOR_STIFFNESS
        ),
        label = "dock_slot_bg"
    )
    val iconTint by animateColorAsState(
        targetValue = when {
            selected -> activeIconColor
            !enabled -> inactiveIconColor.copy(alpha = 0.35f)
            else -> inactiveIconColor
        },
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioNoBouncy,
            stiffness = DeskPageMotionDefaults.DOCK_INDICATOR_STIFFNESS
        ),
        label = "dock_slot_tint"
    )

    Box(
        modifier = modifier
            .size(size)
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .clip(CircleShape)
            .background(containerColor)
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                enabled = enabled,
                onClick = onClick
            ),
        contentAlignment = Alignment.Center
    ) {
        Icon(
            painter = painterResource(drawableRes),
            contentDescription = contentDescription,
            tint = iconTint,
            modifier = Modifier.size(iconSize)
        )
        if (showSecondaryDot) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .offset(x = (-7).dp, y = 7.dp)
                    .size(5.dp)
                    .clip(CircleShape)
                    .background(OledActiveLime)
            )
        }
    }
}
