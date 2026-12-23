package com.luixiang.deskdeck.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.rounded.Replay
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.CircularRingGauge
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.formatDuration
import androidx.compose.foundation.BorderStroke
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskOnDanger
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.DeskUiState
import java.util.Locale

@Composable
fun StayAwakePage(
    state: DeskUiState,
    onSetDurationMinutes: (Int) -> Unit,
    onToggleStayAwake: () -> Unit,
    modifier: Modifier = Modifier,
    onToggleFocus: () -> Unit = {},
    onResetFocus: () -> Unit = {},
    onSkipFocus: () -> Unit = {}
) {
    val space = DeskSpace

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("stay_awake_page")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                horizontalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                StayAwakeDialCard(
                    state = state,
                    onSetDurationMinutes = onSetDurationMinutes,
                    onToggleStayAwake = onToggleStayAwake,
                    scrollable = true,
                    modifier = Modifier
                        .weight(1.25f)
                        .fillMaxHeight()
                )
                StayAwakeFocusLinkCard(
                    state = state,
                    onToggleFocus = onToggleFocus,
                    onResetFocus = onResetFocus,
                    onSkipFocus = onSkipFocus,
                    modifier = Modifier
                        .weight(0.75f)
                        .fillMaxHeight()
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                StayAwakeDialCard(
                    state = state,
                    onSetDurationMinutes = onSetDurationMinutes,
                    onToggleStayAwake = onToggleStayAwake,
                    scrollable = false,
                    modifier = Modifier.fillMaxWidth()
                )
                StayAwakeFocusLinkCard(
                    state = state,
                    onToggleFocus = onToggleFocus,
                    onResetFocus = onResetFocus,
                    onSkipFocus = onSkipFocus,
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
private fun StayAwakeDialCard(
    state: DeskUiState,
    onSetDurationMinutes: (Int) -> Unit,
    onToggleStayAwake: () -> Unit,
    scrollable: Boolean,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val stayAwake = state.stayAwake
    val totalSec = (stayAwake.durationMinutes * 60).coerceAtLeast(1)
    val progress = (stayAwake.remainingSeconds.toFloat() / totalSec.toFloat()).coerceIn(0f, 1f)
    val accent = if (stayAwake.enabled) OledActiveLime else OledTelemetryPlatinum

    DeskCard(modifier = modifier, cornerRadius = space.cardCornerRadius) {
        val colModifier = if (scrollable) {
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(space.cardPadding)
        } else {
            Modifier
                .fillMaxWidth()
                .padding(space.cardPadding)
        }
        Column(
            modifier = colModifier,
            verticalArrangement = Arrangement.spacedBy(space.sectionGap),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            CardHeaderRow(
                title = stringResource(R.string.stay_awake_title),
                titleColor = accent,
                trailingText = if (stayAwake.enabled) stringResource(R.string.stay_awake_active) else stringResource(R.string.stay_awake_standby)
            )

            val compactHeight = space.isCompactHeight
            CircularRingGauge(
                progress = if (stayAwake.enabled) progress else 1f,
                color = accent,
                modifier = Modifier
                    .padding(vertical = 2.dp)
                    .size(if (compactHeight) 114.dp else 136.dp),
                strokeWidth = if (compactHeight) 8.dp else 9.dp
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Icon(
                        imageVector = Icons.Rounded.WbSunny,
                        contentDescription = null,
                        tint = accent,
                        modifier = Modifier.size(if (compactHeight) 16.dp else 18.dp)
                    )
                    Spacer(modifier = Modifier.height(2.dp))
                    Text(
                        text = formatHms(stayAwake.remainingSeconds),
                        style = MaterialTheme.typography.headlineMedium.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = if (compactHeight) 19.sp else 22.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary,
                        modifier = Modifier.testTag("stay_awake_countdown")
                    )
                    Text(
                        text = stringResource(R.string.stay_awake_target_minutes, stayAwake.durationMinutes),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 10.5.sp),
                        color = DeskTextSecondary
                    )
                }
            }

            // Duration stepper (15m .. 240m, step 5m)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(DeskSurfaceElevated)
                    .padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                FilledTonalButton(
                    onClick = { onSetDurationMinutes((stayAwake.durationMinutes - 5).coerceAtLeast(15)) },
                    enabled = stayAwake.durationMinutes > 15,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledGlassControl,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .height(34.dp)
                        .testTag("stay_awake_minus_btn")
                ) {
                    Icon(Icons.Rounded.Remove, contentDescription = stringResource(R.string.cd_decrease_5_min), modifier = Modifier.size(15.dp))
                    Spacer(modifier = Modifier.width(3.dp))
                    Text("5m", fontFamily = JetBrainsMono, fontSize = 11.5.sp)
                }

                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        text = stringResource(R.string.stay_awake_duration_label),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                        color = DeskTextMuted
                    )
                    Text(
                        text = formatMinutesLabel(stayAwake.durationMinutes),
                        style = MaterialTheme.typography.titleMedium.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Bold
                        ),
                        color = DeskTextPrimary,
                        modifier = Modifier.testTag("stay_awake_duration_value")
                    )
                }

                FilledTonalButton(
                    onClick = { onSetDurationMinutes((stayAwake.durationMinutes + 5).coerceAtMost(240)) },
                    enabled = stayAwake.durationMinutes < 240,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledGlassControl,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .height(34.dp)
                        .testTag("stay_awake_plus_btn")
                ) {
                    Icon(Icons.Rounded.Add, contentDescription = stringResource(R.string.cd_increase_5_min), modifier = Modifier.size(15.dp))
                    Spacer(modifier = Modifier.width(3.dp))
                    Text("5m", fontFamily = JetBrainsMono, fontSize = 11.5.sp)
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                listOf(15, 30, 60, 120, 240).forEach { preset ->
                    val selected = stayAwake.durationMinutes == preset
                    Surface(
                        onClick = { onSetDurationMinutes(preset) },
                        color = if (selected) OledActiveLime else OledGlassControl,
                        border = if (selected) null else BorderStroke(0.75.dp, OledGlassBorder),
                        shape = CircleShape,
                        modifier = Modifier
                            .weight(1f)
                            .height(34.dp)
                            .testTag("stay_awake_preset_$preset")
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(
                                text = if (preset >= 60) "${preset / 60}h" else "${preset}m",
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontFamily = JetBrainsMono,
                                    fontSize = 11.sp,
                                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium
                                ),
                                color = if (selected) OledOnActiveLime else DeskTextSecondary
                            )
                        }
                    }
                }
            }

            Button(
                onClick = onToggleStayAwake,
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (stayAwake.enabled) AccentCoral else OledCtaWhite,
                    contentColor = if (stayAwake.enabled) DeskOnDanger else OledOnCtaWhite
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .height(40.dp)
                    .testTag("stay_awake_toggle_btn")
            ) {
                Icon(
                    imageVector = if (stayAwake.enabled) Icons.Rounded.Stop else Icons.Rounded.PlayArrow,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp)
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text(
                    text = if (stayAwake.enabled) {
                        stringResource(R.string.stay_awake_stop)
                    } else {
                        stringResource(R.string.stay_awake_start)
                    },
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 13.sp
                )
            }
        }
    }
}

