package com.luixiang.deskdeck.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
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
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.rounded.Replay
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.DeskTask
import com.luixiang.deskdeck.data.model.QuickTimerState
import com.luixiang.deskdeck.data.model.StopwatchState
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.CircularRingGauge
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.SlimProgressBar
import com.luixiang.deskdeck.ui.components.SmallPillButton
import com.luixiang.deskdeck.ui.components.formatDuration
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import com.luixiang.deskdeck.ui.theme.AccentViolet
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.ClockSnapshot
import com.luixiang.deskdeck.viewmodel.DeskUiState
import java.util.Locale

@Composable
fun ProductivityToolkitPage(
    state: DeskUiState,
    onAdjustCounter: (Int) -> Unit,
    onResetCounter: () -> Unit,
    onStartQuickTimer: (Int) -> Unit,
    onToggleQuickTimer: () -> Unit,
    onToggleStopwatch: () -> Unit,
    onResetStopwatch: () -> Unit,
    modifier: Modifier = Modifier,
    clockProvider: (@Composable () -> ClockSnapshot)? = null,
    quickTimerProvider: (@Composable () -> QuickTimerState)? = null,
    stopwatchProvider: (@Composable () -> StopwatchState)? = null
) {
    val space = DeskSpace
    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("productivity_toolkit_page")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                horizontalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    TimeProgressCard(
                        fallbackClock = state.clock,
                        clockProvider = clockProvider,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    )
                    CounterCard(
                        value = state.counterValue,
                        onAdjust = onAdjustCounter,
                        onReset = onResetCounter,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    )
                }

                Column(
                    modifier = Modifier
                        .weight(1.08f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    QuickTimerCard(
                        fallbackTimer = state.quickTimer,
                        timerProvider = quickTimerProvider,
                        onStartMinutes = onStartQuickTimer,
                        onToggle = onToggleQuickTimer,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    )
                    StopwatchCard(
                        fallbackStopwatch = state.stopwatch,
                        stopwatchProvider = stopwatchProvider,
                        onToggle = onToggleStopwatch,
                        onReset = onResetStopwatch,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    )
                }
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                TimeProgressCard(
                    fallbackClock = state.clock,
                    clockProvider = clockProvider,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(192.dp)
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    CounterCard(
                        value = state.counterValue,
                        onAdjust = onAdjustCounter,
                        onReset = onResetCounter,
                        modifier = Modifier
                            .weight(1f)
                            .height(196.dp)
                    )
                    StopwatchCard(
                        fallbackStopwatch = state.stopwatch,
                        stopwatchProvider = stopwatchProvider,
                        onToggle = onToggleStopwatch,
                        onReset = onResetStopwatch,
                        modifier = Modifier
                            .weight(1f)
                            .height(196.dp)
                    )
                }
                QuickTimerCard(
                    fallbackTimer = state.quickTimer,
                    timerProvider = quickTimerProvider,
                    onStartMinutes = onStartQuickTimer,
                    onToggle = onToggleQuickTimer,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(212.dp)
                )
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
fun TodayTasksCard(
    tasks: List<DeskTask>,
    onToggleTask: (String) -> Unit,
    onAddTask: (String) -> Unit,
    modifier: Modifier = Modifier,
    scrollable: Boolean = true
) {
    var showAddDialog by remember { mutableStateOf(false) }
    var newTaskTitle by remember { mutableStateOf("") }
    val doneCount = tasks.count { it.isDone }

    val space = DeskSpace
    DeskCard(modifier = modifier) {
        Column(
            modifier = (if (scrollable) Modifier.fillMaxSize() else Modifier.fillMaxWidth())
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(stringResource(R.string.prod_today_label), style = MaterialTheme.typography.labelMedium, color = OledActiveLimeInk)
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = "$doneCount / ${tasks.size}",
                        style = MaterialTheme.typography.labelSmall,
                        color = DeskTextSecondary
                    )
                    Box(
                        modifier = Modifier
                            .size(26.dp)
                            .clip(CircleShape)
                            .background(DeskSurfacePill)
                            .clickable { showAddDialog = true }
                            .testTag("add_task_button"),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            Icons.Rounded.Add,
                            contentDescription = stringResource(R.string.cd_add_task),
                            tint = DeskTextPrimary,
                            modifier = Modifier.size(16.dp)
                        )
                    }
                }
            }

            val listModifier = if (scrollable) {
                Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .verticalScroll(rememberScrollState())
            } else {
                Modifier.fillMaxWidth()
            }

            Column(
                modifier = listModifier,
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                tasks.forEach { task ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(DeskSurfaceElevated)
                            .clickable { onToggleTask(task.id) }
                            .padding(horizontal = 12.dp, vertical = 10.dp)
                            .testTag("today_task_${task.id}"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(20.dp)
                                .clip(RoundedCornerShape(6.dp))
                                .background(if (task.isDone) OledActiveLime else OledGlassControl),
                            contentAlignment = Alignment.Center
                        ) {
                            if (task.isDone) {
                                Icon(
                                    Icons.Rounded.Check,
                                    contentDescription = null,
                                    tint = OledOnActiveLime,
                                    modifier = Modifier.size(14.dp)
                                )
                            }
                        }
                        Text(
                            text = task.title,
                            style = MaterialTheme.typography.bodyLarge.copy(
                                fontSize = 14.sp,
                                textDecoration = if (task.isDone) TextDecoration.LineThrough else TextDecoration.None
                            ),
                            color = if (task.isDone) DeskTextMuted else DeskTextPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
            }
        }
    }

    if (showAddDialog) {
        val addTaskDialogTitle = stringResource(R.string.prod_add_today_task)
        val taskTitleLabel = stringResource(R.string.prod_task_title_label)
        val addBtnLabel = stringResource(R.string.prod_add_btn)
        val cancelBtnLabel = stringResource(R.string.action_cancel)
        AlertDialog(
            onDismissRequest = { showAddDialog = false },
            containerColor = DeskSurfaceElevated,
            title = { Text(addTaskDialogTitle, color = DeskTextPrimary) },
            text = {
                TextField(
                    value = newTaskTitle,
                    onValueChange = { newTaskTitle = it },
                    label = { Text(taskTitleLabel) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = DeskSurfacePill,
                        unfocusedContainerColor = DeskSurfacePill,
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                        focusedTextColor = DeskTextPrimary,
                        unfocusedTextColor = DeskTextPrimary,
                        focusedLabelColor = OledActiveLimeInk,
                        unfocusedLabelColor = DeskTextSecondary
                    ),
                    modifier = Modifier.fillMaxWidth()
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        onAddTask(newTaskTitle)
                        newTaskTitle = ""
                        showAddDialog = false
                    }
                ) {
                    Text(addBtnLabel, color = OledActiveLimeInk)
                }
            },
            dismissButton = {
                TextButton(onClick = { showAddDialog = false }) {
                    Text(cancelBtnLabel, color = DeskTextSecondary)
                }
            }
        )
    }
}

