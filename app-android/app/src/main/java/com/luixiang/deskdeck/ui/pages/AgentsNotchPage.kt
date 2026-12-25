package com.luixiang.deskdeck.ui.pages

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.GppMaybe
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.VerifiedUser
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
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
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.NotchViewTarget
import com.luixiang.deskdeck.data.model.SessionState
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.lucideDrawableForKey
import com.luixiang.deskdeck.ui.labelRes
import kotlinx.coroutines.delay
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.DeskUiState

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
                AgentApprovalsPanel(
                    prompts = state.agentPrompts,
                    agentsEnabled = agentsEnabled,
                    onReply = onReplyAgentPrompt,
                    scrollable = true,
                    modifier = Modifier
                        .weight(1.18f)
                        .fillMaxHeight()
                )
                SessionsListCard(
                    sessions = state.sessions,
                    summary = sessionSummary,
                    onSessionClick = onSessionClick,
                    modifier = Modifier
                        .weight(0.82f)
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
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
fun NotchControlsPage(
    state: DeskUiState,
    onTriggerNotchControl: (NotchControlAction, String?) -> Unit,
    onPushShelfItem: (String, String, String) -> Unit,
    onConsumePendingShelfDraft: () -> Unit = {},
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val notchEnabled = state.hasCapability(BridgeCapabilities.NOTCH_CONTROLS)

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("notch_controls_page")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                horizontalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                NotchActionsCard(
                    notchStyle = state.notchStyle,
                    pcName = state.config.pcName,
                    enabled = notchEnabled,
                    onTriggerNotchControl = onTriggerNotchControl,
                    modifier = Modifier
                        .weight(1.08f)
                        .fillMaxHeight()
                )
                ShelfQuickSendCard(
                    onPushShelfItem = onPushShelfItem,
                    pendingDraft = state.pendingShelfDraft,
                    onConsumePendingDraft = onConsumePendingShelfDraft,
                    modifier = Modifier
                        .weight(0.92f)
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
                NotchActionsCard(
                    notchStyle = state.notchStyle,
                    pcName = state.config.pcName,
                    enabled = notchEnabled,
                    onTriggerNotchControl = onTriggerNotchControl,
                    modifier = Modifier.fillMaxWidth()
                )
                ShelfQuickSendCard(
                    onPushShelfItem = onPushShelfItem,
                    pendingDraft = state.pendingShelfDraft,
                    onConsumePendingDraft = onConsumePendingShelfDraft,
                    modifier = Modifier.fillMaxWidth()
                )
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
                    color = if (prompt.signerVerified) OledActiveSoftTint else AccentCoral.copy(alpha = 0.14f),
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
private fun NotchActionsCard(
    notchStyle: String,
    pcName: String,
    enabled: Boolean,
    onTriggerNotchControl: (NotchControlAction, String?) -> Unit,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    var lastSelectedView by remember { mutableStateOf<String?>(null) }
    var lastQuickAction by remember { mutableStateOf<NotchControlAction?>(null) }

    LaunchedEffect(lastSelectedView, lastQuickAction) {
        if (lastSelectedView != null || lastQuickAction != null) {
            delay(500L)
            lastSelectedView = null
            lastQuickAction = null
        }
    }

    val quickActions = listOf(
        NotchControlAction.START_DICTATION,
        NotchControlAction.TOGGLE_SHELL_STYLE,
        NotchControlAction.TOGGLE_CLIPBOARD,
        NotchControlAction.COLLAPSE
    )

    DeskCard(modifier = modifier, cornerRadius = space.cardCornerRadius) {
        val scrollMod = if (space.isCompactHeight) {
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
            modifier = scrollMod,
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.notch_controls_header),
                titleColor = DeskTextPrimary,
                trailingText = "$pcName · ${notchStyle.uppercase()}"
            )

            Text(
                text = stringResource(R.string.notch_quick_actions_title).uppercase(),
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 10.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 0.7.sp
                ),
                color = DeskTextMuted
            )

            Column(verticalArrangement = Arrangement.spacedBy(space.itemGap)) {
                quickActions.chunked(2).forEach { pair ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(space.itemGap)
                    ) {
                        pair.forEach { action ->
                            val isFeatured = action == NotchControlAction.START_DICTATION
                            val isTriggered = lastQuickAction == action
                            val iconRes = notchActionLucideRes(action)
                            val subtitle = if (action == NotchControlAction.TOGGLE_SHELL_STYLE) {
                                notchStyle.replaceFirstChar { it.uppercase() }
                            } else {
                                null
                            }
                            NotchQuickActionTile(
                                label = stringResource(action.labelRes()),
                                subtitle = subtitle,
                                iconRes = iconRes,
                                featured = isFeatured || isTriggered,
                                enabled = enabled,
                                onClick = {
                                    if (enabled) {
                                        lastQuickAction = action
                                        onTriggerNotchControl(action, null)
                                    }
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .testTag("notch_action_${action.name}")
                            )
                        }
                    }
                }
            }

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)

            Text(
                text = stringResource(R.string.notch_views_section_title).uppercase(),
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 10.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 0.7.sp
                ),
                color = DeskTextMuted
            )

            val cols = if (space.isCompactHeight) 3 else 2
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("notch_views_grid"),
                verticalArrangement = Arrangement.spacedBy(space.itemGap)
            ) {
                NotchViewTarget.entries.chunked(cols).forEach { rowTargets ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(space.itemGap)
                    ) {
                        rowTargets.forEach { target ->
                            val isActive = lastSelectedView == target.wireId ||
                                (lastSelectedView == null && target == NotchViewTarget.HOME)
                            val iconRes = lucideDrawableForKey(target.iconKey)
                                ?: LucideR.drawable.lucide_ic_layout_grid
                            NotchViewChip(
                                label = stringResource(target.labelRes()),
                                iconRes = iconRes,
                                highlighted = isActive,
                                enabled = enabled,
                                onClick = {
                                    if (enabled) {
                                        lastSelectedView = target.wireId
                                        onTriggerNotchControl(NotchControlAction.OPEN_VIEW, target.wireId)
                                    }
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .testTag("notch_view_${target.wireId}")
                            )
                        }
                        repeat(cols - rowTargets.size) {
                            Spacer(modifier = Modifier.weight(1f))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ShelfQuickSendCard(
    onPushShelfItem: (String, String, String) -> Unit,
    pendingDraft: String? = null,
    onConsumePendingDraft: () -> Unit = {},
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val clipboardManager = LocalClipboardManager.current
    var shelfInput by remember { mutableStateOf("") }
    var clipboardHint by remember { mutableStateOf(false) }

    LaunchedEffect(pendingDraft) {
        if (!pendingDraft.isNullOrBlank()) {
            shelfInput = pendingDraft
            onConsumePendingDraft()
        }
    }
    LaunchedEffect(clipboardHint) {
        if (clipboardHint) {
            delay(2000L)
            clipboardHint = false
        }
    }

    DeskCard(modifier = modifier, cornerRadius = space.cardCornerRadius) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            CardHeaderRow(
                title = stringResource(R.string.share_to_shelf_label),
                titleColor = DeskTextPrimary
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
                        Text(
                            stringResource(R.string.agents_shelf_placeholder),
                            fontSize = 12.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    },
                    singleLine = true,
                    textStyle = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.5.sp),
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
                        disabledContainerColor = DeskSurfaceElevated,
                        disabledContentColor = DeskTextMuted
                    ),
                    modifier = Modifier
                        .size(40.dp)
                        .testTag("shelf_quick_send_btn")
                ) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.Send,
                        contentDescription = stringResource(R.string.cd_shelf_send),
                        modifier = Modifier.size(16.dp)
                    )
                }
            }

            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Surface(
                    onClick = {
                        val clip = clipboardManager.getText()?.text?.trim().orEmpty()
                        if (clip.isNotEmpty()) {
                            shelfInput = clip
                            clipboardHint = false
                        } else {
                            clipboardHint = true
                        }
                    },
                    color = OledActiveSoftTint,
                    border = BorderStroke(1.dp, Color(0xFFF6C9DA)),
                    shape = CircleShape,
                    modifier = Modifier.testTag("shelf_paste_clipboard_btn")
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Icon(
                            painter = painterResource(LucideR.drawable.lucide_ic_clipboard_paste),
                            contentDescription = null,
                            tint = OledActiveLimeInk,
                            modifier = Modifier.size(14.dp)
                        )
                        Text(
                            text = stringResource(R.string.shelf_paste_clipboard_btn),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = OledActiveLimeInk,
                            maxLines = 1
                        )
                    }
                }

                if (clipboardHint) {
                    Text(
                        text = stringResource(R.string.shelf_clipboard_empty),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 11.sp),
                        color = DeskTextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}

