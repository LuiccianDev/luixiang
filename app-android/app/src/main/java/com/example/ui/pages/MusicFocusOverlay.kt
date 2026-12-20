package com.example.ui.pages

import android.util.Base64
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.Speaker
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.example.R
import com.example.data.model.MediaState
import com.example.ui.components.DeskCard
import com.example.ui.components.DeskCardElevation
import com.example.ui.theme.DeskSpace
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskTextMuted
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.IsDeskDarkTheme
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledTelemetryLavender
import com.example.ui.theme.OledTelemetryPlatinum
import com.example.ui.theme.isWideDeskLayout
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Full-page Now Playing / Music Focus screen integrated natively into the HorizontalPager.
 *
 * Uses a transparent root so the app's ambient aurora/OLED backdrop flows edge-to-edge without
 * looking like a boxed modal. In landscape it arranges a unified studio player stage on the left
 * (crisp artwork with ambient halo, metadata, output pill, slim scrubber, transport & volume)
 * alongside a spacious editorial Live Lyrics canvas on the right.
 */
@Composable
fun MusicFocusOverlay(
    media: MediaState,
    showLyricsSupport: Boolean,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    onSelectOutputDevice: (String) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val isDark = IsDeskDarkTheme
    var outputMenuExpanded by remember { mutableStateOf(false) }

    val artworkModel: Any? = remember(media.albumArtUrl) {
        val raw = media.albumArtUrl?.trim().orEmpty()
        when {
            raw.isEmpty() -> null
            raw.startsWith("data:image/", ignoreCase = true) -> {
                val commaIdx = raw.indexOf(',')
                if (commaIdx > 0 && commaIdx < raw.lastIndex) {
                    runCatching {
                        Base64.decode(raw.substring(commaIdx + 1), Base64.DEFAULT)
                    }.getOrNull()
                } else null
            }
            else -> raw
        }
    }

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("music_focus_overlay")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        Column(
            modifier = Modifier
                .fillMaxSize()
                .widthIn(max = 1120.dp)
                .align(Alignment.Center)
                .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
            verticalArrangement = Arrangement.spacedBy(space.cardGap)
        ) {
            if (isWide) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    // Left Stage: Unified Studio Player (Artwork + Metadata + Scrubber + Transport + Volume)
                    DeskCard(
                        modifier = Modifier
                            .weight(0.50f)
                            .fillMaxHeight(),
                        cornerRadius = space.cardCornerRadius,
                        elevation = DeskCardElevation.HERO
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(horizontal = 20.dp, vertical = 16.dp),
                            verticalArrangement = Arrangement.SpaceBetween
                        ) {
                            // Top subtle header bar inside player stage
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Surface(
                                    onClick = onClose,
                                    color = OledGlassControl,
                                    border = BorderStroke(0.75.dp, OledGlassBorder),
                                    shape = CircleShape,
                                    modifier = Modifier.testTag("music_focus_back_btn")
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(5.dp)
                                    ) {
                                        Icon(
                                            imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                                            contentDescription = stringResource(R.string.music_focus_back),
                                            tint = DeskTextSecondary,
                                            modifier = Modifier.size(14.dp)
                                        )
                                        Text(
                                            text = stringResource(R.string.music_focus_back),
                                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 11.sp),
                                            color = DeskTextSecondary
                                        )
                                    }
                                }

                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    SourceBadgePill(source = media.source, isPlaying = media.isPlaying)
                                    if (media.availableOutputDevices.isNotEmpty() || media.outputDevice.isNotBlank()) {
                                        MusicOutputDevicePill(
                                            media = media,
                                            expanded = outputMenuExpanded,
                                            onExpandChange = { outputMenuExpanded = it },
                                            onSelectOutputDevice = onSelectOutputDevice
                                        )
                                    }
                                }
                            }

                            // Hero Track Row: Crisp Artwork with Ambient Halo + Title & Artist
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(vertical = 4.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(18.dp)
                            ) {
                                ArtworkWithAmbientHalo(
                                    artworkModel = artworkModel,
                                    size = 118.dp,
                                    cornerRadius = 18.dp,
                                    isDark = isDark
                                )

                                Column(
                                    modifier = Modifier.weight(1f),
                                    verticalArrangement = Arrangement.spacedBy(4.dp)
                                ) {
                                    Text(
                                        text = media.title,
                                        style = MaterialTheme.typography.titleLarge.copy(
                                            fontSize = 19.sp,
                                            lineHeight = 23.sp,
                                            fontWeight = FontWeight.Bold
                                        ),
                                        color = DeskTextPrimary,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                    Text(
                                        text = media.artist,
                                        style = MaterialTheme.typography.bodyMedium.copy(
                                            fontSize = 13.5.sp,
                                            fontWeight = FontWeight.Medium
                                        ),
                                        color = DeskTextSecondary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }
                            }

                            // Sleek Progress Scrubber + Transport + Inline Volume
                            MusicFocusTransportControls(
                                media = media,
                                onPlayPause = onPlayPause,
                                onNext = onNext,
                                onPrevious = onPrevious,
                                onSeek = onSeek,
                                onVolumeChange = onVolumeChange,
                                onToggleMute = onToggleMute,
                                modifier = Modifier.fillMaxWidth()
                            )
                        }
                    }

                    // Right Stage: Full-height Editorial Live Lyrics Canvas
                    MusicFocusLyricsCard(
                        media = media,
                        showLyricsSupport = showLyricsSupport,
                        isWide = true,
                        modifier = Modifier
                            .weight(0.50f)
                            .fillMaxHeight()
                    )
                }
            } else {
                // Portrait Mode: Native Full-Page Scrollable Studio Layout
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .verticalScroll(rememberScrollState()),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Surface(
                            onClick = onClose,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            shape = CircleShape,
                            modifier = Modifier.testTag("music_focus_back_btn")
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Icon(
                                    imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                                    contentDescription = stringResource(R.string.music_focus_back),
                                    tint = DeskTextPrimary,
                                    modifier = Modifier.size(15.dp)
                                )
                                Text(
                                    text = stringResource(R.string.music_focus_back),
                                    style = MaterialTheme.typography.labelMedium.copy(fontSize = 12.sp),
                                    color = DeskTextPrimary
                                )
                            }
                        }

                        SourceBadgePill(source = media.source, isPlaying = media.isPlaying)
                    }

                    Spacer(modifier = Modifier.height(2.dp))

                    ArtworkWithAmbientHalo(
                        artworkModel = artworkModel,
                        size = 188.dp,
                        cornerRadius = 24.dp,
                        isDark = isDark
                    )

                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Text(
                            text = media.title,
                            style = MaterialTheme.typography.titleLarge.copy(
                                fontSize = 21.sp,
                                lineHeight = 26.sp,
                                fontWeight = FontWeight.Bold
                            ),
                            color = DeskTextPrimary,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            textAlign = TextAlign.Center
                        )
                        Text(
                            text = media.artist,
                            style = MaterialTheme.typography.bodyMedium.copy(
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Medium
                            ),
                            color = DeskTextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            textAlign = TextAlign.Center
                        )
                    }

                    if (media.availableOutputDevices.isNotEmpty() || media.outputDevice.isNotBlank()) {
                        MusicOutputDevicePill(
                            media = media,
                            expanded = outputMenuExpanded,
                            onExpandChange = { outputMenuExpanded = it },
                            onSelectOutputDevice = onSelectOutputDevice
                        )
                    }

                    DeskCard(
                        modifier = Modifier.fillMaxWidth(),
                        cornerRadius = space.cardCornerRadius,
                        elevation = DeskCardElevation.HERO
                    ) {
                        MusicFocusTransportControls(
                            media = media,
                            onPlayPause = onPlayPause,
                            onNext = onNext,
                            onPrevious = onPrevious,
                            onSeek = onSeek,
                            onVolumeChange = onVolumeChange,
                            onToggleMute = onToggleMute,
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 18.dp, vertical = 16.dp)
                        )
                    }

                    MusicFocusLyricsCard(
                        media = media,
                        showLyricsSupport = showLyricsSupport,
                        isWide = false,
                        modifier = Modifier.fillMaxWidth()
                    )

                    Spacer(modifier = Modifier.height(space.bottomScrollPadding))
                }
            }
        }
    }
}

