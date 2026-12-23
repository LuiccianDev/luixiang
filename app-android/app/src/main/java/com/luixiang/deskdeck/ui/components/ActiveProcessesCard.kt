package com.luixiang.deskdeck.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.AccentViolet
import com.luixiang.deskdeck.ui.theme.DeskOnDanger
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import java.util.Locale

@Composable
fun ActiveProcessesCard(
    processes: List<PcProcessInfo>,
    sortMode: ProcessSortMode,
    onSetSortMode: (ProcessSortMode) -> Unit,
    onTerminateProcess: (PcProcessInfo) -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    var pendingKill by remember { mutableStateOf<PcProcessInfo?>(null) }

    val sortedProcesses = remember(processes, sortMode) {
        when (sortMode) {
            ProcessSortMode.CPU -> processes.sortedByDescending { it.cpuPercent }
            ProcessSortMode.RAM -> processes.sortedByDescending { it.memoryMb }
        }
    }

    DeskCard(
        modifier = modifier.testTag("active_processes_card"),
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.active_processes_header),
                titleColor = AccentCyan,
                trailingContent = {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        ProcessSortMode.entries.forEach { mode ->
                            SmallPillButton(
                                text = "By ${mode.label}",
                                active = sortMode == mode,
                                onClick = { onSetSortMode(mode) },
                                modifier = Modifier.testTag("process_sort_${mode.name}")
                            )
                        }
                    }
                }
            )

            if (sortedProcesses.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 18.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = stringResource(R.string.active_processes_empty),
                        style = MaterialTheme.typography.bodyMedium,
                        color = DeskTextMuted
                    )
                }
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(space.itemGap)) {
                    sortedProcesses.forEach { proc ->
                        key(proc.pid) {
                            val isHeavyCpu = proc.cpuPercent >= 12f
                            val memText = if (proc.memoryMb >= 1024) {
                                String.format(Locale.US, "%.1f GB", proc.memoryMb / 1024f)
                            } else {
                                "${proc.memoryMb} MB"
                            }
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(14.dp))
                                    .background(DeskSurfaceElevated)
                                    .padding(start = 14.dp, end = 6.dp, top = 6.dp, bottom = 6.dp)
                                    .testTag("process_row_${proc.pid}"),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(30.dp)
                                        .clip(CircleShape)
                                        .background((if (isHeavyCpu) AccentAmber else AccentCyan).copy(alpha = 0.14f)),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Memory,
                                        contentDescription = null,
                                        tint = if (isHeavyCpu) AccentAmber else AccentCyan,
                                        modifier = Modifier.size(15.dp)
                                    )
                                }

                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = proc.name,
                                        style = MaterialTheme.typography.bodyLarge.copy(
                                            fontWeight = FontWeight.Medium,
                                            fontSize = 13.sp
                                        ),
                                        color = DeskTextPrimary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                    Text(
                                        text = stringResource(R.string.active_processes_pid_meta, proc.category, proc.pid),
                                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                                        color = DeskTextMuted,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }

                                Surface(
                                    color = DeskSurfacePill,
                                    shape = RoundedCornerShape(8.dp)
                                ) {
                                    Text(
                                        text = String.format(Locale.US, "%.1f%%", proc.cpuPercent),
                                        style = MaterialTheme.typography.labelSmall.copy(
                                            fontFamily = JetBrainsMono,
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.SemiBold
                                        ),
                                        color = if (isHeavyCpu) AccentAmber else AccentCyan,
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                                    )
                                }

                                Spacer(modifier = Modifier.width(2.dp))

                                Text(
                                    text = memText,
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontFamily = JetBrainsMono,
                                        fontSize = 11.sp
                                    ),
                                    color = AccentViolet,
                                    modifier = Modifier.width(52.dp)
                                )

                                Box(
                                    modifier = Modifier
                                        .size(48.dp)
                                        .clip(CircleShape)
                                        .clickable { pendingKill = proc }
                                        .testTag("process_kill_${proc.pid}"),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Close,
                                        contentDescription = stringResource(R.string.cd_end_process),
                                        tint = AccentRedSoft,
                                        modifier = Modifier.size(18.dp)
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pendingKill?.let { proc ->
        AlertDialog(
            onDismissRequest = { pendingKill = null },
            containerColor = DeskSurfaceElevated,
            title = {
                Text(
                    text = stringResource(R.string.confirm_end_process_named_title, proc.name),
                    color = DeskTextPrimary,
                    style = MaterialTheme.typography.titleMedium
                )
            },
            text = {
                Text(
                    text = stringResource(
                        R.string.confirm_end_process_body,
                        proc.pid,
                        String.format(Locale.US, "%.1f%%", proc.cpuPercent),
                        proc.memoryMb
                    ),
                    color = DeskTextSecondary,
                    style = MaterialTheme.typography.bodyMedium
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        onTerminateProcess(proc)
                        pendingKill = null
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = AccentCoral,
                        contentColor = DeskOnDanger
                    ),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.testTag("process_kill_confirm_btn")
                ) {
                    Text(stringResource(R.string.action_end_process), fontWeight = FontWeight.SemiBold)
                }
            },
            dismissButton = {
                TextButton(
                    onClick = { pendingKill = null },
                    modifier = Modifier.testTag("process_kill_cancel_btn")
                ) {
                    Text(stringResource(R.string.action_cancel), color = DeskTextSecondary)
                }
            },
            modifier = Modifier.testTag("process_kill_confirm_dialog")
        )
    }
}