@Composable
private fun NotchQuickActionTile(
    label: String,
    subtitle: String?,
    iconRes: Int,
    featured: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val compactHeight = DeskSpace.isCompactHeight
    val bg = when {
        featured -> OledActiveSoftTint
        else -> DeskSurfaceElevated
    }
    val border = if (featured) Color(0xFFF6C9DA) else OledGlassBorder
    val iconBg = if (featured) OledActiveLime else Color.White
    val iconTint = if (featured) OledOnActiveLime else DeskTextPrimary
    val textColor = if (featured) OledActiveLimeInk else DeskTextPrimary

    Surface(
        onClick = onClick,
        enabled = enabled,
        color = bg,
        border = BorderStroke(1.dp, border),
        shape = RoundedCornerShape(14.dp),
        modifier = modifier.heightIn(min = if (compactHeight) 48.dp else 54.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(if (compactHeight) 28.dp else 32.dp)
                    .clip(CircleShape)
                    .background(iconBg),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    painter = painterResource(iconRes),
                    contentDescription = label,
                    tint = iconTint,
                    modifier = Modifier.size(15.dp)
                )
            }
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(
                    text = label,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.sp
                    ),
                    color = textColor,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                if (!subtitle.isNullOrBlank()) {
                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 9.5.sp
                        ),
                        color = DeskTextSecondary,
                        maxLines = 1
                    )
                }
            }
        }
    }
}

