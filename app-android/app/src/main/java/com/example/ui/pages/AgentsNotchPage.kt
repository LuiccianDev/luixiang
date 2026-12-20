package com.example.ui.pages

import androidx.compose.foundation.background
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.CloseFullscreen
import androidx.compose.material.icons.rounded.DashboardCustomize
import androidx.compose.material.icons.rounded.GppMaybe
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.VerifiedUser
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.data.model.AgentPromptDecision
import com.example.data.model.AgentPromptItem
import com.example.data.model.AgentPromptKind
import com.example.data.model.AgentSession
import com.example.data.model.BridgeCapabilities
import com.example.data.model.NotchControlAction
import com.example.data.model.SessionState
import com.example.ui.components.CardHeaderRow
import com.example.ui.components.DeskCard
import androidx.compose.foundation.BorderStroke
import com.example.ui.theme.AccentAmber
import com.example.ui.theme.AccentCoral
import com.example.ui.theme.DeskSpace
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskSurfacePill
import com.example.ui.theme.DeskTextMuted
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledActiveLimeInk
import com.example.ui.theme.OledCtaWhite
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledOnActiveLime
import com.example.ui.theme.OledOnCtaWhite
import com.example.ui.theme.OledTelemetryLavender
import com.example.ui.theme.OledTelemetryPlatinum
import com.example.ui.theme.isWideDeskLayout
import com.example.viewmodel.DeskUiState

@Composable
fun AgentsNotchPage(
    state: DeskUiState,
    onReplyAgentPrompt: (String, AgentPromptDecision, String?) -> Unit,
    onTriggerNotchControl: (NotchControlAction, String?) -> Unit,
    onPushShelfItem: (String, String, String) -> Unit,
    modifier: Modifier = Modifier,
    onSessionClick: (AgentSession) -> Unit = {}
) {
    val space = DeskSpace
    val agentsEnabled = state.hasCapability(BridgeCapabilities.AGENTS_MIRROR)
    val notchEnabled = state.hasCapability(BridgeCapabilities.NOTCH_CONTROLS)
    val working = state.sessions.count { it.state == SessionState.WORKING }
    val waiting = state.sessions.count { it.state == SessionState.WAITING }
    val idle = state.sessions.count { it.state == SessionState.IDLE }
    val sessionSummary = "$working working · $waiting waiting · $idle idle"

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("agents_notch_page")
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
                        .weight(1.18f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    AgentApprovalsPanel(
                        prompts = state.agentPrompts,
                        agentsEnabled = agentsEnabled,
                        onReply = onReplyAgentPrompt,
                        scrollable = true,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1.18f)
                    )
                    SessionsListCard(
                        sessions = state.sessions,
                        summary = sessionSummary,
                        onSessionClick = onSessionClick,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(0.92f)
                    )
                }

                Column(
                    modifier = Modifier
                        .weight(0.92f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    if (notchEnabled) {
                        NotchControlsShelfPanel(
                            notchStyle = state.notchStyle,
                            pcName = state.config.pcName,
                            onTriggerNotchControl = onTriggerNotchControl,
                            onPushShelfItem = onPushShelfItem,
                            scrollable = true,
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1.28f)
                        )
                    }
                    QuotaRingCard(
                        percent = state.sessionQuotaPercent,
                        label = state.sessionQuotaLabel,
                        resetText = state.sessionQuotaReset,
                        hostCpuPercent = state.telemetry.cpuPercent,
                        hostRamUsedGb = state.telemetry.ramUsedGb,
                        hostRamTotalGb = state.telemetry.ramTotalGb,
                        connectionBadge = state.config.mode.badge,
                        isConnected = state.connectionStatus == com.example.data.model.ConnectionStatus.CONNECTED,
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(if (notchEnabled) 0.72f else 1f)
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
                AgentApprovalsPanel(
                    prompts = state.agentPrompts,
                    agentsEnabled = agentsEnabled,
                    onReply = onReplyAgentPrompt,
                    scrollable = false,
                    modifier = Modifier.fillMaxWidth()
                )
                SessionsListCard(
                    sessions = state.sessions,
                    summary = sessionSummary,
                    onSessionClick = onSessionClick,
                    scrollable = false,
                    modifier = Modifier.fillMaxWidth()
                )
                QuotaRingCard(
                    percent = state.sessionQuotaPercent,
                    label = state.sessionQuotaLabel,
                    resetText = state.sessionQuotaReset,
                    hostCpuPercent = state.telemetry.cpuPercent,
                    hostRamUsedGb = state.telemetry.ramUsedGb,
                    hostRamTotalGb = state.telemetry.ramTotalGb,
                    connectionBadge = state.config.mode.badge,
                    isConnected = state.connectionStatus == com.example.data.model.ConnectionStatus.CONNECTED,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(188.dp)
                )
                if (notchEnabled) {
                    NotchControlsShelfPanel(
                        notchStyle = state.notchStyle,
                        pcName = state.config.pcName,
                        onTriggerNotchControl = onTriggerNotchControl,
                        onPushShelfItem = onPushShelfItem,
                        scrollable = false,
                        modifier = Modifier.fillMaxWidth()
                    )
                }
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
private fun AgentApprovalsPanel(
    prompts: List<AgentPromptItem>,
    agentsEnabled: Boolean,
    onReply: (String, AgentPromptDecision, String?) -> Unit,
    scrollable: Boolean,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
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
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.agents_page_title),
                titleColor = DeskTextSecondary,
                trailingText = if (prompts.isEmpty()) stringResource(R.string.agents_idle) else stringResource(R.string.agents_pending_count, prompts.size)
            )

            if (!agentsEnabled) {
                AgentEmptyCard(
                    title = stringResource(R.string.agents_mirror_disabled_title),
                    subtitle = stringResource(R.string.agents_mirror_disabled_subtitle)
                )
            } else if (prompts.isEmpty()) {
                AgentEmptyCard(
                    title = stringResource(R.string.agents_empty_title),
                    subtitle = stringResource(R.string.agents_empty_subtitle)
                )
            } else {
                prompts.forEach { prompt ->
                    AgentPromptCard(
                        prompt = prompt,
                        onReply = onReply
                    )
                }
            }
        }
    }
}