@Composable
private fun ArtworkWithAmbientHalo(
    artworkModel: Any?,
    size: Dp,
    cornerRadius: Dp,
    isDark: Boolean
) {
    val haloColor = if (isDark) OledTelemetryLavender.copy(alpha = 0.24f) else OledTelemetryLavender.copy(alpha = 0.14f)
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier.size(size + 14.dp)
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    brush = Brush.radialGradient(
                        colors = listOf(haloColor, Color.Transparent)
                    ),
                    shape = CircleShape
                )
        )
        Box(
            modifier = Modifier
                .size(size)
                .shadow(
                    elevation = 16.dp,
                    shape = RoundedCornerShape(cornerRadius),
                    ambientColor = OledTelemetryLavender.copy(alpha = 0.35f),
                    spotColor = Color.Black.copy(alpha = 0.6f)
                )
                .clip(RoundedCornerShape(cornerRadius))
                .background(DeskSurfaceElevated)
                .border(
                    width = 0.8.dp,
                    color = Color.White.copy(alpha = if (isDark) 0.14f else 0.35f),
                    shape = RoundedCornerShape(cornerRadius)
                )
        ) {
            if (artworkModel != null) {
                AsyncImage(
                    model = artworkModel,
                    contentDescription = stringResource(R.string.cd_album_art),
                    contentScale = ContentScale.Crop,
                    filterQuality = FilterQuality.High,
                    modifier = Modifier.fillMaxSize()
                )
            } else {
                Image(
                    painter = painterResource(id = R.drawable.img_album_midnight_1796513030803),
                    contentDescription = stringResource(R.string.cd_album_art),
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.fillMaxSize()
                )
            }
        }
    }
}

