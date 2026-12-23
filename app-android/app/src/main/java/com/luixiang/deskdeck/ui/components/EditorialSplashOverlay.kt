package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppSplashStyle
import kotlinx.coroutines.delay

internal val EditorialSplashPaperColor = Color(0xFFDFDEDA)
internal val EditorialSplashInkColor = Color(0xFF181614)
private val EditorialSplashOledColor = Color(0xFF0A0A0C)
private val EditorialSplashOledInkColor = Color(0xFFF2EFEA)

/**
 * Editorial startup splash overlay supporting four configurable styles:
 * - [AppSplashStyle.EDITORIAL_FULL_BLEED] (default Propuesta A — exact FillWidth bottom-anchored cover)
 * - [AppSplashStyle.GALLERY_FRAME] (Propuesta B — framed editorial card)
 * - [AppSplashStyle.MINIMAL_TYPOGRAPHY] (theme-adaptive pure wordmark)
 * - [AppSplashStyle.INSTANT] (skip Compose overlay after native OS wordmark splash)
 */
@Composable
fun EditorialSplashOverlay(
    style: AppSplashStyle,
    isDarkTheme: Boolean,
    isPreview: Boolean = false,
    animationsEnabled: Boolean = true,
    onFinished: () -> Unit
) {
    val overlayAlpha = remember { Animatable(1f) }
    val scaleAnim = remember { Animatable(if (animationsEnabled) 1.01f else 1f) }

    LaunchedEffect(style, isPreview, animationsEnabled) {
        if ((style == AppSplashStyle.INSTANT || !animationsEnabled) && !isPreview) {
            onFinished()
            return@LaunchedEffect
        }
        val holdMs = if (isPreview) 1600L else 1200L
        if (animationsEnabled) {
            scaleAnim.animateTo(
                targetValue = 1f,
                animationSpec = tween(durationMillis = 500, easing = FastOutSlowInEasing)
            )
            delay((holdMs - 500L).coerceAtLeast(400L))
            overlayAlpha.animateTo(
                targetValue = 0f,
                animationSpec = tween(durationMillis = 280, easing = FastOutSlowInEasing)
            )
        } else {
            delay(holdMs)
        }
        onFinished()
    }

    val effectiveStyle = if (style == AppSplashStyle.INSTANT) AppSplashStyle.MINIMAL_TYPOGRAPHY else style
    val isMinimalDark = effectiveStyle == AppSplashStyle.MINIMAL_TYPOGRAPHY && isDarkTheme
    val bgColor = if (isMinimalDark) EditorialSplashOledColor else EditorialSplashPaperColor
    val inkColor = if (isMinimalDark) EditorialSplashOledInkColor else EditorialSplashInkColor
    val mutedInk = inkColor.copy(alpha = 0.56f)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .graphicsLayer { alpha = overlayAlpha.value }
            .background(bgColor)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onFinished
            )
            .testTag("editorial_splash_overlay")
    ) {
        when (effectiveStyle) {
            AppSplashStyle.EDITORIAL_FULL_BLEED -> {
                Box(modifier = Modifier.fillMaxSize()) {
                    // Exact FillWidth anchored bottom-center matches Propuesta A V2 mockup on tall 9:20 screens:
                    // zero horizontal zoom, zero right-edge clipping of LUIXIANG, clean paper header above.
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .align(Alignment.BottomCenter)
                            .graphicsLayer {
                                scaleX = scaleAnim.value
                                scaleY = scaleAnim.value
                            }
                    ) {
                        Image(
                            painter = painterResource(id = R.drawable.splash_luixiang_editorial),
                            contentDescription = "Luixiang",
                            contentScale = ContentScale.FillWidth,
                            alignment = Alignment.BottomCenter,
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("splash_style_full_bleed_image")
                        )
                        // Subtle 36dp feather strictly at the top image seam — never covers LUIXIANG lettering
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(36.dp)
                                .align(Alignment.TopCenter)
                                .background(
                                    Brush.verticalGradient(
                                        colorStops = arrayOf(
                                            0.0f to EditorialSplashPaperColor,
                                            1.0f to Color.Transparent
                                        )
                                    )
                                )
                        )
                    }
                    Text(
                        text = "LUICCIAN STUDIO",
                        color = mutedInk,
                        fontSize = 10.sp,
                        letterSpacing = 3.2.sp,
                        fontWeight = FontWeight.Medium,
                        modifier = Modifier
                            .align(Alignment.TopStart)
                            .systemBarsPadding()
                            .padding(start = 24.dp, top = 20.dp)
                    )
                }
            }

            AppSplashStyle.GALLERY_FRAME -> {
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .systemBarsPadding()
                        .padding(horizontal = 24.dp, vertical = 20.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.SpaceBetween
                ) {
                    Spacer(modifier = Modifier.height(8.dp))
                    Box(
                        modifier = Modifier
                            .weight(1f, fill = false)
                            .widthIn(max = 420.dp)
                            .aspectRatio(756f / 1344f)
                            .graphicsLayer {
                                scaleX = scaleAnim.value
                                scaleY = scaleAnim.value
                            }
                            .clip(RoundedCornerShape(22.dp))
                            .border(
                                width = 1.dp,
                                color = inkColor.copy(alpha = 0.16f),
                                shape = RoundedCornerShape(22.dp)
                            )
                            .testTag("splash_style_gallery_frame")
                    ) {
                        Image(
                            painter = painterResource(id = R.drawable.splash_luixiang_editorial),
                            contentDescription = "Luixiang",
                            contentScale = ContentScale.Fit,
                            alignment = Alignment.BottomCenter,
                            modifier = Modifier.fillMaxSize()
                        )
                    }
                    Text(
                        text = "LUICCIAN STUDIO",
                        color = mutedInk,
                        fontSize = 10.sp,
                        letterSpacing = 3.6.sp,
                        fontWeight = FontWeight.Medium,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.padding(top = 18.dp, bottom = 8.dp)
                    )
                }
            }

            AppSplashStyle.MINIMAL_TYPOGRAPHY,
            AppSplashStyle.INSTANT -> {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .systemBarsPadding()
                        .padding(horizontal = 24.dp, vertical = 28.dp)
                        .testTag("splash_style_minimal_typography")
                ) {
                    Text(
                        text = "LUIXIANG",
                        color = inkColor,
                        fontFamily = FontFamily.Serif,
                        fontWeight = FontWeight.Normal,
                        fontSize = 36.sp,
                        letterSpacing = 9.sp,
                        textAlign = TextAlign.Center,
                        modifier = Modifier
                            .align(Alignment.Center)
                            .graphicsLayer {
                                scaleX = scaleAnim.value
                                scaleY = scaleAnim.value
                            }
                    )
                    Text(
                        text = "LUICCIAN STUDIO",
                        color = mutedInk,
                        fontSize = 10.sp,
                        letterSpacing = 3.6.sp,
                        fontWeight = FontWeight.Medium,
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(bottom = 14.dp)
                    )
                }
            }
        }
    }
}