@Composable
private fun AgentEmptyCard(
    title: String,
    subtitle: String
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(DeskSurfaceElevated)
            .padding(horizontal = 18.dp, vertical = 22.dp)
            .testTag("agents_empty_state"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp)
    ) {
        Icon(
            imageVector = Icons.Rounded.AutoAwesome,
            contentDescription = null,
            tint = OledTelemetryLavender,
            modifier = Modifier.size(26.dp)
        )
        Text(
            text = title,
            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold),
            color = DeskTextPrimary
        )
        Text(
            text = subtitle,
            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
            color = DeskTextSecondary
        )
    }
}

@Composable
private fun AgentPromptCard(
    prompt: AgentPromptItem,
    onReply: (String, AgentPromptDecision, String?) -> Unit
) {
    val compactHeight = DeskSpace.isCompactHeight
    val timerColor = if (prompt.remainingSec <= 30) AccentAmber else OledActiveLimeInk
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(DeskSurfaceElevated)
            .padding(if (compactHeight) 13.dp else 15.dp)
            .testTag("agent_prompt_card_${prompt.promptId}"),
        verticalArrangement = Arrangement.spacedBy(if (compactHeight) 9.dp else 11.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.weight(1f)
            ) {
                Surface(
                    color = OledGlassControl,
                    shape = CircleShape
                ) {
                    Text(
                        text = prompt.clientName,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 11.sp
                        ),
                        color = OledTelemetryPlatinum,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp)
                    )
                }

                Surface(
                    color = if (prompt.signerVerified) OledActiveLimeInk.copy(alpha = 0.14f) else AccentCoral.copy(alpha = 0.14f),
                    shape = CircleShape
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                    ) {
                        Icon(
                            imageVector = if (prompt.signerVerified) Icons.Rounded.VerifiedUser else Icons.Rounded.GppMaybe,
                            contentDescription = null,
                            tint = if (prompt.signerVerified) OledActiveLimeInk else AccentCoral,
                            modifier = Modifier.size(13.dp)
                        )
                        Text(
                            text = if (prompt.signerVerified) {
                                stringResource(R.string.agents_signer_verified)
                            } else {
                                stringResource(R.string.agents_signer_unverified)
                            },
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                            color = if (prompt.signerVerified) OledActiveLimeInk else AccentCoral
                        )
                    }
                }
            }

            Surface(
                color = timerColor.copy(alpha = 0.14f),
                shape = RoundedCornerShape(8.dp)
            ) {
                Text(
                    text = "${prompt.remainingSec}s",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold
                    ),
                    color = timerColor,
                    modifier = Modifier
                        .padding(horizontal = 8.dp, vertical = 4.dp)
                        .testTag("agent_timer_${prompt.promptId}")
                )
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = prompt.title,
                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold),
                color = DeskTextPrimary
            )
            if (prompt.detail.isNotBlank()) {
                Text(
                    text = prompt.detail,
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                    color = DeskTextSecondary
                )
            }
        }

        if (prompt.isScriptRunner) {
            Surface(
                color = AccentAmber.copy(alpha = 0.14f),
                shape = RoundedCornerShape(10.dp),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("agent_script_warning_${prompt.promptId}")
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.WarningAmber,
                        contentDescription = null,
                        tint = AccentAmber,
                        modifier = Modifier.size(16.dp)
                    )
                    Text(
                        text = stringResource(R.string.agents_script_runner_warning),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 11.sp),
                        color = AccentAmber
                    )
                }
            }
        }

        if (!prompt.commandPreview.isNullOrBlank()) {
            Surface(
                color = DeskSurfacePill,
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Terminal,
                        contentDescription = null,
                        tint = DeskTextMuted,
                        modifier = Modifier.size(15.dp)
                    )
                    Text(
                        text = prompt.commandPreview,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp
                        ),
                        color = DeskTextPrimary
                    )
                }
            }
        }

        if (prompt.kind == AgentPromptKind.PERMISSION) {
            val btnHeight = if (compactHeight) 35.dp else 38.dp
            val btnPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 2.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                FilledTonalButton(
                    onClick = { onReply(prompt.promptId, AgentPromptDecision.DENY, null) },
                    enabled = !prompt.isSubmitting,
                    shape = CircleShape,
                    contentPadding = btnPadding,
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = AccentCoral.copy(alpha = 0.16f),
                        contentColor = AccentCoral
                    ),
                    modifier = Modifier
                        .weight(0.95f)
                        .height(btnHeight)
                        .testTag("agent_deny_${prompt.promptId}")
                ) {
                    Text(
                        text = stringResource(R.string.agents_action_deny),
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.5.sp,
                        maxLines = 1
                    )
                }
                Button(
                    onClick = { onReply(prompt.promptId, AgentPromptDecision.ALLOW, null) },
                    enabled = !prompt.isSubmitting,
                    shape = CircleShape,
                    contentPadding = btnPadding,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = OledCtaWhite,
                        contentColor = OledOnCtaWhite
                    ),
                    modifier = Modifier
                        .weight(0.95f)
                        .height(btnHeight)
                        .testTag("agent_allow_${prompt.promptId}")
                ) {
                    Text(
                        text = stringResource(R.string.agents_action_allow),
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.5.sp,
                        maxLines = 1
                    )
                }
                FilledTonalButton(
                    onClick = { onReply(prompt.promptId, AgentPromptDecision.ALWAYS_ALLOW, null) },
                    enabled = !prompt.isSubmitting,
                    shape = CircleShape,
                    contentPadding = btnPadding,
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = OledActiveLime,
                        contentColor = OledOnActiveLime
                    ),
                    modifier = Modifier
                        .weight(1.22f)
                        .height(btnHeight)
                        .testTag("agent_always_${prompt.promptId}")
                ) {
                    Text(
                        text = stringResource(R.string.agents_action_always_allow),
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.5.sp,
                        maxLines = 1
                    )
                }
            }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                prompt.choices.forEachIndexed { idx, choice ->
                    FilledTonalButton(
                        onClick = { onReply(prompt.promptId, AgentPromptDecision.CHOICE, choice) },
                        enabled = !prompt.isSubmitting,
                        shape = RoundedCornerShape(12.dp),
                        contentPadding = PaddingValues(horizontal = 13.dp, vertical = 6.dp),
                        colors = ButtonDefaults.filledTonalButtonColors(
                            containerColor = OledGlassControl,
                            contentColor = DeskTextPrimary
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = 38.dp)
                            .testTag("agent_choice_${prompt.promptId}_$idx")
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(
                                text = choice,
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium
                                ),
                                color = DeskTextPrimary
                            )
                            Icon(
                                imageVector = Icons.Rounded.CheckCircle,
                                contentDescription = null,
                                tint = OledActiveLimeInk,
                                modifier = Modifier.size(15.dp)
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NotchControlsShelfPanel(
    notchStyle: String,
    pcName: String,
    onTriggerNotchControl: (NotchControlAction, String?) -> Unit,
    onPushShelfItem: (String, String, String) -> Unit,
    scrollable: Boolean,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    var shelfInput by remember { mutableStateOf("") }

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
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.notch_controls_header),
                titleColor = DeskTextSecondary,
                trailingText = "$pcName · ${notchStyle.uppercase()}"
            )

            val rows = NotchControlAction.entries.chunked(2)
            Column(verticalArrangement = Arrangement.spacedBy(space.itemGap)) {
                rows.forEach { pair ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(space.itemGap)
                    ) {
                        pair.forEach { action ->
                            val (icon, tint) = notchActionVisual(action)
                            NotchActionTile(
                                label = action.label,
                                icon = icon,
                                tint = tint,
                                onClick = {
                                    val view = if (action == NotchControlAction.OPEN_VIEW) "pomodoro" else null
                                    onTriggerNotchControl(action, view)
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .testTag("notch_action_${action.name}")
                            )
                        }
                    }
                }
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(DeskSurfaceElevated)
                    .padding(if (space.isCompactHeight) 11.dp else 13.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text(
                    text = stringResource(R.string.share_to_shelf_label),
                    style = MaterialTheme.typography.labelMedium.copy(fontSize = 10.5.sp),
                    color = DeskTextSecondary
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    TextField(
                        value = shelfInput,
                        onValueChange = { shelfInput = it },
                        placeholder = {
                            Text(stringResource(R.string.agents_shelf_placeholder), fontSize = 11.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        },
                        singleLine = true,
                        textStyle = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                        shape = RoundedCornerShape(12.dp),
                        colors = TextFieldDefaults.colors(
                            focusedContainerColor = DeskSurfacePill,
                            unfocusedContainerColor = DeskSurfacePill,
                            focusedIndicatorColor = Color.Transparent,
                            unfocusedIndicatorColor = Color.Transparent,
                            focusedTextColor = DeskTextPrimary,
                            unfocusedTextColor = DeskTextPrimary
                        ),
                        modifier = Modifier
                            .weight(1f)
                            .testTag("shelf_quick_input")
                    )
                    val quickLinkLabel = stringResource(R.string.agents_quick_link)
                    val quickSnippetLabel = stringResource(R.string.agents_quick_snippet)
                    Button(
                        onClick = {
                            val trimmed = shelfInput.trim()
                            if (trimmed.isNotEmpty()) {
                                val isUrl = trimmed.startsWith("http://", ignoreCase = true) ||
                                    trimmed.startsWith("https://", ignoreCase = true)
                                onPushShelfItem(
                                    if (isUrl) "link" else "text",
                                    if (isUrl) quickLinkLabel else quickSnippetLabel,
                                    trimmed
                                )
                                shelfInput = ""
                            }
                        },
                        enabled = shelfInput.isNotBlank(),
                        shape = CircleShape,
                        contentPadding = PaddingValues(0.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = OledCtaWhite,
                            contentColor = OledOnCtaWhite,
                            disabledContainerColor = OledGlassControl,
                            disabledContentColor = DeskTextMuted
                        ),
                        modifier = Modifier
                            .size(38.dp)
                            .testTag("shelf_quick_send_btn")
                    ) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.Send,
                            contentDescription = stringResource(R.string.cd_shelf_send),
                            modifier = Modifier.size(16.dp)
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun NotchActionTile(
    label: String,
    icon: ImageVector,
    tint: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val compactHeight = DeskSpace.isCompactHeight
    Surface(
        onClick = onClick,
        color = OledGlassControl,
        border = BorderStroke(0.75.dp, OledGlassBorder),
        shape = RoundedCornerShape(14.dp),
        modifier = modifier.height(if (compactHeight) 46.dp else 52.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(if (compactHeight) 28.dp else 30.dp)
                    .clip(CircleShape)
                    .background(OledGlassControl),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = icon,
                    contentDescription = label,
                    tint = tint,
                    modifier = Modifier.size(15.dp)
                )
            }
            Text(
                text = label,
                style = MaterialTheme.typography.bodyMedium.copy(
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 11.5.sp
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
private fun notchActionVisual(action: NotchControlAction): Pair<ImageVector, Color> = when (action) {
    NotchControlAction.OPEN_VIEW -> Icons.Rounded.OpenInNew to OledTelemetryPlatinum
    NotchControlAction.COLLAPSE -> Icons.Rounded.CloseFullscreen to OledTelemetryPlatinum
    NotchControlAction.TOGGLE_SHELL_STYLE -> Icons.Rounded.DashboardCustomize to OledTelemetryPlatinum
    NotchControlAction.START_DICTATION -> Icons.Rounded.Mic to OledTelemetryPlatinum
}
