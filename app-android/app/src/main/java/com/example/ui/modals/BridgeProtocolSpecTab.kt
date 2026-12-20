package com.example.ui.modals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.ui.theme.AccentCyan
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.JetBrainsMono

internal val BRIDGE_PROTOCOL_SPEC_TEXT = """
Luixiang Desktop Notch Studio — Android Bridge v1.2
Default Port: 8765
Auth: Authorization: Bearer <token> (No ?token= or Origin header)

Transports:
• USB ADB Reverse: ws://127.0.0.1:8765/ws  (adb reverse tcp:8765 tcp:8765)
• Wi-Fi LAN (TLS 1.3 + SHA-256 Pin): wss://<LAN-IP>:8765/ws
• Pairing QR: {"v":1,"mode":"lan","host":"...","port":8765,"certSha256":"...","sessionId":"...","expiresAtMs":...}

v1.2 Capabilities (hello -> hello_ack):
• system_stats · media_lyrics · audio_mixer · notes_sync
• stay_awake_pomodoro · notch_controls · agents_mirror

WS Outbound Commands:
• agent_reply, note_upsert, stay_awake_set, pomodoro_control
• notch_control, shelf_push, phone_status, audio, media, action, system_brightness, obs, rule

REST Endpoints (Host Rust):
• GET /api/health
• GET /api/metrics
• POST /api/pair
• POST /api/shelf/push
""".trimIndent()

@Composable
internal fun BridgeProtocolSpecCard() {
    val clipboard = LocalClipboardManager.current
    Surface(
        color = DeskSurfaceElevated,
        shape = RoundedCornerShape(14.dp),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = stringResource(R.string.protocol_spec_header),
                    style = MaterialTheme.typography.labelMedium,
                    color = AccentCyan
                )
                IconButton(onClick = { clipboard.setText(AnnotatedString(BRIDGE_PROTOCOL_SPEC_TEXT)) }) {
                    Icon(
                        Icons.Rounded.ContentCopy,
                        contentDescription = stringResource(R.string.cd_copy),
                        tint = DeskTextSecondary,
                        modifier = Modifier.size(18.dp)
                    )
                }
            }
            Spacer(modifier = Modifier.height(6.dp))
            Text(
                text = BRIDGE_PROTOCOL_SPEC_TEXT,
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontSize = 11.sp,
                    lineHeight = 17.sp
                ),
                color = DeskTextPrimary
            )
        }
    }
}
