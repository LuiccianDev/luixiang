package com.luixiang.deskdeck.ui.pages

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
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
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import com.composables.icons.lucide.R as LucideR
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
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.IosSlider
import com.luixiang.deskdeck.ui.components.rememberResolvedArtworkModel
import com.luixiang.deskdeck.ui.theme.DeskBorder
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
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
    var outputMenuExpanded by remember { mutableStateOf(false) }

    val artworkModel by rememberResolvedArtworkModel(media.albumArtUrl)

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
                .align(Alignment.Center),
            verticalArrangement = Arrangement.spacedBy(space.cardGap)
        ) {
            if (isWide) {
                LandscapeLightMusicPlayer(
                    media = media,
                    artworkModel = artworkModel,
                    showLyricsSupport = showLyricsSupport,
                    outputMenuExpanded = outputMenuExpanded,
                    onOutputMenuExpandedChange = { outputMenuExpanded = it },
                    onPlayPause = onPlayPause,
                    onNext = onNext,
                    onPrevious = onPrevious,
                    onSeek = onSeek,
                    onVolumeChange = onVolumeChange,
                    onToggleMute = onToggleMute,
                    onSelectOutputDevice = onSelectOutputDevice,
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical)
                )
            } else {
                LoopPortraitMusicPlayer(
                    media = media,
                    artworkModel = artworkModel,
                    showLyricsSupport = showLyricsSupport,
                    outputMenuExpanded = outputMenuExpanded,
                    onOutputMenuExpandedChange = { outputMenuExpanded = it },
                    onPlayPause = onPlayPause,
                    onNext = onNext,
                    onPrevious = onPrevious,
                    onSeek = onSeek,
                    onVolumeChange = onVolumeChange,
                    onToggleMute = onToggleMute,
                    onSelectOutputDevice = onSelectOutputDevice,
                    onClose = onClose,
                    modifier = Modifier.fillMaxSize()
                )
            }
        }
    }
}