@Composable
private fun StayAwakeFocusLinkCard(
    state: DeskUiState,
    onToggleFocus: () -> Unit,
    onResetFocus: () -> Unit,
    onSkipFocus: () -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val focus = state.focusTimer
    val isBreak = focus.modeLabel != "Focus"
    val accent = if (isBreak) OledActiveLime else OledTelemetryLavender

    DeskCard(
        modifier = modifier.testTag("stay_awake_focus_link_card"),
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            CardHeaderRow(
                title = stringResource(R.string.stay_awake_focus_link_title),
                titleColor = DeskTextSecondary,
                trailingText = stringResource(R.string.focus_sessions_count, focus.completedSessions)
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(OledGlassControl)
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    Text(
                        text = focus.modeLabel.uppercase(),
                        style = MaterialTheme.typography.labelMedium,
                        color = accent
                    )
                    Text(
                        text = stringResource(R.string.stay_awake_focus_link_subtitle),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.5.sp),
                        color = DeskTextSecondary,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                Spacer(modifier = Modifier.width(10.dp))
                Text(
                    text = formatDuration(focus.remainingSeconds),
                    style = MaterialTheme.typography.headlineMedium.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 22.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextPrimary
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                FilledTonalButton(
                    onClick = onResetFocus,
                    shape = CircleShape,
                    contentPadding = PaddingValues(0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledGlassControl,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .size(42.dp)
                        .testTag("stay_awake_pomodoro_reset_btn")
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Replay,
                        contentDescription = stringResource(R.string.cd_reset_timer),
                        modifier = Modifier.size(18.dp)
                    )
                }

                Button(
                    onClick = onToggleFocus,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = if (focus.isRunning) OledGlassControl else accent,
                        contentColor = if (focus.isRunning) DeskTextPrimary else OledOnActiveLime
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .minimumInteractiveComponentSize()
                        .height(42.dp)
                        .testTag("stay_awake_pomodoro_toggle_btn")
                ) {
                    Icon(
                        imageVector = if (focus.isRunning) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = if (focus.isRunning) {
                            stringResource(R.string.ops_pause_btn)
                        } else {
                            stringResource(R.string.stay_awake_start)
                        },
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.5.sp
                    )
                }

                FilledTonalButton(
                    onClick = onSkipFocus,
                    shape = CircleShape,
                    contentPadding = PaddingValues(0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledGlassControl,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .size(42.dp)
                        .testTag("stay_awake_pomodoro_skip_btn")
                ) {
                    Icon(
                        imageVector = Icons.Rounded.SkipNext,
                        contentDescription = stringResource(R.string.cd_skip_timer),
                        modifier = Modifier.size(18.dp)
                    )
                }
            }
        }
    }
}

@Composable
fun NotesSyncPage(
    state: DeskUiState,
    onUpsertNote: (String?, String, String, Boolean) -> Unit,
    onTogglePin: (String) -> Unit,
    onDeleteNote: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    var editingNote by remember { mutableStateOf<DeskNote?>(null) }
    var showCreateDialog by remember { mutableStateOf(false) }

    val (sortedNotes, pinned, others) = remember(state.notes) {
        val sorted = state.notes.sortedWith(
            compareByDescending<DeskNote> { it.pinned }.thenByDescending { it.updatedAtMs }
        )
        val pinnedList = ArrayList<DeskNote>(sorted.size)
        val otherList = ArrayList<DeskNote>(sorted.size)
        for (note in sorted) {
            if (note.pinned) pinnedList.add(note) else otherList.add(note)
        }
        Triple(sorted, pinnedList, otherList)
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical)
            .testTag("notes_sync_page"),
        verticalArrangement = Arrangement.spacedBy(space.cardGap)
    ) {
        DeskCard(modifier = Modifier.fillMaxWidth(), cornerRadius = space.cardCornerRadius) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = space.cardPadding, vertical = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column {
                    Text(
                        text = stringResource(R.string.notes_page_title),
                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold),
                        color = DeskTextPrimary
                    )
                    Text(
                        text = stringResource(R.string.notes_header_summary, sortedNotes.size, state.config.pcName),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                        color = DeskTextSecondary
                    )
                }
                Button(
                    onClick = { showCreateDialog = true },
                    shape = CircleShape,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = OledCtaWhite,
                        contentColor = OledOnCtaWhite
                    ),
                    modifier = Modifier
                        .heightIn(min = 48.dp)
                        .testTag("notes_new_btn")
                ) {
                    Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(stringResource(R.string.notes_add_action), fontWeight = FontWeight.SemiBold)
                }
            }
        }

        if (sortedNotes.isEmpty()) {
            DeskCard(modifier = Modifier.fillMaxWidth(), cornerRadius = space.cardCornerRadius) {
                Text(
                    text = stringResource(R.string.notes_empty_state),
                    style = MaterialTheme.typography.bodyMedium,
                    color = DeskTextMuted,
                    modifier = Modifier.padding(24.dp)
                )
            }
        } else {
            if (pinned.isNotEmpty()) {
                NotesSectionCard(
                    header = stringResource(R.string.notes_pinned_header),
                    accent = OledActiveLime,
                    notes = pinned,
                    onEditNote = { editingNote = it },
                    onTogglePin = onTogglePin
                )
            }
            if (others.isNotEmpty()) {
                NotesSectionCard(
                    header = stringResource(R.string.notes_other_header),
                    accent = DeskTextSecondary,
                    notes = others,
                    onEditNote = { editingNote = it },
                    onTogglePin = onTogglePin
                )
            }
        }
        Spacer(modifier = Modifier.height(space.bottomScrollPadding))
    }

    if (showCreateDialog) {
        NoteEditorDialog(
            initial = null,
            onDismiss = { showCreateDialog = false },
            onSave = { title, body, pinnedFlag ->
                onUpsertNote(null, title, body, pinnedFlag)
                showCreateDialog = false
            },
            onDelete = null
        )
    }

    editingNote?.let { target ->
        NoteEditorDialog(
            initial = target,
            onDismiss = { editingNote = null },
            onSave = { title, body, pinnedFlag ->
                onUpsertNote(target.noteId, title, body, pinnedFlag)
                editingNote = null
            },
            onDelete = {
                onDeleteNote(target.noteId)
                editingNote = null
            }
        )
    }
}

