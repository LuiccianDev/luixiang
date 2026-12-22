package com.luixiang.deskdeck.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Centralized airy spacing tokens aligned to the Material 3 4dp/8dp grid.
 * Uses generous portrait margins and card paddings for visual calm, while
 * tightening proportionally on short landscape displays (< 460.dp height) so
 * widescreen bento layouts never clip or crowd.
 */
@Immutable
data class DeskSpacingTokens(
    val screenHorizontal: Dp,
    val screenVertical: Dp,
    val cardGap: Dp,
    val cardPadding: Dp,
    val sectionGap: Dp,
    val itemGap: Dp,
    val cardCornerRadius: Dp = 24.dp,
    val bottomScrollPadding: Dp = 14.dp,
    val isCompactHeight: Boolean = false
)

val AiryDeskSpacing = DeskSpacingTokens(
    screenHorizontal = 22.dp,
    screenVertical = 16.dp,
    cardGap = 16.dp,
    cardPadding = 18.dp,
    sectionGap = 14.dp,
    itemGap = 10.dp,
    cardCornerRadius = 22.dp,
    bottomScrollPadding = 20.dp,
    isCompactHeight = false
)

val AiryLandscapeDeskSpacing = DeskSpacingTokens(
    screenHorizontal = 14.dp,
    screenVertical = 8.dp,
    cardGap = 9.dp,
    cardPadding = 11.dp,
    sectionGap = 8.dp,
    itemGap = 6.dp,
    cardCornerRadius = 18.dp,
    bottomScrollPadding = 10.dp,
    isCompactHeight = true
)

fun deskSpacingForHeight(maxHeight: Dp): DeskSpacingTokens =
    if (maxHeight < 460.dp) AiryLandscapeDeskSpacing else AiryDeskSpacing

fun isWideDeskLayout(maxWidth: Dp, maxHeight: Dp): Boolean =
    maxWidth >= 600.dp || (maxWidth > maxHeight && maxWidth >= 500.dp)

val LocalDeskSpacing = staticCompositionLocalOf { AiryDeskSpacing }

val DeskSpace: DeskSpacingTokens
    @Composable get() = LocalDeskSpacing.current