@Composable
private fun NotchViewChip(
    label: String,
    iconRes: Int,
    highlighted: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier
            .height(38.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(if (highlighted) OledActiveSoftTint else Color.White)
            .border(
                width = 1.dp,
                color = if (highlighted) Color(0xFFF6C9DA) else OledGlassBorder,
                shape = RoundedCornerShape(12.dp)
            )
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(7.dp)
    ) {
        Icon(
            painter = painterResource(iconRes),
            contentDescription = null,
            tint = if (highlighted) OledActiveLimeInk else DeskTextPrimary,
            modifier = Modifier.size(14.dp)
        )
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium.copy(
                fontSize = 11.5.sp,
                fontWeight = if (highlighted) FontWeight.SemiBold else FontWeight.Medium
            ),
            color = if (highlighted) OledActiveLimeInk else DeskTextPrimary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

private fun notchActionLucideRes(action: NotchControlAction): Int = when (action) {
    NotchControlAction.OPEN_VIEW -> LucideR.drawable.lucide_ic_house
    NotchControlAction.COLLAPSE -> LucideR.drawable.lucide_ic_minimize_2
    NotchControlAction.TOGGLE_SHELL_STYLE -> LucideR.drawable.lucide_ic_panel_top
    NotchControlAction.START_DICTATION -> LucideR.drawable.lucide_ic_mic
    NotchControlAction.TOGGLE_CLIPBOARD -> LucideR.drawable.lucide_ic_clipboard_list
}