@Composable
private fun SourceBadgePill(
    source: String,
    isPlaying: Boolean
) {
    Surface(
        color = OledGlassControl,
        border = BorderStroke(0.75.dp, OledGlassBorder),
        shape = CircleShape
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Icon(
                imageVector = Icons.Rounded.GraphicEq,
                contentDescription = null,
                tint = if (isPlaying) OledTelemetryLavender else DeskTextMuted,
                modifier = Modifier.size(12.dp)
            )
            Text(
                text = source.ifBlank { "PC Media" },
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Medium
                ),
                color = DeskTextSecondary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
private fun MusicOutputDevicePill(
    media: MediaState,
    expanded: Boolean,
    onExpandChange: (Boolean) -> Unit,
    onSelectOutputDevice: (String) -> Unit
) {
    Box {
        Surface(
            onClick = {
                if (media.availableOutputDevices.isNotEmpty()) onExpandChange(true)
            },
            color = OledGlassControl,
            border = BorderStroke(0.75.dp, OledGlassBorder),
            shape = CircleShape,
            modifier = Modifier.testTag("music_focus_output_selector")
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Speaker,
                    contentDescription = stringResource(R.string.media_output_device_label),
                    tint = OledTelemetryPlatinum,
                    modifier = Modifier.size(12.dp)
                )
                Text(
                    text = media.outputDevice,
                    style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.widthIn(max = 128.dp)
                )
            }
        }
        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { onExpandChange(false) }
        ) {
            media.availableOutputDevices.forEach { device ->
                DropdownMenuItem(
                    text = { Text(device, fontSize = 13.sp) },
                    onClick = {
                        onExpandChange(false)
                        onSelectOutputDevice(device)
                    }
                )
            }
        }
    }
}

