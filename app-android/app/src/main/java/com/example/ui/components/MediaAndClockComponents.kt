package com.example.ui.components

import android.util.Base64
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.ContentCut
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.Forum
import androidx.compose.material.icons.rounded.Headphones
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MicOff
import androidx.compose.material.icons.rounded.Monitor
import androidx.compose.material.icons.rounded.MonitorHeart
import androidx.compose.material.icons.rounded.Mouse
import androidx.compose.material.icons.rounded.MusicNote

import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.RestartAlt
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.Speaker
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.example.R
import com.example.data.model.MacroAccent
import com.example.data.model.MediaState
import com.example.data.model.WeatherInfo
import com.example.ui.theme.AccentCoral
import com.example.ui.theme.DeskSpace
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskSurfacePill
import com.example.ui.theme.DeskTextMuted
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.IsDeskDarkTheme
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLimeInk
import com.example.ui.theme.OledCtaWhite
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledGlassSurface
import com.example.ui.theme.OledOnCtaWhite
import com.example.ui.theme.OledTelemetryChampagne
import com.example.ui.theme.OledTelemetryPlatinum
import com.example.ui.theme.PlusJakartaSans
import com.example.viewmodel.ClockSnapshot

data class MacroAccentStyle(
    val containerColor: Color,
    val iconBadgeColor: Color,
    val iconColor: Color
)

@Composable
fun macroAccentStyle(accent: MacroAccent): MacroAccentStyle {
    // Unified monochrome OLED button language; reserve Coral Red strictly for destructive guards.
    if (accent == MacroAccent.CRIMSON) {
        return MacroAccentStyle(
            containerColor = OledGlassSurface,
            iconBadgeColor = AccentCoral.copy(alpha = 0.16f),
            iconColor = AccentCoral
        )
    }
    return MacroAccentStyle(
        containerColor = OledGlassSurface,
        iconBadgeColor = OledGlassControl,
        iconColor = OledTelemetryPlatinum
    )
}

fun iconForKey(key: String): ImageVector = MaterialIconCatalog.iconForKey(key)

val AvailableMacroIcons: List<String> = MaterialIconCatalog.entries.map { it.key }