@Composable
private fun TimeProgressCard(
    fallbackClock: ClockSnapshot,
    clockProvider: (@Composable () -> ClockSnapshot)? = null,
    modifier: Modifier = Modifier
) {
    val clock = clockProvider?.invoke() ?: fallbackClock
    val space = DeskSpace
    DeskCard(modifier = modifier) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            Text(stringResource(R.string.prod_time_label), style = MaterialTheme.typography.labelMedium, color = AccentViolet)
            TimeBarRow(stringResource(R.string.prod_time_day), "${(clock.dayProgress * 100).toInt()}%", clock.dayProgress)
            TimeBarRow(stringResource(R.string.prod_time_week), "${(clock.weekProgress * 100).toInt()}%", clock.weekProgress)
            TimeBarRow(stringResource(R.string.prod_time_month), "${(clock.monthProgress * 100).toInt()}%", clock.monthProgress)
            TimeBarRow(
                stringResource(R.string.prod_time_year),
                String.format(Locale.US, "%.1f%%", clock.yearProgress * 100f),
                clock.yearProgress
            )
        }
    }
}

@Composable
private fun TimeBarRow(label: String, pctText: String, progress: Float) {
    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(label, style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp), color = DeskTextSecondary)
            Text(pctText, style = MaterialTheme.typography.labelSmall, color = DeskTextPrimary)
        }
        SlimProgressBar(progress = progress, color = AccentViolet, height = 6.dp)
    }
}