@Composable
private fun LandscapeLightMusicPlayer(
    media: MediaState,
    artworkModel: Any?,
    showLyricsSupport: Boolean,
    outputMenuExpanded: Boolean,
    onOutputMenuExpandedChange: (Boolean) -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    onSelectOutputDevice: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    var showLyrics by remember { mutableStateOf(false) }
    val safeDuration = media.durationSec.coerceAtLeast(1)
    var isDraggingSeek by remember { mutableStateOf(false) }
    var dragSeekFraction by remember { mutableFloatStateOf(0f) }
    val liveSeekFraction = (media.positionSec.toFloat() / safeDuration.toFloat()).coerceIn(0f, 1f)
    val shownSeekFraction = if (isDraggingSeek) dragSeekFraction else liveSeekFraction
    val shownPositionSec = (shownSeekFraction * safeDuration).roundToInt().coerceIn(0, safeDuration)
    val remainingSec = (safeDuration - shownPositionSec).coerceAtLeast(0)

    var isDraggingVolume by remember { mutableStateOf(false) }
    var dragVolumeValue by remember { mutableFloatStateOf(media.volume.toFloat()) }
    val shownVolume = if (isDraggingVolume) dragVolumeValue else media.volume.toFloat().coerceIn(0f, 100f)
    val effectiveVolume = if (media.isMuted) 0 else shownVolume.roundToInt().coerceIn(0, 100)

    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(22.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        // Left Stage: Square Editorial Artwork / Vinyl Cover or Live Lyrics
        if (!showLyrics) {
            Box(
                modifier = Modifier
                    .weight(0.44f)
                    .fillMaxHeight(),
                contentAlignment = Alignment.Center
            ) {
                Box(
                    modifier = Modifier
                        .aspectRatio(1f, matchHeightConstraintsFirst = true)
                        .shadow(
                            elevation = 16.dp,
                            shape = RoundedCornerShape(26.dp),
                            ambientColor = Color(0x1E000000),
                            spotColor = OledActiveLime.copy(alpha = 0.14f)
                        )
                        .clip(RoundedCornerShape(26.dp))
                        .border(1.dp, Color.White.copy(alpha = 0.9f), RoundedCornerShape(26.dp))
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
                        EditorialVinylFallbackCover()
                    }
                    Surface(
                        shape = CircleShape,
                        color = DeskSurface.copy(alpha = 0.92f),
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        modifier = Modifier
                            .align(Alignment.TopStart)
                            .padding(14.dp)
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(6.dp)
                                    .clip(CircleShape)
                                    .background(OledActiveLime)
                            )
                            Text(
                                text = media.source.ifBlank { "PC MEDIA" }.uppercase(),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontSize = 9.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    letterSpacing = 0.8.sp
                                ),
                                color = DeskTextSecondary
                            )
                        }
                    }
                }
            }
        } else {
            MusicFocusLyricsCard(
                media = media,
                showLyricsSupport = showLyricsSupport,
                isWide = true,
                modifier = Modifier
                    .weight(0.44f)
                    .fillMaxHeight()
            )
        }

        // Right Stage: Track Info + Waveform + Transport + Inline Volume + 2 Clean Pills
        Column(
            modifier = Modifier
                .weight(0.56f)
                .fillMaxHeight(),
            verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically)
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = media.title,
                    style = MaterialTheme.typography.headlineSmall.copy(
                        fontSize = 24.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = (-0.5).sp
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = media.artist,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontSize = 14.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }

            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                LoopWaveformSeekBar(
                    fraction = shownSeekFraction,
                    activeColor = OledActiveLime,
                    inactiveColor = DeskTextMuted.copy(alpha = 0.42f),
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
                        .height(32.dp)
                        .testTag("music_focus_seek_slider")
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = formatDurationSec(shownPositionSec),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp
                        ),
                        color = DeskTextSecondary
                    )
                    Text(
                        text = "-${formatDurationSec(remainingSec)}",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp
                        ),
                        color = DeskTextSecondary
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(14.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Surface(
                        onClick = onPrevious,
                        color = Color.Transparent,
                        shape = CircleShape,
                        modifier = Modifier
                            .size(40.dp)
                            .testTag("music_focus_prev_btn")
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                painter = painterResource(LucideR.drawable.lucide_ic_skip_back),
                                contentDescription = stringResource(R.string.cd_prev_track),
                                tint = DeskTextPrimary,
                                modifier = Modifier.size(22.dp)
                            )
                        }
                    }

                    Surface(
                        onClick = onPlayPause,
                        color = OledCtaWhite,
                        shape = CircleShape,
                        shadowElevation = 6.dp,
                        modifier = Modifier
                            .size(52.dp)
                            .testTag("music_focus_play_pause_btn")
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                painter = painterResource(
                                    if (media.isPlaying) LucideR.drawable.lucide_ic_pause
                                    else LucideR.drawable.lucide_ic_play
                                ),
                                contentDescription = stringResource(R.string.cd_play_pause),
                                tint = OledOnCtaWhite,
                                modifier = Modifier.size(22.dp)
                            )
                        }
                    }

                    Surface(
                        onClick = onNext,
                        color = Color.Transparent,
                        shape = CircleShape,
                        modifier = Modifier
                            .size(40.dp)
                            .testTag("music_focus_next_btn")
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                painter = painterResource(LucideR.drawable.lucide_ic_skip_forward),
                                contentDescription = stringResource(R.string.cd_next_track),
                                tint = DeskTextPrimary,
                                modifier = Modifier.size(22.dp)
                            )
                        }
                    }
                }

                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = DeskSurface,
                    border = BorderStroke(1.dp, OledGlassBorder),
                    modifier = Modifier.weight(1f)
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 10.dp, vertical = 5.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(CircleShape)
                                .clickable(onClick = onToggleMute)
                                .testTag("music_focus_mute_btn"),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                painter = painterResource(
                                    if (media.isMuted) LucideR.drawable.lucide_ic_volume_x
                                    else LucideR.drawable.lucide_ic_volume_2
                                ),
                                contentDescription = stringResource(R.string.cd_volume_icon),
                                tint = if (media.isMuted) DeskTextMuted else DeskTextPrimary,
                                modifier = Modifier.size(16.dp)
                            )
                        }
                        IosSlider(
                            value = effectiveVolume.toFloat(),
                            onValueChange = { v ->
                                isDraggingVolume = true
                                dragVolumeValue = v
                                onVolumeChange(v.roundToInt().coerceIn(0, 100))
                            },
                            onValueChangeFinished = { isDraggingVolume = false },
                            activeColor = if (media.isMuted) DeskTextMuted else OledActiveLime,
                            trackColor = DeskSurfaceElevated,
                            thumbSize = 16.dp,
                            trackHeight = 4.dp,
                            modifier = Modifier
                                .weight(1f)
                                .testTag("music_focus_volume_slider")
                        )
                        Text(
                            text = "$effectiveVolume%",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = DeskTextSecondary,
                            modifier = Modifier.width(32.dp)
                        )
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Surface(
                    onClick = { showLyrics = !showLyrics },
                    shape = CircleShape,
                    color = if (showLyrics) OledCtaWhite else DeskSurface,
                    border = BorderStroke(1.dp, if (showLyrics) OledCtaWhite else OledGlassBorder),
                    modifier = Modifier
                        .weight(1f)
                        .height(38.dp)
                        .testTag("music_focus_lyrics_toggle_btn")
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally)
                    ) {
                        Icon(
                            painter = painterResource(LucideR.drawable.lucide_ic_audio_lines),
                            contentDescription = null,
                            tint = if (showLyrics) OledOnCtaWhite else DeskTextSecondary,
                            modifier = Modifier.size(15.dp)
                        )
                        Text(
                            text = stringResource(R.string.media_lyrics_header),
                            style = MaterialTheme.typography.labelLarge.copy(fontSize = 12.sp),
                            color = if (showLyrics) OledOnCtaWhite else DeskTextPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }

                Box(modifier = Modifier.weight(1f)) {
                    Surface(
                        onClick = {
                            if (media.availableOutputDevices.isNotEmpty()) onOutputMenuExpandedChange(true)
                        },
                        shape = CircleShape,
                        color = DeskSurface,
                        border = BorderStroke(1.dp, OledGlassBorder),
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(38.dp)
                            .testTag("music_focus_output_selector")
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally)
                        ) {
                            Icon(
                                painter = painterResource(LucideR.drawable.lucide_ic_speaker),
                                contentDescription = stringResource(R.string.media_output_device_label),
                                tint = DeskTextSecondary,
                                modifier = Modifier.size(15.dp)
                            )
                            Text(
                                text = media.outputDevice.trim().ifBlank {
                                    stringResource(R.string.media_output_device_label)
                                },
                                style = MaterialTheme.typography.labelLarge.copy(fontSize = 12.sp),
                                color = DeskTextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }

                    DropdownMenu(
                        expanded = outputMenuExpanded,
                        onDismissRequest = { onOutputMenuExpandedChange(false) }
                    ) {
                        media.availableOutputDevices.forEach { device ->
                            DropdownMenuItem(
                                text = { Text(device, fontSize = 13.sp) },
                                onClick = {
                                    onOutputMenuExpandedChange(false)
                                    onSelectOutputDevice(device)
                                }
                            )
                        }
                    }
                }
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
                    modifier = Modifier.widthIn(max = 220.dp)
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
    compact: Boolean = false,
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
                .padding(
                    horizontal = if (compact) 16.dp else 20.dp,
                    vertical = if (compact) 10.dp else 16.dp
                ),
            verticalArrangement = Arrangement.spacedBy(if (compact) 8.dp else 12.dp)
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
                        .then(
                            if (isWide) Modifier.weight(1f)
                            else Modifier.verticalScroll(rememberScrollState())
                        )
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
                        .then(
                            if (isWide) Modifier.weight(1f)
                            else Modifier
                                .verticalScroll(rememberScrollState())
                                .padding(vertical = if (compact) 4.dp else 12.dp)
                        )
                        .testTag("music_focus_no_lyrics"),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(if (compact) 4.dp else 8.dp, Alignment.CenterVertically)
                ) {
                    Box(
                        modifier = Modifier
                            .size(if (compact) 34.dp else 44.dp)
                            .clip(CircleShape)
                            .background(OledGlassControl)
                            .border(0.75.dp, OledGlassBorder, CircleShape),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.MusicNote,
                            contentDescription = null,
                            tint = OledTelemetryLavender.copy(alpha = 0.7f),
                            modifier = Modifier.size(if (compact) 18.dp else 22.dp)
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
                        tint = Color.White,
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

        // Inline volume bar removed — managed centrally in PC Controls & Audio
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

@Composable
private fun EditorialVinylFallbackCover(
    modifier: Modifier = Modifier
) {
    val bgBrush = Brush.radialGradient(
        0.0f to Color.White,
        0.48f to OledActiveSoftTint,
        1.0f to OledActiveSoftTint.copy(alpha = 0.85f)
    )
    val ringColor = OledActiveLime.copy(alpha = 0.14f)
    val innerRingColor = DeskTextPrimary.copy(alpha = 0.06f)

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(bgBrush),
        contentAlignment = Alignment.Center
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize(0.80f)
                .border(1.dp, ringColor, CircleShape)
        )
        Box(
            modifier = Modifier
                .fillMaxSize(0.63f)
                .border(1.dp, innerRingColor, CircleShape)
        )
        Box(
            modifier = Modifier
                .fillMaxSize(0.46f)
                .border(1.dp, ringColor, CircleShape)
        )
        Box(
            modifier = Modifier
                .size(80.dp)
                .shadow(
                    elevation = 10.dp,
                    shape = CircleShape,
                    ambientColor = OledActiveLime.copy(alpha = 0.22f),
                    spotColor = OledActiveLime.copy(alpha = 0.16f)
                )
                .clip(CircleShape)
                .background(Color.White)
                .border(1.dp, OledActiveLime.copy(alpha = 0.18f), CircleShape),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                painter = painterResource(LucideR.drawable.lucide_ic_disc_3),
                contentDescription = null,
                tint = OledActiveLime,
                modifier = Modifier.size(34.dp)
            )
        }
    }
}