@Composable
fun DigitalClockWeatherBlock(
    clock: ClockSnapshot,
    weather: WeatherInfo,
    compact: Boolean = false,
    modifier: Modifier = Modifier
) {
    val compactHeight = DeskSpace.isCompactHeight
    val timeSize = when {
        compactHeight -> 40.sp
        compact -> 50.sp
        else -> 60.sp
    }
    val secSize = when {
        compactHeight -> 13.sp
        compact -> 15.sp
        else -> 18.sp
    }
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.Center
    ) {
        Row(verticalAlignment = Alignment.Top) {
            Text(
                text = formatTwoDigits(clock.hour24),
                fontFamily = PlusJakartaSans,
                fontWeight = FontWeight.Light,
                fontSize = timeSize,
                lineHeight = timeSize,
                color = DeskTextPrimary,
                letterSpacing = (-2.2).sp
            )
            Text(
                text = ":",
                fontFamily = PlusJakartaSans,
                fontWeight = FontWeight.Light,
                fontSize = timeSize,
                lineHeight = timeSize,
                color = DeskTextMuted,
                modifier = Modifier.padding(horizontal = 2.dp)
            )
            Text(
                text = formatTwoDigits(clock.minute),
                fontFamily = PlusJakartaSans,
                fontWeight = FontWeight.Light,
                fontSize = timeSize,
                lineHeight = timeSize,
                color = DeskTextPrimary,
                letterSpacing = (-2.2).sp
            )
            Spacer(modifier = Modifier.width(5.dp))
            Text(
                text = formatTwoDigits(clock.second),
                fontFamily = JetBrainsMono,
                fontWeight = FontWeight.Normal,
                fontSize = secSize,
                color = DeskTextSecondary,
                modifier = Modifier.padding(top = if (compactHeight) 4.dp else 6.dp)
            )
        }

        Spacer(modifier = Modifier.height(if (compactHeight) 2.dp else 5.dp))
        Text(
            text = clock.dateFormatted,
            style = MaterialTheme.typography.titleMedium.copy(
                fontSize = if (compactHeight) 12.sp else if (compact) 13.5.sp else 15.sp,
                fontWeight = FontWeight.Medium
            ),
            color = DeskTextSecondary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )

        Spacer(modifier = Modifier.height(if (compactHeight) 6.dp else if (compact) 10.dp else 14.dp))
        val weatherShape = RoundedCornerShape(if (compactHeight) 14.dp else 18.dp)
        Box(
            modifier = Modifier.deskGlassSurface(
                shape = weatherShape,
                elevation = DeskCardElevation.HERO
            )
        ) {
            Row(
                modifier = Modifier.padding(
                    horizontal = if (compactHeight) 10.dp else 14.dp,
                    vertical = if (compactHeight) 6.dp else 9.dp
                ),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(if (compactHeight) 8.dp else 11.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Cloud,
                    contentDescription = weather.condition,
                    tint = OledTelemetryChampagne,
                    modifier = Modifier.size(if (compactHeight) 18.dp else if (compact) 22.dp else 26.dp)
                )
                Text(
                    text = "${weather.currentTempC}°",
                    fontFamily = PlusJakartaSans,
                    fontWeight = FontWeight.Light,
                    fontSize = if (compactHeight) 18.sp else if (compact) 24.sp else 28.sp,
                    color = DeskTextPrimary
                )
                Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                    Text(
                        text = "${weather.condition} · ${weather.city}",
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontWeight = FontWeight.Medium,
                            fontSize = if (compactHeight) 11.sp else 12.5.sp
                        ),
                        color = DeskTextPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    Text(
                        text = stringResource(R.string.weather_high_low_feels, weather.highC, weather.lowC, weather.feelsLikeC),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = if (compactHeight) 10.sp else 11.5.sp
                        ),
                        color = DeskTextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}

/**
 * Unified borderless tonal media controller matching the active DeskDeck theme.
 */
@Composable
fun MediaControllerCard(
    media: MediaState,
    showSeekBar: Boolean,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    modifier: Modifier = Modifier,
    showV12Extras: Boolean = false,
    twoPaneLyrics: Boolean = false,
    onSelectOutputDevice: (String) -> Unit = {},
    onExpandMusic: (() -> Unit)? = null
) {
    val space = DeskSpace
    val compactHeight = space.isCompactHeight
    var outputMenuExpanded by remember { mutableStateOf(false) }
    val showLyrics = showV12Extras && media.lyrics.isNotEmpty()
    val sleekTwoPane = twoPaneLyrics && compactHeight

    DeskCard(
        modifier = modifier,
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.HERO
    ) {
        val controlsContent: @Composable (Modifier) -> Unit = { colMod ->
            Column(
                modifier = colMod,
                verticalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .let { base ->
                            if (onExpandMusic != null) {
                                base
                                    .clip(RoundedCornerShape(12.dp))
                                    .clickable(onClick = onExpandMusic)
                                    .testTag("media_card_header_clickable")
                            } else {
                                base
                            }
                        },
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(if (sleekTwoPane) 10.dp else space.itemGap)
                ) {
                    val artSize = when {
                        sleekTwoPane -> 40.dp
                        showSeekBar -> 54.dp
                        else -> 46.dp
                    }
                    Box(
                        modifier = Modifier
                            .size(artSize)
                            .clip(RoundedCornerShape(if (sleekTwoPane) 10.dp else 13.dp))
                            .background(DeskSurfaceElevated)
                    ) {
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
                        if (artworkModel != null) {
                            AsyncImage(
                                model = artworkModel,
                                contentDescription = stringResource(R.string.cd_album_art),
                                contentScale = ContentScale.Crop,
                                modifier = Modifier.matchParentSize()
                            )
                        } else {
                            Image(
                                painter = painterResource(id = R.drawable.img_album_midnight_1796513030803),
                                contentDescription = stringResource(R.string.cd_album_art),
                                contentScale = ContentScale.Crop,
                                modifier = Modifier.matchParentSize()
                            )
                        }
                    }

                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = media.title,
                            style = MaterialTheme.typography.titleLarge.copy(
                                fontSize = if (sleekTwoPane) 14.sp else if (showSeekBar) 16.sp else 14.5.sp,
                                fontWeight = FontWeight.SemiBold,
                                lineHeight = if (sleekTwoPane) 17.sp else 20.sp
                            ),
                            color = DeskTextPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Spacer(modifier = Modifier.height(1.dp))
                        Text(
                            text = if (sleekTwoPane) "${media.artist} · ${media.source}" else media.artist,
                            style = MaterialTheme.typography.bodyMedium.copy(
                                fontSize = if (sleekTwoPane) 11.sp else 12.sp
                            ),
                            color = DeskTextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }

                    if (!sleekTwoPane) {
                        Surface(
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            shape = CircleShape
                        ) {
                            Text(
                                text = media.source,
                                style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.5.sp),
                                color = DeskTextSecondary,
                                modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp)
                            )
                        }
                    }
                }

                if (showV12Extras && media.availableOutputDevices.isNotEmpty()) {
                    Spacer(modifier = Modifier.height(if (sleekTwoPane) 5.dp else 8.dp))
                    Box {
                        Surface(
                            onClick = { outputMenuExpanded = true },
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            shape = CircleShape,
                            modifier = Modifier.testTag("media_output_selector")
                        ) {
                            Row(
                                modifier = Modifier.padding(
                                    horizontal = if (sleekTwoPane) 9.dp else 11.dp,
                                    vertical = if (sleekTwoPane) 4.dp else 5.dp
                                ),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Speaker,
                                    contentDescription = stringResource(R.string.media_output_device_label),
                                    tint = OledTelemetryPlatinum,
                                    modifier = Modifier.size(if (sleekTwoPane) 12.dp else 13.dp)
                                )
                                Text(
                                    text = media.outputDevice,
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontSize = if (sleekTwoPane) 10.sp else 10.5.sp
                                    ),
                                    color = DeskTextPrimary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                        DropdownMenu(
                            expanded = outputMenuExpanded,
                            onDismissRequest = { outputMenuExpanded = false }
                        ) {
                            media.availableOutputDevices.forEach { device ->
                                DropdownMenuItem(
                                    text = { Text(device, fontSize = 13.sp) },
                                    onClick = {
                                        outputMenuExpanded = false
                                        onSelectOutputDevice(device)
                                    }
                                )
                            }
                        }
                    }
                }

                if (showSeekBar) {
                    Spacer(modifier = Modifier.height(if (sleekTwoPane) 4.dp else 8.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(if (sleekTwoPane) 6.dp else 8.dp)
                    ) {
                        Text(
                            text = formatDuration(media.positionSec),
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.5.sp),
                            color = DeskTextMuted
                        )
                        Slider(
                            value = media.positionSec.toFloat(),
                            onValueChange = { onSeek(it.toInt()) },
                            valueRange = 0f..media.durationSec.coerceAtLeast(1).toFloat(),
                            colors = SliderDefaults.colors(
                                thumbColor = OledActiveLimeInk,
                                activeTrackColor = OledActiveLimeInk,
                                inactiveTrackColor = OledGlassBorder
                            ),
                            modifier = Modifier
                                .weight(1f)
                                .height(if (sleekTwoPane) 20.dp else 26.dp)
                                .testTag("media_seek_slider")
                        )
                        val remaining = (media.durationSec - media.positionSec).coerceAtLeast(0)
                        Text(
                            text = "-${formatDuration(remaining)}",
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.5.sp),
                            color = DeskTextMuted
                        )
                    }
                } else {
                    Spacer(modifier = Modifier.height(6.dp))
                }

                if (!twoPaneLyrics) {
                    Spacer(modifier = Modifier.height(10.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp, Alignment.CenterHorizontally)
                    ) {
                        Surface(
                            onClick = onPrevious,
                            shape = CircleShape,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            modifier = Modifier
                                .size(40.dp)
                                .testTag("media_prev_button")
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.SkipPrevious,
                                    contentDescription = stringResource(R.string.cd_prev_track),
                                    tint = DeskTextPrimary,
                                    modifier = Modifier.size(20.dp)
                                )
                            }
                        }

                        Box(
                            modifier = Modifier
                                .size(46.dp)
                                .clip(CircleShape)
                                .background(OledCtaWhite)
                                .clickable(onClick = onPlayPause)
                                .testTag("media_play_pause_button"),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                imageVector = if (media.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                contentDescription = stringResource(R.string.cd_play_pause),
                                tint = OledOnCtaWhite,
                                modifier = Modifier.size(23.dp)
                            )
                        }

                        Surface(
                            onClick = onNext,
                            shape = CircleShape,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            modifier = Modifier
                                .size(40.dp)
                                .testTag("media_next_button")
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.SkipNext,
                                    contentDescription = stringResource(R.string.cd_next_track),
                                    tint = DeskTextPrimary,
                                    modifier = Modifier.size(20.dp)
                                )
                            }
                        }
                    }

                    Spacer(modifier = Modifier.height(10.dp))
                    Surface(
                        color = OledGlassControl,
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 8.dp, vertical = 2.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            IconButton(
                                onClick = onToggleMute,
                                modifier = Modifier
                                    .size(36.dp)
                                    .testTag("media_mute_button")
                            ) {
                                Icon(
                                    imageVector = if (media.isMuted || media.volume == 0)
                                        Icons.AutoMirrored.Rounded.VolumeOff else Icons.AutoMirrored.Rounded.VolumeUp,
                                    contentDescription = stringResource(R.string.cd_volume_icon),
                                    tint = if (media.isMuted) AccentCoral else DeskTextSecondary,
                                    modifier = Modifier.size(18.dp)
                                )
                            }

                            Slider(
                                value = if (media.isMuted) 0f else media.volume.toFloat(),
                                onValueChange = { onVolumeChange(it.toInt()) },
                                valueRange = 0f..100f,
                                colors = SliderDefaults.colors(
                                    thumbColor = if (IsDeskDarkTheme) OledTelemetryPlatinum else DeskTextSecondary,
                                    activeTrackColor = if (IsDeskDarkTheme) OledTelemetryPlatinum else DeskTextSecondary,
                                    inactiveTrackColor = OledGlassBorder
                                ),
                                modifier = Modifier
                                    .weight(1f)
                                    .height(26.dp)
                                    .testTag("media_volume_slider")
                            )

                            Text(
                                text = "${if (media.isMuted) 0 else media.volume}%",
                                style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.5.sp),
                                color = DeskTextSecondary,
                                modifier = Modifier.width(30.dp)
                            )
                        }
                    }
                } else {
                    val prevNextSize = if (sleekTwoPane) 30.dp else 36.dp
                    val playSize = if (sleekTwoPane) 34.dp else 40.dp
                    val transportIconSize = if (sleekTwoPane) 16.dp else 19.dp
                    val playIconSize = if (sleekTwoPane) 18.dp else 21.dp
                    Spacer(modifier = Modifier.height(if (sleekTwoPane) 4.dp else 8.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(if (sleekTwoPane) 5.dp else 7.dp)
                    ) {
                        Surface(
                            onClick = onPrevious,
                            shape = CircleShape,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            modifier = Modifier
                                .size(prevNextSize)
                                .testTag("media_prev_button")
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.SkipPrevious,
                                    contentDescription = stringResource(R.string.cd_prev_track),
                                    tint = DeskTextPrimary,
                                    modifier = Modifier.size(transportIconSize)
                                )
                            }
                        }

                        Box(
                            modifier = Modifier
                                .size(playSize)
                                .clip(CircleShape)
                                .background(OledCtaWhite)
                                .clickable(onClick = onPlayPause)
                                .testTag("media_play_pause_button"),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                imageVector = if (media.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                contentDescription = stringResource(R.string.cd_play_pause),
                                tint = OledOnCtaWhite,
                                modifier = Modifier.size(playIconSize)
                            )
                        }

                        Surface(
                            onClick = onNext,
                            shape = CircleShape,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            modifier = Modifier
                                .size(prevNextSize)
                                .testTag("media_next_button")
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.SkipNext,
                                    contentDescription = stringResource(R.string.cd_next_track),
                                    tint = DeskTextPrimary,
                                    modifier = Modifier.size(transportIconSize)
                                )
                            }
                        }

                        Spacer(modifier = Modifier.width(2.dp))

                        IconButton(
                            onClick = onToggleMute,
                            modifier = Modifier
                                .size(if (sleekTwoPane) 28.dp else 34.dp)
                                .testTag("media_mute_button")
                        ) {
                            Icon(
                                imageVector = if (media.isMuted || media.volume == 0)
                                    Icons.AutoMirrored.Rounded.VolumeOff else Icons.AutoMirrored.Rounded.VolumeUp,
                                contentDescription = stringResource(R.string.cd_volume_icon),
                                tint = if (media.isMuted) AccentCoral else DeskTextSecondary,
                                modifier = Modifier.size(if (sleekTwoPane) 16.dp else 18.dp)
                            )
                        }

                        Slider(
                            value = if (media.isMuted) 0f else media.volume.toFloat(),
                            onValueChange = { onVolumeChange(it.toInt()) },
                            valueRange = 0f..100f,
                            colors = SliderDefaults.colors(
                                thumbColor = if (IsDeskDarkTheme) OledTelemetryPlatinum else DeskTextSecondary,
                                activeTrackColor = if (IsDeskDarkTheme) OledTelemetryPlatinum else DeskTextSecondary,
                                inactiveTrackColor = OledGlassBorder
                            ),
                            modifier = Modifier
                                .weight(1f)
                                .height(if (sleekTwoPane) 20.dp else 26.dp)
                                .testTag("media_volume_slider")
                        )

                        Text(
                            text = "${if (media.isMuted) 0 else media.volume}",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = if (sleekTwoPane) 10.sp else 10.5.sp
                            ),
                            color = DeskTextSecondary,
                            modifier = Modifier.width(22.dp)
                        )
                    }
                }
            }
        }

        if (twoPaneLyrics && showLyrics) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(if (sleekTwoPane) 11.dp else if (showSeekBar) space.cardPadding else space.sectionGap),
                horizontalArrangement = Arrangement.spacedBy(if (sleekTwoPane) 10.dp else 14.dp)
            ) {
                controlsContent(Modifier.weight(1.34f))
                LiveLyricsPanel(
                    lyrics = media.lyrics,
                    activeIndex = media.activeLyricIndex,
                    scrollableList = true,
                    compact = sleekTwoPane,
                    modifier = Modifier
                        .weight(0.66f)
                        .fillMaxHeight()
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(if (showSeekBar) space.cardPadding else space.sectionGap),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                controlsContent(Modifier.fillMaxWidth())
                if (showLyrics) {
                    LiveLyricsPanel(
                        lyrics = media.lyrics,
                        activeIndex = media.activeLyricIndex,
                        scrollableList = false,
                        compact = false,
                        modifier = Modifier.fillMaxWidth()
                    )
                }
            }
        }
    }
}