@Composable
private fun MusicFocusLyricsCard(
    media: MediaState,
    showLyricsSupport: Boolean,
    isWide: Boolean,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val hasLyrics = showLyricsSupport && media.lyrics.isNotEmpty()
    val activeIdx = remember(media.lyrics, media.activeLyricIndex) {
        if (media.lyrics.isEmpty()) -1
        else media.activeLyricIndex.coerceIn(0, media.lyrics.lastIndex)
    }

    DeskCard(
        modifier = modifier,
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.SUBTLE
    ) {
        Column(
            modifier = Modifier
                .then(if (isWide) Modifier.fillMaxSize() else Modifier.fillMaxWidth())
                .padding(horizontal = 20.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Lyrics,
                        contentDescription = null,
                        tint = OledTelemetryLavender,
                        modifier = Modifier.size(14.dp)
                    )
                    Text(
                        text = stringResource(R.string.media_lyrics_header),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 10.5.sp,
                            letterSpacing = 1.2.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextSecondary
                    )
                }

                if (hasLyrics && media.isPlaying) {
                    Box(
                        modifier = Modifier
                            .size(6.dp)
                            .clip(CircleShape)
                            .background(OledTelemetryLavender)
                    )
                }
            }

            if (hasLyrics) {
                val windowStart = (activeIdx - 2).coerceAtLeast(0)
                val windowEnd = (activeIdx + 3).coerceAtMost(media.lyrics.lastIndex)
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (isWide) Modifier.weight(1f) else Modifier)
                        .testTag("music_focus_lyrics_list"),
                    verticalArrangement = Arrangement.spacedBy(
                        space = if (isWide) 12.dp else 10.dp,
                        alignment = Alignment.CenterVertically
                    )
                ) {
                    for (idx in windowStart..windowEnd) {
                        val distance = abs(idx - activeIdx)
                        val isCurrent = distance == 0
                        val targetColor = when {
                            isCurrent -> DeskTextPrimary
                            distance == 1 -> DeskTextPrimary.copy(alpha = 0.48f)
                            else -> DeskTextPrimary.copy(alpha = 0.24f)
                        }
                        val animatedColor by animateColorAsState(
                            targetValue = targetColor,
                            animationSpec = tween(durationMillis = 220),
                            label = "lyric_color_$idx"
                        )
                        Text(
                            text = media.lyrics[idx],
                            style = MaterialTheme.typography.bodyLarge.copy(
                                fontSize = when {
                                    isCurrent -> 19.sp
                                    distance == 1 -> 14.sp
                                    else -> 12.5.sp
                                },
                                fontWeight = when {
                                    isCurrent -> FontWeight.Bold
                                    distance == 1 -> FontWeight.Medium
                                    else -> FontWeight.Normal
                                },
                                lineHeight = when {
                                    isCurrent -> 24.sp
                                    distance == 1 -> 19.sp
                                    else -> 17.sp
                                }
                            ),
                            color = animatedColor,
                            maxLines = if (isCurrent) 3 else 2,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
            } else {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (isWide) Modifier.weight(1f) else Modifier.padding(vertical = 22.dp))
                        .testTag("music_focus_no_lyrics"),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically)
                ) {
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .clip(CircleShape)
                            .background(OledGlassControl)
                            .border(0.75.dp, OledGlassBorder, CircleShape),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.MusicNote,
                            contentDescription = null,
                            tint = OledTelemetryLavender.copy(alpha = 0.7f),
                            modifier = Modifier.size(22.dp)
                        )
                    }
                    Text(
                        text = stringResource(R.string.music_focus_no_lyrics_title),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextSecondary,
                        textAlign = TextAlign.Center
                    )
                    Text(
                        text = stringResource(R.string.music_focus_no_lyrics_subtitle),
                        style = MaterialTheme.typography.bodySmall.copy(fontSize = 12.sp),
                        color = DeskTextMuted,
                        textAlign = TextAlign.Center
                    )
                }
            }
        }
    }
}

@Composable
private fun MusicFocusTransportControls(
    media: MediaState,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    modifier: Modifier = Modifier
) {
    val safeDuration = media.durationSec.coerceAtLeast(1)
    var isDraggingSeek by remember { mutableStateOf(false) }
    var dragSeekFraction by remember { mutableFloatStateOf(0f) }
    val liveSeekFraction = (media.positionSec.toFloat() / safeDuration.toFloat()).coerceIn(0f, 1f)
    val shownSeekFraction = if (isDraggingSeek) dragSeekFraction else liveSeekFraction
    val shownPositionSec = (shownSeekFraction * safeDuration).roundToInt().coerceIn(0, safeDuration)
    val remainingSec = (safeDuration - shownPositionSec).coerceAtLeast(0)

    var isDraggingVol by remember { mutableStateOf(false) }
    var dragVolFraction by remember { mutableFloatStateOf(0f) }
    val liveVolFraction = if (media.isMuted) 0f else (media.volume / 100f).coerceIn(0f, 1f)
    val shownVolFraction = if (isDraggingVol) dragVolFraction else liveVolFraction
    val shownVolPercent = (shownVolFraction * 100f).roundToInt().coerceIn(0, 100)

    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        // Sleek Thin Scrubber Bar + Crisp Timestamps
        Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
            SlimStudioScrubber(
                fraction = shownSeekFraction,
                activeColor = OledTelemetryLavender,
                trackColor = DeskTextPrimary.copy(alpha = 0.14f),
                onFractionChange = { f ->
                    isDraggingSeek = true
                    dragSeekFraction = f
                    onSeek((f * safeDuration).roundToInt().coerceIn(0, safeDuration))
                },
                onInteractionFinished = { f ->
                    isDraggingSeek = false
                    onSeek((f * safeDuration).roundToInt().coerceIn(0, safeDuration))
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("music_focus_seek_slider")
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = formatDurationSec(shownPositionSec),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 11.sp,
                        fontFeatureSettings = "tnum"
                    ),
                    color = DeskTextMuted
                )
                Text(
                    text = "-${formatDurationSec(remainingSec)}",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 11.sp,
                        fontFeatureSettings = "tnum"
                    ),
                    color = DeskTextMuted
                )
            }
        }

        // Centered Studio Transport Buttons
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Surface(
                onClick = onPrevious,
                color = OledGlassControl,
                border = BorderStroke(0.75.dp, OledGlassBorder),
                shape = CircleShape,
                modifier = Modifier
                    .size(42.dp)
                    .testTag("music_focus_prev_btn")
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = Icons.Rounded.SkipPrevious,
                        contentDescription = stringResource(R.string.cd_prev_track),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(22.dp)
                    )
                }
            }

            Surface(
                onClick = onPlayPause,
                color = DeskTextPrimary,
                shape = CircleShape,
                shadowElevation = 6.dp,
                modifier = Modifier
                    .size(52.dp)
                    .testTag("music_focus_play_pause_btn")
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = if (media.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = stringResource(R.string.cd_play_pause),
                        tint = if (IsDeskDarkTheme) Color.Black else Color.White,
                        modifier = Modifier.size(28.dp)
                    )
                }
            }

            Surface(
                onClick = onNext,
                color = OledGlassControl,
                border = BorderStroke(0.75.dp, OledGlassBorder),
                shape = CircleShape,
                modifier = Modifier
                    .size(42.dp)
                    .testTag("music_focus_next_btn")
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = Icons.Rounded.SkipNext,
                        contentDescription = stringResource(R.string.cd_next_track),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(22.dp)
                    )
                }
            }
        }

        // Sleek Inline Volume Bar (No bulky pill box)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Icon(
                imageVector = if (media.isMuted || shownVolPercent == 0) {
                    Icons.AutoMirrored.Rounded.VolumeOff
                } else {
                    Icons.AutoMirrored.Rounded.VolumeUp
                },
                contentDescription = stringResource(R.string.cd_volume_icon),
                tint = if (media.isMuted) DeskTextMuted else DeskTextSecondary,
                modifier = Modifier
                    .size(18.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onToggleMute)
                    .testTag("music_focus_mute_btn")
            )
            SlimStudioScrubber(
                fraction = shownVolFraction,
                activeColor = DeskTextPrimary,
                trackColor = DeskTextPrimary.copy(alpha = 0.14f),
                onFractionChange = { f ->
                    isDraggingVol = true
                    dragVolFraction = f
                    onVolumeChange((f * 100f).roundToInt().coerceIn(0, 100))
                },
                onInteractionFinished = { f ->
                    isDraggingVol = false
                    onVolumeChange((f * 100f).roundToInt().coerceIn(0, 100))
                },
                modifier = Modifier
                    .weight(1f)
                    .testTag("music_focus_volume_slider")
            )
            Text(
                text = "$shownVolPercent%",
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 11.sp,
                    fontFeatureSettings = "tnum"
                ),
                color = DeskTextSecondary,
                modifier = Modifier.width(34.dp),
                textAlign = TextAlign.End
            )
        }
    }
}