@Composable
private fun NotesSectionCard(
    header: String,
    accent: Color,
    notes: List<DeskNote>,
    onEditNote: (DeskNote) -> Unit,
    onTogglePin: (String) -> Unit
) {
    val space = DeskSpace
    DeskCard(modifier = Modifier.fillMaxWidth(), cornerRadius = space.cardCornerRadius) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            CardHeaderRow(title = header, titleColor = accent, trailingText = "${notes.size}")
            notes.forEach { note ->
                key(note.noteId) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(14.dp))
                            .background(DeskSurfaceElevated)
                            .clickable { onEditNote(note) }
                            .padding(horizontal = 14.dp, vertical = 12.dp)
                            .testTag("note_card_${note.noteId}"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(
                            modifier = Modifier
                                .weight(1f)
                                .padding(end = 8.dp),
                            verticalArrangement = Arrangement.spacedBy(3.dp)
                        ) {
                            Text(
                                text = note.title,
                                style = MaterialTheme.typography.titleMedium.copy(
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 14.sp
                                ),
                                color = DeskTextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            if (note.body.isNotBlank()) {
                                Text(
                                    text = note.body,
                                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                                    color = DeskTextSecondary,
                                    maxLines = 3,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                        IconButton(
                            onClick = { onTogglePin(note.noteId) },
                            modifier = Modifier
                                .size(48.dp)
                                .testTag("note_pin_${note.noteId}")
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.PushPin,
                                contentDescription = stringResource(R.string.cd_pin_note),
                                tint = if (note.pinned) OledActiveLime else DeskTextMuted,
                                modifier = Modifier.size(20.dp)
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NoteEditorDialog(
    initial: DeskNote?,
    onDismiss: () -> Unit,
    onSave: (String, String, Boolean) -> Unit,
    onDelete: (() -> Unit)?
) {
    var title by remember(initial) { mutableStateOf(initial?.title.orEmpty()) }
    var body by remember(initial) { mutableStateOf(initial?.body.orEmpty()) }
    var pinned by remember(initial) { mutableStateOf(initial?.pinned ?: false) }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        com.luixiang.deskdeck.ui.theme.ProvideAppLocale {
        Surface(
            color = DeskSurface,
            shape = RoundedCornerShape(22.dp),
            modifier = Modifier
                .fillMaxWidth(0.9f)
                .widthIn(max = 520.dp)
                .testTag("note_editor_dialog")
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text(
                    text = if (initial == null) stringResource(R.string.notes_editor_new_title) else stringResource(R.string.notes_editor_edit_title),
                    style = MaterialTheme.typography.titleLarge,
                    color = DeskTextPrimary
                )

                TextField(
                    value = title,
                    onValueChange = { title = it },
                    label = { Text(stringResource(R.string.notes_title_field)) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = DeskSurfaceElevated,
                        unfocusedContainerColor = DeskSurfaceElevated,
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                        focusedTextColor = DeskTextPrimary,
                        unfocusedTextColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("note_editor_title")
                )

                TextField(
                    value = body,
                    onValueChange = { body = it },
                    label = { Text(stringResource(R.string.notes_body_field)) },
                    minLines = 3,
                    maxLines = 6,
                    shape = RoundedCornerShape(12.dp),
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = DeskSurfaceElevated,
                        unfocusedContainerColor = DeskSurfaceElevated,
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                        focusedTextColor = DeskTextPrimary,
                        unfocusedTextColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("note_editor_body")
                )

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(DeskSurfaceElevated)
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = stringResource(R.string.notes_pin_to_top),
                        style = MaterialTheme.typography.bodyLarge,
                        color = DeskTextPrimary
                    )
                    Switch(
                        checked = pinned,
                        onCheckedChange = { pinned = it },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = OledOnActiveLime,
                            checkedTrackColor = OledActiveLime
                        ),
                        modifier = Modifier.testTag("note_editor_pin")
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    if (onDelete != null) {
                        TextButton(
                            onClick = onDelete,
                            modifier = Modifier.testTag("note_editor_delete")
                        ) {
                            Icon(Icons.Rounded.DeleteOutline, contentDescription = null, tint = AccentCoral)
                            Spacer(modifier = Modifier.width(4.dp))
                            Text(stringResource(R.string.macro_editor_delete_btn), color = AccentCoral)
                        }
                    } else {
                        Spacer(modifier = Modifier.width(1.dp))
                    }

                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TextButton(onClick = onDismiss) {
                            Text(stringResource(R.string.action_cancel), color = DeskTextSecondary)
                        }
                        Button(
                            onClick = { onSave(title, body, pinned) },
                            shape = CircleShape,
                            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                            colors = ButtonDefaults.buttonColors(
                                containerColor = OledCtaWhite,
                                contentColor = OledOnCtaWhite
                            ),
                            modifier = Modifier
                                .height(38.dp)
                                .testTag("note_editor_save")
                        ) {
                            Text(stringResource(R.string.notes_save_sync_btn), fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp)
                        }
                    }
                }
            }
        }
        }
    }
}

private fun formatHms(totalSeconds: Int): String {
    val clamped = totalSeconds.coerceAtLeast(0)
    val hrs = clamped / 3600
    val mins = (clamped % 3600) / 60
    val secs = clamped % 60
    return String.format(Locale.US, "%d:%02d:%02d", hrs, mins, secs)
}

private fun formatMinutesLabel(minutes: Int): String {
    val hrs = minutes / 60
    val rem = minutes % 60
    return when {
        hrs > 0 && rem > 0 -> "${hrs}h ${rem}m"
        hrs > 0 -> "${hrs}h"
        else -> "${minutes}m"
    }
}