@Composable
private fun LiveLyricsPanel(
    lyrics: List<String>,
    activeIndex: Int,
    scrollableList: Boolean,
    compact: Boolean = false,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(if (compact) 13.dp else 16.dp))
            .background(OledGlassControl)
            .padding(
                horizontal = if (compact) 10.dp else 13.dp,
                vertical = if (compact) 8.dp else 11.dp
            )
            .testTag("media_lyrics_panel"),
        verticalArrangement = Arrangement.spacedBy(if (compact) 5.dp else 7.dp)
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Icon(
                imageVector = Icons.Rounded.Lyrics,
                contentDescription = null,
                tint = OledActiveLimeInk,
                modifier = Modifier.size(if (compact) 12.dp else 13.dp)
            )
            Text(
                text = stringResource(R.string.media_lyrics_header).uppercase(),
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = if (compact) 9.sp else 10.sp,
                    letterSpacing = 0.6.sp,
                    fontWeight = FontWeight.SemiBold
                ),
                color = OledActiveLimeInk,
                maxLines = 1
            )
        }

        if (scrollableList) {
            val listState = rememberLazyListState()
            LaunchedEffect(activeIndex, lyrics.size) {
                if (lyrics.isNotEmpty() && activeIndex in lyrics.indices) {
                    listState.animateScrollToItem((activeIndex - 1).coerceAtLeast(0))
                }
            }
            LazyColumn(
                state = listState,
                verticalArrangement = Arrangement.spacedBy(if (compact) 4.dp else 6.dp)
            ) {
                itemsIndexed(
                    items = lyrics,
                    key = { idx, _ -> idx },
                    contentType = { _, _ -> "lyric_line" }
                ) { idx, line ->
                    val isCurrent = idx == activeIndex
                    Text(
                        text = line,
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = if (compact) {
                                if (isCurrent) 11.5.sp else 10.sp
                            } else {
                                if (isCurrent) 12.5.sp else 11.sp
                            },
                            lineHeight = if (compact) 14.sp else 16.sp,
                            fontWeight = if (isCurrent) FontWeight.SemiBold else FontWeight.Normal
                        ),
                        color = if (isCurrent) DeskTextPrimary else DeskTextMuted,
                        maxLines = if (compact) 2 else 2,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        } else {
            // Lightweight 3-line lyric window avoids nested LazyColumn inside portrait verticalScroll.
            val clampedActive = activeIndex.coerceIn(0, (lyrics.size - 1).coerceAtLeast(0))
            val startIdx = (clampedActive - 1).coerceAtLeast(0)
            val endIdx = (startIdx + 2).coerceAtMost(lyrics.lastIndex)
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                for (idx in startIdx..endIdx) {
                    val isCurrent = idx == clampedActive
                    Text(
                        text = lyrics[idx],
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = if (isCurrent) 12.5.sp else 11.sp,
                            fontWeight = if (isCurrent) FontWeight.SemiBold else FontWeight.Normal
                        ),
                        color = if (isCurrent) DeskTextPrimary else DeskTextMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}

private fun formatTwoDigits(value: Int): String {
    val clamped = value.coerceIn(0, 99)
    return if (clamped < 10) "0$clamped" else clamped.toString()
}

fun formatDuration(totalSeconds: Int): String {
    val clamped = totalSeconds.coerceAtLeast(0)
    val mins = clamped / 60
    val secs = clamped % 60
    return if (secs < 10) "$mins:0$secs" else "$mins:$secs"
}
