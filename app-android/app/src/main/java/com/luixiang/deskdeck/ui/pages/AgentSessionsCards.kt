package com.luixiang.deskdeck.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.RadioButtonUnchecked
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.SessionState
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.CircularRingGauge
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentOrange
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.AccentTerracotta
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk

@Composable
fun SessionsListCard(
    sessions: List<AgentSession>,
    summary: String,
    onSessionClick: (AgentSession) -> Unit,
    modifier: Modifier = Modifier,
    scrollable: Boolean = true
) {
    val space = DeskSpace
    DeskCard(modifier = modifier.testTag("agents_sessions_card")) {
        Column(
            modifier = (if (scrollable) Modifier.fillMaxSize() else Modifier.fillMaxWidth())
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            CardHeaderRow(stringResource(R.string.ops_sessions_label), AccentOrange, summary)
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
                if (sessions.isEmpty()) {
                    Text(
                        text = stringResource(R.string.agents_sessions_empty),
                        style = MaterialTheme.typography.bodyMedium,
                        color = DeskTextMuted,
                        modifier = Modifier.padding(vertical = 8.dp)
                    )
                }
                sessions.forEach { session ->
                    val isWaiting = session.state == SessionState.WAITING
                    val dotColor = when (session.state) {
                        SessionState.WAITING -> AccentCoral
                        SessionState.WORKING -> AccentAmber
                        SessionState.IDLE -> DeskTextMuted
                    }
                    val rowBg = if (isWaiting) AccentCoral.copy(alpha = 0.16f) else DeskSurfaceElevated

                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(rowBg)
                            .clickable { onSessionClick(session) }
                            .padding(horizontal = 12.dp, vertical = 11.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .clip(CircleShape)
                                .background(dotColor)
                        )
                        Icon(
                            imageVector = if (session.providerIcon == "spark")
                                Icons.Rounded.AutoAwesome else Icons.Rounded.RadioButtonUnchecked,
                            contentDescription = null,
                            tint = if (session.providerIcon == "spark") AccentOrange else DeskTextSecondary,
                            modifier = Modifier.size(14.dp)
                        )
                        Text(
                            text = session.name,
                            style = MaterialTheme.typography.bodyLarge.copy(
                                fontWeight = if (session.state != SessionState.IDLE) FontWeight.SemiBold else FontWeight.Normal,
                                fontSize = 13.sp
                            ),
                            color = if (session.state == SessionState.IDLE) DeskTextSecondary else DeskTextPrimary,
                            modifier = Modifier.weight(1f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Text(
                            text = session.elapsedText,
                            style = MaterialTheme.typography.labelSmall,
                            color = when (session.state) {
                                SessionState.WAITING -> AccentRedSoft
                                SessionState.WORKING -> AccentAmber
                                SessionState.IDLE -> DeskTextMuted
                            }
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun QuotaRingCard(
    percent: Int,
    label: String,
    resetText: String,
    modifier: Modifier = Modifier,
    hostCpuPercent: Int = 0,
    hostRamUsedGb: Float = 0f,
    hostRamTotalGb: Float = 0f,
    connectionBadge: String = "",
    isConnected: Boolean = false
) {
    val space = DeskSpace
    DeskCard(modifier = modifier.testTag("agents_quota_card")) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceEvenly
        ) {
            val hasQuota = label.isNotBlank()
            val ringPercent = if (hasQuota) percent.coerceIn(0, 100) else hostCpuPercent.coerceIn(0, 100)
            val ringColor = if (hasQuota) AccentTerracotta else OledActiveLimeInk
            CircularRingGauge(
                progress = ringPercent / 100f,
                color = ringColor,
                strokeWidth = 8.dp,
                modifier = Modifier.size(86.dp)
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        text = "$ringPercent%",
                        style = MaterialTheme.typography.titleLarge.copy(fontSize = 19.sp),
                        color = DeskTextPrimary
                    )
                    if (!hasQuota) {
                        Text(
                            text = "CPU",
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.sp),
                            color = DeskTextMuted
                        )
                    }
                }
            }
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                val primaryText = if (hasQuota) {
                    label
                } else {
                    val ramText = if (hostRamTotalGb > 0f) {
                        String.format(java.util.Locale.US, "RAM %.1f / %.0f GB", hostRamUsedGb, hostRamTotalGb)
                    } else {
                        stringResource(R.string.agents_quota_unavailable)
                    }
                    ramText
                }
                val secondaryText = if (hasQuota) {
                    resetText
                } else if (connectionBadge.isNotBlank()) {
                    if (isConnected) "$connectionBadge · LIVE" else "$connectionBadge · PREVIEW"
                } else {
                    ""
                }
                Text(
                    text = primaryText,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.sp
                    ),
                    color = if (hasQuota) AccentTerracotta else OledActiveLimeInk,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                if (secondaryText.isNotBlank()) {
                    Text(
                        text = secondaryText,
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 10.sp),
                        color = DeskTextMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}