/**
 * Tactile 5dp-track Apple Music / Spotify-style scrubber with a large 26dp vertical touch target.
 */
@Composable
private fun SlimStudioScrubber(
    fraction: Float,
    activeColor: Color,
    trackColor: Color,
    onFractionChange: (Float) -> Unit,
    onInteractionFinished: (Float) -> Unit,
    modifier: Modifier = Modifier
) {
    val clamped = fraction.coerceIn(0f, 1f)
    var widthPx by remember { mutableFloatStateOf(1f) }
    var lastEmitted by remember { mutableFloatStateOf(clamped) }

    Box(
        contentAlignment = Alignment.CenterStart,
        modifier = modifier
            .height(24.dp)
            .onSizeChanged { size ->
                if (size.width > 0) widthPx = size.width.toFloat()
            }
            .pointerInput(Unit) {
                detectTapGestures { offset ->
                    val f = (offset.x / widthPx).coerceIn(0f, 1f)
                    lastEmitted = f
                    onInteractionFinished(f)
                }
            }
            .pointerInput(Unit) {
                detectHorizontalDragGestures(
                    onDragStart = { offset ->
                        val f = (offset.x / widthPx).coerceIn(0f, 1f)
                        lastEmitted = f
                        onFractionChange(f)
                    },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        val f = (change.position.x / widthPx).coerceIn(0f, 1f)
                        lastEmitted = f
                        onFractionChange(f)
                    },
                    onDragEnd = { onInteractionFinished(lastEmitted) },
                    onDragCancel = { onInteractionFinished(lastEmitted) }
                )
            }
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(5.dp)
                .clip(CircleShape)
                .background(trackColor)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(clamped.coerceAtLeast(0.001f))
                    .fillMaxHeight()
                    .clip(CircleShape)
                    .background(activeColor)
            )
        }
    }
}

private fun formatDurationSec(totalSeconds: Int): String {
    val safe = totalSeconds.coerceAtLeast(0)
    val mins = safe / 60
    val secs = safe % 60
    return "%d:%02d".format(mins, secs)
}
