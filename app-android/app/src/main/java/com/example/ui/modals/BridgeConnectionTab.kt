package com.example.ui.modals

import android.Manifest
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bluetooth
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.Lan
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Usb
import androidx.compose.material.icons.rounded.VerifiedUser
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.data.bridge.EndpointValidationResult
import com.example.data.bridge.hasBluetoothConnectPermission
import com.example.data.bridge.listBondedBluetoothDevices
import com.example.data.model.ConnectionMode
import com.example.data.model.ConnectionStatus
import com.example.ui.labelRes
import com.example.ui.localizedValidationReason
import com.example.ui.theme.AccentAmber
import com.example.ui.theme.AccentCoral
import com.example.ui.theme.AccentCyan
import com.example.ui.theme.AccentGreen
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskSurfacePill
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledActiveLimeInk
import com.example.ui.theme.OledCtaWhite
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledOnActiveLime
import com.example.ui.theme.OledOnCtaWhite
import com.example.viewmodel.BridgeSettingsUiState
import java.util.Locale

@Composable
internal fun BridgeConnectionTabContent(
    bridgeState: BridgeSettingsUiState,
    mode: ConnectionMode,
    onModeChange: (ConnectionMode) -> Unit,
    pcName: String,
    onPcNameChange: (String) -> Unit,
    portText: String,
    onPortTextChange: (String) -> Unit,
    host: String,
    onHostChange: (String) -> Unit,
    certSha256: String,
    onCertSha256Change: (String) -> Unit,
    btAddress: String = "",
    onBtAddressChange: (String) -> Unit = {},
    btDeviceName: String = "",
    onBtDeviceSelected: (name: String, address: String) -> Unit = { _, _ -> },
    token: String,
    onTokenChange: (String) -> Unit,
    autoReconnect: Boolean,
    onAutoReconnectChange: (Boolean) -> Unit,
    endpointCheck: EndpointValidationResult,
    onOpenQrTab: (Int) -> Unit,
    onTestHealth: () -> Unit,
    onSaveAndConnect: () -> Unit,
    onDisconnect: () -> Unit,
    onRetryReconnect: () -> Unit,
    itemGap: Dp,
    controlHeight: Dp
) {
    val clipboard = LocalClipboardManager.current
    val context = LocalContext.current
    var btRefreshTick by remember { mutableIntStateOf(0) }
    var hasBtPerm by remember(btRefreshTick) { mutableStateOf(hasBluetoothConnectPermission(context)) }
    val btPermissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        hasBtPerm = granted || hasBluetoothConnectPermission(context)
        btRefreshTick++
    }
    val bondedHosts = remember(mode, hasBtPerm, btRefreshTick) {
        if (mode == ConnectionMode.BLUETOOTH_RFCOMM && hasBtPerm) {
            listBondedBluetoothDevices(context)
        } else {
            emptyList()
        }
    }

    Column(
        modifier = Modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(itemGap)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            ConnectionMode.entries.forEach { option ->
                val selected = mode == option
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                        .clip(CircleShape)
                        .background(if (selected) OledActiveLime else DeskSurfaceElevated)
                        .clickable { onModeChange(option) }
                        .padding(horizontal = 10.dp)
                        .testTag("mode_${option.name}"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.Center
                ) {
                    Icon(
                        imageVector = when (option) {
                            ConnectionMode.USB_ADB -> Icons.Rounded.Usb
                            ConnectionMode.WIFI_LAN -> Icons.Rounded.Lan
                            ConnectionMode.BLUETOOTH_RFCOMM -> Icons.Rounded.Bluetooth
                        },
                        contentDescription = null,
                        tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        text = stringResource(option.labelRes()),
                        style = MaterialTheme.typography.labelMedium.copy(
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = if (selected) OledOnActiveLime else DeskTextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            DeskTextField(
                value = pcName,
                onValueChange = onPcNameChange,
                label = stringResource(R.string.bridge_pc_name_label),
                modifier = Modifier.weight(1f)
            )
            if (mode != ConnectionMode.BLUETOOTH_RFCOMM) {
                DeskTextField(
                    value = portText,
                    onValueChange = { onPortTextChange(it.filter { ch -> ch.isDigit() }) },
                    label = stringResource(R.string.bridge_port_label),
                    keyboardType = KeyboardType.Number,
                    modifier = Modifier.width(104.dp)
                )
            }
        }

        if (mode == ConnectionMode.BLUETOOTH_RFCOMM) {
            Surface(
                color = DeskSurfaceElevated,
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text(
                            text = stringResource(R.string.bridge_bt_paired_devices_title),
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                            color = DeskTextPrimary
                        )
                        IconButton(
                            onClick = { btRefreshTick++ },
                            modifier = Modifier.size(28.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Refresh,
                                contentDescription = stringResource(R.string.bridge_bt_refresh),
                                tint = DeskTextSecondary,
                                modifier = Modifier.size(16.dp)
                            )
                        }
                    }
                    Text(
                        text = stringResource(R.string.bridge_bt_no_firewall_hint),
                        style = MaterialTheme.typography.bodySmall,
                        color = AccentGreen
                    )
                    if (!hasBtPerm && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        FilledTonalButton(
                            onClick = { btPermissionLauncher.launch(Manifest.permission.BLUETOOTH_CONNECT) },
                            shape = CircleShape,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(controlHeight)
                                .testTag("grant_bt_permission_btn")
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Bluetooth,
                                contentDescription = null,
                                modifier = Modifier.size(16.dp)
                            )
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(stringResource(R.string.bridge_bt_grant_permission), fontSize = 12.sp)
                        }
                    } else if (bondedHosts.isEmpty()) {
                        Text(
                            text = stringResource(R.string.bridge_bt_no_paired_devices),
                            style = MaterialTheme.typography.bodySmall,
                            color = DeskTextSecondary
                        )
                    } else {
                        bondedHosts.take(6).forEach { dev ->
                            val isPicked = btAddress.equals(dev.address, ignoreCase = true)
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(if (isPicked) OledActiveLime.copy(alpha = 0.16f) else DeskSurfacePill)
                                    .clickable { onBtDeviceSelected(dev.name, dev.address) }
                                    .padding(horizontal = 10.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = dev.name,
                                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                        color = if (isPicked) OledActiveLimeInk else DeskTextPrimary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                    Text(
                                        text = dev.address,
                                        style = MaterialTheme.typography.labelSmall.copy(fontFamily = JetBrainsMono),
                                        color = DeskTextSecondary
                                    )
                                }
                                if (isPicked) {
                                    Icon(
                                        imageVector = Icons.Rounded.Check,
                                        contentDescription = null,
                                        tint = OledActiveLimeInk,
                                        modifier = Modifier.size(16.dp)
                                    )
                                }
                            }
                        }
                    }
                }
            }
            DeskTextField(
                value = btAddress,
                onValueChange = onBtAddressChange,
                label = stringResource(R.string.bridge_bt_mac_label),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_bt_mac_input")
            )
        }

        if (mode == ConnectionMode.WIFI_LAN) {
            DeskTextField(
                value = host,
                onValueChange = onHostChange,
                label = stringResource(R.string.bridge_host_label),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_host_input")
            )
            DeskTextField(
                value = certSha256,
                onValueChange = onCertSha256Change,
                label = stringResource(R.string.qr_fingerprint_label),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_cert_pin_input")
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                FilledTonalButton(
                    onClick = { onOpenQrTab(0) },
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = AccentCyan.copy(alpha = 0.14f),
                        contentColor = AccentCyan
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                        .testTag("scan_pairing_qr_btn")
                ) {
                    Icon(
                        imageVector = Icons.Rounded.QrCodeScanner,
                        contentDescription = stringResource(R.string.cd_scan_qr),
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.qr_scan_button),
                        fontSize = 11.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                FilledTonalButton(
                    onClick = { onOpenQrTab(1) },
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = DeskSurfacePill,
                        contentColor = DeskTextPrimary
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(controlHeight)
                        .testTag("paste_pairing_qr_btn")
                ) {
                    Icon(
                        imageVector = Icons.Rounded.ContentPaste,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        stringResource(R.string.qr_paste_button),
                        fontSize = 11.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        } else if (mode == ConnectionMode.USB_ADB) {
            val adbCmd = "adb reverse tcp:${portText.ifBlank { "8765" }} tcp:${portText.ifBlank { "8765" }}"
            Surface(
                color = DeskSurfaceElevated,
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = stringResource(R.string.bridge_usb_tunnel_label),
                            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                            color = DeskTextSecondary
                        )
                        Spacer(modifier = Modifier.height(2.dp))
                        Text(
                            text = adbCmd,
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 12.sp
                            ),
                            color = AccentCyan
                        )
                    }
                    IconButton(onClick = { clipboard.setText(AnnotatedString(adbCmd)) }) {
                        Icon(
                            Icons.Rounded.ContentCopy,
                            contentDescription = stringResource(R.string.cd_copy),
                            tint = DeskTextSecondary,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            }
        }

        DeskTextField(
            value = token,
            onValueChange = onTokenChange,
            label = stringResource(R.string.bridge_bearer_token_label),
            modifier = Modifier
                .fillMaxWidth()
                .testTag("bridge_token_input")
        )

        Surface(
            color = if (endpointCheck.isAllowed) {
                AccentGreen.copy(alpha = 0.12f)
            } else {
                AccentCoral.copy(alpha = 0.16f)
            },
            shape = RoundedCornerShape(12.dp),
            modifier = Modifier
                .fillMaxWidth()
                .testTag("bridge_security_banner")
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Icon(
                    imageVector = if (endpointCheck.isAllowed) {
                        Icons.Rounded.VerifiedUser
                    } else {
                        Icons.Rounded.WarningAmber
                    },
                    contentDescription = stringResource(R.string.cd_bridge_security_status),
                    tint = if (endpointCheck.isAllowed) AccentGreen else AccentCoral,
                    modifier = Modifier.size(18.dp)
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = endpointCheck.scopeLabel,
                        style = MaterialTheme.typography.labelMedium,
                        color = if (endpointCheck.isAllowed) AccentGreen else AccentCoral
                    )
                    Text(
                        text = localizedValidationReason(
                            androidx.compose.ui.platform.LocalContext.current,
                            endpointCheck.errorCode,
                            endpointCheck.reason
                        ),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary
                    )
                }
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(12.dp))
                .background(DeskSurfaceElevated)
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = stringResource(R.string.bridge_auto_reconnect_title),
                    style = MaterialTheme.typography.bodyLarge.copy(fontSize = 14.sp),
                    color = DeskTextPrimary
                )
                Text(
                    text = stringResource(R.string.bridge_auto_reconnect_subtitle),
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                    color = DeskTextSecondary
                )
            }
            Switch(
                checked = autoReconnect,
                onCheckedChange = onAutoReconnectChange,
                colors = SwitchDefaults.colors(
                    checkedTrackColor = OledActiveLime,
                    checkedThumbColor = OledOnActiveLime
                ),
                modifier = Modifier.testTag("auto_reconnect_switch")
            )
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            FilledTonalButton(
                onClick = onTestHealth,
                enabled = endpointCheck.isAllowed,
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = OledGlassControl,
                    contentColor = DeskTextPrimary
                ),
                modifier = Modifier
                    .weight(1f)
                    .height(controlHeight)
                    .testTag("test_bridge_btn")
            ) {
                if (bridgeState.isTestingHealth) {
                    CircularProgressIndicator(
                        color = OledActiveLimeInk,
                        strokeWidth = 2.dp,
                        modifier = Modifier.size(14.dp)
                    )
                } else {
                    Text(stringResource(R.string.bridge_test_ping_btn), color = DeskTextPrimary, fontSize = 12.sp)
                }
            }
            Button(
                onClick = onSaveAndConnect,
                enabled = endpointCheck.isAllowed,
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = OledCtaWhite,
                    contentColor = OledOnCtaWhite
                ),
                modifier = Modifier
                    .weight(1.25f)
                    .height(controlHeight)
                    .testTag("connect_pc_btn")
            ) {
                Text(stringResource(R.string.bridge_save_connect_btn), fontWeight = FontWeight.SemiBold, fontSize = 12.sp)
            }
        }

        if (bridgeState.connectionStatus == ConnectionStatus.CONNECTED ||
            bridgeState.connectionStatus == ConnectionStatus.CONNECTING ||
            bridgeState.connectionStatus == ConnectionStatus.ERROR
        ) {
            FilledTonalButton(
                onClick = onDisconnect,
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = AccentCoral.copy(alpha = 0.14f),
                    contentColor = AccentCoral
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .height(controlHeight)
            ) {
                Text(stringResource(R.string.bridge_switch_preview_btn), color = AccentCoral, fontSize = 12.sp)
            }
        }

        bridgeState.healthTestResult?.let { res ->
            Surface(
                color = if (res.reachable) AccentGreen.copy(alpha = 0.14f) else AccentCoral.copy(alpha = 0.14f),
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Text(
                    text = res.message,
                    style = MaterialTheme.typography.bodyMedium,
                    color = DeskTextPrimary,
                    modifier = Modifier.padding(12.dp)
                )
            }
        }

        if (bridgeState.reconnectState.isReconnecting) {
            Surface(
                color = AccentAmber.copy(alpha = 0.14f),
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_reconnecting_card")
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Text(
                            text = stringResource(R.string.bridge_auto_reconnect_attempt, bridgeState.reconnectState.attempt),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 11.sp
                            ),
                            color = AccentAmber
                        )
                        Text(
                            text = stringResource(
                                R.string.bridge_backoff_status,
                                String.format(Locale.US, "%.1f", bridgeState.reconnectState.nextDelayMs / 1000.0),
                                bridgeState.reconnectState.lastFailureReason ?: ""
                            ),
                            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                            color = DeskTextPrimary
                        )
                    }
                    Spacer(modifier = Modifier.width(8.dp))
                    FilledTonalButton(
                        onClick = onRetryReconnect,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                        colors = ButtonDefaults.filledTonalButtonColors(
                            containerColor = AccentAmber.copy(alpha = 0.22f),
                            contentColor = DeskTextPrimary
                        ),
                        modifier = Modifier
                            .height(32.dp)
                            .testTag("bridge_retry_now_btn")
                    ) {
                        Text(stringResource(R.string.control_deck_retry_now), fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
        }

        bridgeState.lastCommandAck?.let { ack ->
            Surface(
                color = if (ack.ok) AccentCyan.copy(alpha = 0.12f) else AccentCoral.copy(alpha = 0.14f),
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_last_ack_card")
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    Text(
                        text = stringResource(
                            R.string.bridge_last_ack_status,
                            ack.commandType.uppercase(),
                            if (ack.ok) stringResource(R.string.bridge_ack_ok) else stringResource(R.string.bridge_ack_fail)
                        ),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 11.sp
                        ),
                        color = if (ack.ok) AccentCyan else AccentCoral
                    )
                    Text(
                        text = "${ack.message} · id=${ack.requestId}",
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                        color = DeskTextPrimary
                    )
                }
            }
        }
    }
}