@Composable
private fun CounterCard(
    value: Int,
    onAdjust: (Int) -> Unit,
    onReset: () -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    DeskCard(modifier = modifier) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            CardHeaderRow(
                title = stringResource(R.string.prod_counter_label),
                titleColor = DeskTextSecondary,
                trailingContent = {
                    SmallPillButton(text = "Reset", onClick = onReset, modifier = Modifier.testTag("counter_reset_btn"))
                }
            )
            val compactHeight = space.isCompactHeight
            Text(
                text = "$value",
                style = MaterialTheme.typography.displayMedium.copy(
                    fontSize = if (compactHeight) 32.sp else 40.sp,
                    fontWeight = FontWeight.Light
                ),
                color = OledTelemetryPlatinum
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier
                        .size(if (compactHeight) 34.dp else 38.dp)
                        .clip(CircleShape)
                        .background(OledGlassControl)
                        .border(0.75.dp, OledGlassBorder, CircleShape)
                        .clickable { onAdjust(-1) }
                        .testTag("counter_minus_btn"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        Icons.Rounded.Remove,
                        contentDescription = stringResource(R.string.cd_decrement),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(16.dp)
                    )
                }
                Box(
                    modifier = Modifier
                        .size(if (compactHeight) 34.dp else 38.dp)
                        .clip(CircleShape)
                        .background(OledCtaWhite)
                        .clickable { onAdjust(1) }
                        .testTag("counter_plus_btn"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        Icons.Rounded.Add,
                        contentDescription = stringResource(R.string.cd_increment),
                        tint = OledOnCtaWhite,
                        modifier = Modifier.size(16.dp)
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun QuickTimerCard(
    fallbackTimer: QuickTimerState,
    timerProvider: (@Composable () -> QuickTimerState)? = null,
    onStartMinutes: (Int) -> Unit,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier
) {
    val qt = timerProvider?.invoke() ?: fallbackTimer
    val progress = if (qt.totalSeconds > 0) {
        qt.remainingSeconds.toFloat() / qt.totalSeconds.toFloat()
    } else 0f

    val space = DeskSpace
    DeskCard(modifier = modifier) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            CardHeaderRow(stringResource(R.string.prod_timer_label), DeskTextSecondary)
            CircularRingGauge(
                progress = progress,
                color = OledActiveLime,
                strokeWidth = 6.dp,
                modifier = Modifier
                    .size(64.dp)
                    .clickable(onClick = onToggle)
            ) {
                Text(
                    text = if (qt.remainingSeconds > 0) formatDuration(qt.remainingSeconds) else "—",
                    style = MaterialTheme.typography.labelSmall.copy(fontSize = 13.sp),
                    color = if (qt.remainingSeconds > 0) DeskTextPrimary else DeskTextMuted
                )
            }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
                verticalArrangement = Arrangement.spacedBy(6.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                listOf(1, 3, 5, 10, 15, 25).forEach { mins ->
                    Surface(
                        onClick = { onStartMinutes(mins) },
                        color = OledGlassControl,
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        shape = CircleShape,
                        modifier = Modifier.testTag("timer_preset_${mins}m")
                    ) {
                        Text(
                            text = "${mins}m",
                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                            color = DeskTextPrimary,
                            modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp)
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun StopwatchCard(
    fallbackStopwatch: StopwatchState,
    stopwatchProvider: (@Composable () -> StopwatchState)? = null,
    onToggle: () -> Unit,
    onReset: () -> Unit,
    modifier: Modifier = Modifier
) {
    val sw = stopwatchProvider?.invoke() ?: fallbackStopwatch
    val totalTenths = sw.elapsedMs / 100L
    val mins = (totalTenths / 600L).toInt()
    val secs = ((totalTenths / 10L) % 60L).toInt()
    val tenths = (totalTenths % 10L).toInt()

    val space = DeskSpace
    DeskCard(modifier = modifier) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            CardHeaderRow(stringResource(R.string.prod_stopwatch_label), DeskTextSecondary)
            val compactHeight = space.isCompactHeight
            Text(
                text = String.format(Locale.US, "%d:%02d.%d", mins, secs, tenths),
                style = MaterialTheme.typography.displayMedium.copy(
                    fontFamily = JetBrainsMono,
                    fontSize = if (compactHeight) 26.sp else 32.sp,
                    fontWeight = FontWeight.Light
                ),
                color = DeskTextPrimary
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier
                        .size(if (compactHeight) 34.dp else 38.dp)
                        .clip(CircleShape)
                        .background(OledGlassControl)
                        .border(0.75.dp, OledGlassBorder, CircleShape)
                        .clickable(onClick = onReset)
                        .testTag("stopwatch_reset_btn"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        Icons.Rounded.Replay,
                        contentDescription = stringResource(R.string.cd_reset_timer),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(16.dp)
                    )
                }
                Box(
                    modifier = Modifier
                        .size(if (compactHeight) 34.dp else 38.dp)
                        .clip(CircleShape)
                        .background(OledCtaWhite)
                        .clickable(onClick = onToggle)
                        .testTag("stopwatch_toggle_btn"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        if (sw.isRunning) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = stringResource(R.string.cd_start_pause_timer),
                        tint = OledOnCtaWhite,
                        modifier = Modifier.size(19.dp)
                    )
                }
            }
        }
    }
}
