package com.luixiang.deskdeck.ui.modals

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.Hub
import androidx.compose.material.icons.rounded.Lan
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import com.composables.icons.lucide.R as LucideR
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledGlassBorder

internal val BRIDGE_PROTOCOL_SPEC_TEXT = """
Luixiang Desktop Notch Studio — Android Bridge v1.2
Default Port: 8765
Auth: Authorization: Bearer <token> (No ?token= or Origin header)

Transports:
• USB ADB Reverse: ws://127.0.0.1:8765/ws  (adb reverse tcp:8765 tcp:8765)
• Wi-Fi LAN (TLS 1.3 + SHA-256 Pin): wss://<LAN-IP>:8765/ws
• Pairing QR: {"v":"1.2","sessionId":"pair-1001","host":"192.168.1.42","port":8765,"service":"_luixiang._tcp.local","certSha256":"...","vaultSlot":"luixiang/deskdeck_bridge_token","expiresInSec":60}

v1.2 Capabilities (hello -> hello_ack):
• system_stats · media_lyrics · audio_mixer · notes_sync
• stay_awake_pomodoro · notch_controls · agents_mirror

WS Outbound Commands:
• agent_reply, note_upsert, stay_awake_set, pomodoro_control
• notch_control, shelf_push, phone_status, audio, media, action, system_brightness, obs, rule

REST Endpoints (Host Rust):
• GET /api/health
• GET /api/metrics
• POST /api/shelf/push
""".trimIndent()

@Composable
internal fun BridgeProtocolSpecCard() {
    val clipboard = LocalClipboardManager.current
    var showTechDetails by remember { mutableStateOf(false) }
    var copied by remember { mutableStateOf(false) }

    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SettingsSectionLabel(text = stringResource(R.string.protocol_spec_header))

        SettingsGroupedCard {
            InfoSummaryRow(
                drawableRes = LucideR.drawable.lucide_ic_layers,
                label = stringResource(R.string.info_protocol_label),
                value = "Bridge v1.2",
                badge = true
            )
            HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
            InfoSummaryRow(
                drawableRes = LucideR.drawable.lucide_ic_hash,
                label = stringResource(R.string.info_port_label),
                value = "8765",
                mono = true
            )
            HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
            InfoSummaryRow(
                drawableRes = LucideR.drawable.lucide_ic_cable,
                label = stringResource(R.string.info_transports_label),
                value = stringResource(R.string.info_transports_value)
            )
            HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
            InfoSummaryRow(
                drawableRes = LucideR.drawable.lucide_ic_shield_check,
                label = stringResource(R.string.info_security_label),
                value = stringResource(R.string.info_security_value),
                accentTint = AccentGreen
            )
        }

        SettingsGroupedCard {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(10.dp))
                    .clickable { showTechDetails = !showTechDetails }
                    .padding(vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = stringResource(
                            if (showTechDetails) R.string.info_hide_tech else R.string.info_show_tech
                        ),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary
                    )
                    Icon(
                        imageVector = if (showTechDetails) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                        contentDescription = null,
                        tint = DeskTextSecondary,
                        modifier = Modifier.size(18.dp)
                    )
                }

                Surface(
                    onClick = {
                        clipboard.setText(AnnotatedString(BRIDGE_PROTOCOL_SPEC_TEXT))
                        copied = true
                    },
                    shape = CircleShape,
                    color = DeskSurfaceElevated
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Icon(
                            imageVector = if (copied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
                            contentDescription = stringResource(R.string.cd_copy),
                            tint = if (copied) AccentGreen else DeskTextSecondary,
                            modifier = Modifier.size(13.dp)
                        )
                        Spacer(modifier = Modifier.width(5.dp))
                        Text(
                            text = stringResource(
                                if (copied) R.string.info_copied_feedback else R.string.info_copy_btn
                            ),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = if (copied) AccentGreen else DeskTextPrimary
                        )
                    }
                }
            }

            AnimatedVisibility(visible = showTechDetails) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(DeskSurfaceElevated)
                        .padding(12.dp)
                ) {
                    Text(
                        text = BRIDGE_PROTOCOL_SPEC_TEXT,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 10.5.sp,
                            lineHeight = 16.sp
                        ),
                        color = DeskTextPrimary
                    )
                }
            }
        }
    }
}

@Composable
private fun InfoSummaryRow(
    drawableRes: Int,
    label: String,
    value: String,
    mono: Boolean = false,
    badge: Boolean = false,
    accentTint: androidx.compose.ui.graphics.Color = DeskTextPrimary
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(CircleShape)
                .background(DeskSurfaceElevated),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                painter = painterResource(drawableRes),
                contentDescription = null,
                tint = accentTint,
                modifier = Modifier.size(16.dp)
            )
        }
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(1.dp)
        ) {
            Text(
                text = label,
                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                color = DeskTextSecondary
            )
            if (badge) {
                Surface(
                    shape = CircleShape,
                    color = DeskSurfaceElevated
                ) {
                    Text(
                        text = value,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                    )
                }
            } else {
                Text(
                    text = value,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontFamily = if (mono) JetBrainsMono else null,
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextPrimary
                )
            }
        }
    }
}