@Composable
private fun LoopPortraitMusicPlayer(
    media: MediaState,
    artworkModel: Any?,
    showLyricsSupport: Boolean,
    outputMenuExpanded: Boolean,
    onOutputMenuExpandedChange: (Boolean) -> Unit,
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
    var showLyricsSheet by remember { mutableStateOf(false) }
    val safeDuration = media.durationSec.coerceAtLeast(1)
    var isDraggingSeek by remember { mutableStateOf(false) }
    var dragSeekFraction by remember { mutableFloatStateOf(0f) }
    val liveSeekFraction = (media.positionSec.toFloat() / safeDuration.toFloat()).coerceIn(0f, 1f)
    val shownSeekFraction = if (isDraggingSeek) dragSeekFraction else liveSeekFraction
    val shownPositionSec = (shownSeekFraction * safeDuration).roundToInt().coerceIn(0, safeDuration)
    val remainingSec = (safeDuration - shownPositionSec).coerceAtLeast(0)

    var isDraggingVolume by remember { mutableStateOf(false) }
    var dragVolumeValue by remember { mutableFloatStateOf(media.volume.toFloat()) }
    val shownVolume = if (isDraggingVolume) dragVolumeValue else media.volume.toFloat().coerceIn(0f, 100f)
    val effectiveVolume = if (media.isMuted) 0 else shownVolume.roundToInt().coerceIn(0, 100)

    val glassPillFill = DeskSurface
    val glassPillBorder = OledGlassBorder
    val primaryInk = DeskTextPrimary
    val secondaryInk = DeskTextSecondary
    val playBg = OledCtaWhite
    val playTint = OledOnCtaWhite
    val waveformActive = OledActiveLime
    val waveformInactive = DeskTextMuted.copy(alpha = 0.42f)

    BoxWithConstraints(
        modifier = modifier.background(
            Brush.radialGradient(
                0.0f to OledActiveLime.copy(alpha = 0.08f),
                0.45f to OledActiveLime.copy(alpha = 0.02f),
                0.75f to Color.Transparent
            )
        )
    ) {
        val isCompactPortrait = maxHeight < 660.dp

        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(
                    horizontal = 24.dp,
                    vertical = if (isCompactPortrait) 6.dp else 12.dp
                ),
            verticalArrangement = Arrangement.spacedBy(if (isCompactPortrait) 6.dp else 14.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center
            ) {
                val sourceLabel = media.source.trim().ifBlank { "PC Media" }
                Surface(
                    shape = CircleShape,
                    color = glassPillFill,
                    border = BorderStroke(1.dp, glassPillBorder),
                    shadowElevation = 2.dp
                ) {
                    Row(
                        modifier = Modifier.padding(
                            horizontal = 12.dp,
                            vertical = if (isCompactPortrait) 4.dp else 5.dp
                        ),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(6.dp)
                                .clip(CircleShape)
                                .background(OledActiveLime)
                        )
                        Text(
                            text = "${sourceLabel.uppercase()} · PC MEDIA",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 10.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = 0.8.sp
                            ),
                            color = secondaryInk,
                            maxLines = 1
                        )
                    }
                }
            }

            if (!showLyricsSheet) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(vertical = if (isCompactPortrait) 2.dp else 8.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Box(
                        modifier = Modifier
                            .aspectRatio(1f, matchHeightConstraintsFirst = true)
                            .shadow(
                                elevation = 18.dp,
                                shape = RoundedCornerShape(26.dp),
                                ambientColor = Color(0x22000000),
                                spotColor = OledActiveLime.copy(alpha = 0.14f)
                            )
                            .clip(RoundedCornerShape(26.dp))
                            .border(
                                width = 1.dp,
                                color = Color.White.copy(alpha = 0.9f),
                                shape = RoundedCornerShape(26.dp)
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
                            EditorialVinylFallbackCover()
                        }
                    }
                }
            } else {
                MusicFocusLyricsCard(
                    media = media,
                    showLyricsSupport = showLyricsSupport,
                    isWide = false,
                    compact = isCompactPortrait,
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(vertical = if (isCompactPortrait) 0.dp else 4.dp)
                )
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 2.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(
                    text = media.title,
                    style = MaterialTheme.typography.headlineSmall.copy(
                        fontSize = if (isCompactPortrait) 18.sp else 22.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = (-0.5).sp
                    ),
                    color = primaryInk,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = media.artist,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontSize = if (isCompactPortrait) 13.sp else 14.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = secondaryInk,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }

            Column(verticalArrangement = Arrangement.spacedBy(if (isCompactPortrait) 4.dp else 6.dp)) {
                LoopWaveformSeekBar(
                    fraction = shownSeekFraction,
                    activeColor = waveformActive,
                    inactiveColor = waveformInactive,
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
                        .height(if (isCompactPortrait) 28.dp else 36.dp)
                        .testTag("music_focus_seek_slider")
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = formatDurationSec(shownPositionSec),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp,
                            fontFeatureSettings = "tnum"
                        ),
                        color = secondaryInk
                    )
                    Text(
                        text = "-${formatDurationSec(remainingSec)}",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp,
                            fontFeatureSettings = "tnum"
                        ),
                        color = secondaryInk
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(32.dp, Alignment.CenterHorizontally),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Surface(
                    onClick = onPrevious,
                    color = Color.Transparent,
                    shape = CircleShape,
                    modifier = Modifier
                        .size(if (isCompactPortrait) 42.dp else 48.dp)
                        .testTag("music_focus_prev_btn")
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            painter = painterResource(LucideR.drawable.lucide_ic_skip_back),
                            contentDescription = stringResource(R.string.cd_prev_track),
                            tint = primaryInk,
                            modifier = Modifier.size(if (isCompactPortrait) 22.dp else 26.dp)
                        )
                    }
                }

                Surface(
                    onClick = onPlayPause,
                    color = playBg,
                    shape = CircleShape,
                    shadowElevation = 8.dp,
                    modifier = Modifier
                        .size(if (isCompactPortrait) 48.dp else 60.dp)
                        .testTag("music_focus_play_pause_btn")
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            painter = painterResource(
                                if (media.isPlaying) LucideR.drawable.lucide_ic_pause
                                else LucideR.drawable.lucide_ic_play
                            ),
                            contentDescription = stringResource(R.string.cd_play_pause),
                            tint = playTint,
                            modifier = Modifier.size(if (isCompactPortrait) 22.dp else 25.dp)
                        )
                    }
                }

                Surface(
                    onClick = onNext,
                    color = Color.Transparent,
                    shape = CircleShape,
                    modifier = Modifier
                        .size(if (isCompactPortrait) 42.dp else 48.dp)
                        .testTag("music_focus_next_btn")
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            painter = painterResource(LucideR.drawable.lucide_ic_skip_forward),
                            contentDescription = stringResource(R.string.cd_next_track),
                            tint = primaryInk,
                            modifier = Modifier.size(if (isCompactPortrait) 22.dp else 26.dp)
                        )
                    }
                }
            }

            Surface(
                shape = RoundedCornerShape(16.dp),
                color = glassPillFill,
                border = BorderStroke(1.dp, glassPillBorder),
                shadowElevation = 2.dp,
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(
                            horizontal = 12.dp,
                            vertical = if (isCompactPortrait) 2.dp else 7.dp
                        ),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(if (isCompactPortrait) 28.dp else 32.dp)
                            .clip(CircleShape)
                            .clickable(onClick = onToggleMute)
                            .testTag("music_focus_mute_btn"),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            painter = painterResource(
                                if (media.isMuted) LucideR.drawable.lucide_ic_volume_x
                                else LucideR.drawable.lucide_ic_volume_2
                            ),
                            contentDescription = stringResource(R.string.cd_volume_icon),
                            tint = if (media.isMuted) DeskTextMuted else primaryInk,
                            modifier = Modifier.size(18.dp)
                        )
                    }

                    IosSlider(
                        value = effectiveVolume.toFloat(),
                        onValueChange = { v ->
                            isDraggingVolume = true
                            dragVolumeValue = v
                            onVolumeChange(v.roundToInt().coerceIn(0, 100))
                        },
                        onValueChangeFinished = { isDraggingVolume = false },
                        activeColor = if (media.isMuted) DeskTextMuted else OledActiveLime,
                        trackColor = DeskSurfaceElevated,
                        thumbSize = if (isCompactPortrait) 16.dp else 18.dp,
                        trackHeight = 4.dp,
                        modifier = Modifier
                            .weight(1f)
                            .testTag("music_focus_volume_slider")
                    )

                    Text(
                        text = "$effectiveVolume%",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            fontFeatureSettings = "tnum"
                        ),
                        color = secondaryInk,
                        textAlign = TextAlign.End,
                        modifier = Modifier.width(34.dp)
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                val lyricsBg = if (showLyricsSheet) playBg else glassPillFill
                val lyricsFg = if (showLyricsSheet) playTint else primaryInk
                val lyricsBorder = if (showLyricsSheet) playBg else glassPillBorder

                Surface(
                    onClick = { showLyricsSheet = !showLyricsSheet },
                    shape = CircleShape,
                    color = lyricsBg,
                    border = BorderStroke(1.dp, lyricsBorder),
                    shadowElevation = if (showLyricsSheet) 0.dp else 2.dp,
                    modifier = Modifier
                        .weight(1f)
                        .height(if (isCompactPortrait) 34.dp else 40.dp)
                        .testTag("music_focus_lyrics_toggle_btn")
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally)
                    ) {
                        Icon(
                            painter = painterResource(LucideR.drawable.lucide_ic_audio_lines),
                            contentDescription = null,
                            tint = if (showLyricsSheet) lyricsFg else secondaryInk,
                            modifier = Modifier.size(15.dp)
                        )
                        Text(
                            text = stringResource(R.string.media_lyrics_header),
                            style = MaterialTheme.typography.labelLarge.copy(fontSize = 12.sp),
                            color = lyricsFg,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }

                Box(modifier = Modifier.weight(1f)) {
                    val outputLabel = media.outputDevice.trim().ifBlank {
                        stringResource(R.string.media_output_device_label)
                    }
                    Surface(
                        onClick = {
                            if (media.availableOutputDevices.isNotEmpty()) onOutputMenuExpandedChange(true)
                        },
                        shape = CircleShape,
                        color = glassPillFill,
                        border = BorderStroke(1.dp, glassPillBorder),
                        shadowElevation = 2.dp,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(if (isCompactPortrait) 34.dp else 40.dp)
                            .testTag("music_focus_output_selector")
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally)
                        ) {
                            Icon(
                                painter = painterResource(LucideR.drawable.lucide_ic_speaker),
                                contentDescription = stringResource(R.string.media_output_device_label),
                                tint = secondaryInk,
                                modifier = Modifier.size(15.dp)
                            )
                            Text(
                                text = outputLabel,
                                style = MaterialTheme.typography.labelLarge.copy(fontSize = 12.sp),
                                color = primaryInk,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }

                    DropdownMenu(
                        expanded = outputMenuExpanded,
                        onDismissRequest = { onOutputMenuExpandedChange(false) }
                    ) {
                        media.availableOutputDevices.forEach { device ->
                            DropdownMenuItem(
                                text = { Text(device, fontSize = 13.sp) },
                                onClick = {
                                    onOutputMenuExpandedChange(false)
                                    onSelectOutputDevice(device)
                                }
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun LoopWaveformSeekBar(
    fraction: Float,
    activeColor: Color,
    inactiveColor: Color,
    onFractionChange: (Float) -> Unit,
    onInteractionFinished: (Float) -> Unit,
    modifier: Modifier = Modifier
) {
    val barWeights = remember {
        floatArrayOf(
            0.28f, 0.45f, 0.68f, 0.38f, 0.85f, 0.52f, 1.0f, 0.62f, 0.42f, 0.78f,
            0.96f, 0.65f, 0.48f, 0.82f, 0.92f, 0.58f, 0.36f, 0.64f, 0.88f, 0.50f,
            0.72f, 0.44f, 0.62f, 0.84f, 0.46f, 0.66f, 0.52f, 0.90f, 0.58f, 0.40f,
            0.70f, 0.48f, 0.34f, 0.45f, 0.28f
        )
    }
    val clamped = fraction.coerceIn(0f, 1f)
    var widthPx by remember { mutableFloatStateOf(1f) }
    var lastEmitted by remember { mutableFloatStateOf(clamped) }

    Canvas(
        modifier = modifier
            .height(36.dp)
            .onSizeChanged { if (it.width > 0) widthPx = it.width.toFloat() }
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
        val count = barWeights.size
        val step = size.width / count.toFloat()
        val barWidth = (step * 0.46f).coerceAtLeast(2.5.dp.toPx())
        val activeCount = (clamped * count).toInt()

        for (i in 0 until count) {
            val h = (size.height * barWeights[i]).coerceAtLeast(6.dp.toPx())
            val left = i * step + (step - barWidth) * 0.5f
            val top = (size.height - h) * 0.5f
            val color = if (i <= activeCount) activeColor else inactiveColor
            drawRoundRect(
                color = color,
                topLeft = Offset(left, top),
                size = Size(barWidth, h),
                cornerRadius = CornerRadius(barWidth * 0.5f, barWidth * 0.5f)
            )
        }
    }
}
