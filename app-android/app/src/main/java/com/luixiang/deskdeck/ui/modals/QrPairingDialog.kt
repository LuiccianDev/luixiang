package com.luixiang.deskdeck.ui.modals

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.mlkit.vision.MlKitAnalyzer
import androidx.camera.view.CameraController
import androidx.camera.view.LifecycleCameraController
import androidx.camera.view.PreviewView
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.bridge.QrPairingParser
import com.luixiang.deskdeck.data.bridge.QrParseResult
import com.luixiang.deskdeck.data.model.PairingQrPayload
import com.luixiang.deskdeck.ui.localizedValidationReason
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.DeskOnAccent
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.google.mlkit.vision.barcode.BarcodeScannerOptions
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.barcode.common.Barcode
import java.util.concurrent.atomic.AtomicBoolean

@Composable
fun QrPairingDialog(
    initialTab: Int = 0,
    onDismiss: () -> Unit,
    onParsed: (PairingQrPayload) -> Unit
) {
    val context = LocalContext.current
    var selectedTab by remember(initialTab) { mutableIntStateOf(initialTab.coerceIn(0, 1)) }
    var jsonInput by remember { mutableStateOf("") }
    var errorMessage by remember { mutableStateOf<String?>(null) }
    var hasCameraPermission by remember {
        mutableStateOf(
            ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) ==
                PackageManager.PERMISSION_GRANTED
        )
    }

    val permissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        hasCameraPermission = granted
        if (!granted) {
            errorMessage = context.getString(R.string.qr_camera_denied_fallback)
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        com.luixiang.deskdeck.ui.theme.ProvideAppLocale {
        Surface(
            color = DeskSurface,
            shape = RoundedCornerShape(24.dp),
            modifier = Modifier
                .fillMaxWidth(0.92f)
                .widthIn(max = 540.dp)
                .testTag("qr_pairing_dialog")
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = stringResource(R.string.qr_scanner_title),
                        style = MaterialTheme.typography.titleLarge,
                        color = DeskTextPrimary
                    )
                    IconButton(onClick = onDismiss, modifier = Modifier.testTag("qr_close_btn")) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = stringResource(R.string.cd_close),
                            tint = DeskTextSecondary
                        )
                    }
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(DeskSurfaceElevated)
                        .padding(4.dp),
                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    listOf(
                        Pair(Icons.Rounded.QrCodeScanner, stringResource(R.string.qr_tab_scan)),
                        Pair(Icons.Rounded.ContentPaste, stringResource(R.string.qr_tab_paste))
                    ).forEachIndexed { idx, (icon, label) ->
                        val active = selectedTab == idx
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (active) AccentCyan.copy(alpha = 0.16f) else Color.Transparent)
                                .clickable {
                                    selectedTab = idx
                                    errorMessage = null
                                }
                                .padding(vertical = 10.dp)
                                .testTag("qr_tab_$idx"),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.Center
                        ) {
                            Icon(
                                imageVector = icon,
                                contentDescription = null,
                                tint = if (active) AccentCyan else DeskTextSecondary,
                                modifier = Modifier.size(17.dp)
                            )
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelLarge.copy(fontSize = 12.sp),
                                color = if (active) AccentCyan else DeskTextSecondary
                            )
                        }
                    }
                }

                errorMessage?.let { msg ->
                    Surface(
                        color = AccentCoral.copy(alpha = 0.14f),
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("qr_error_banner")
                    ) {
                        Row(
                            modifier = Modifier.padding(10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.WarningAmber,
                                contentDescription = null,
                                tint = AccentCoral,
                                modifier = Modifier.size(18.dp)
                            )
                            Text(
                                text = msg,
                                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp),
                                color = DeskTextPrimary
                            )
                        }
                    }
                }

                if (selectedTab == 0) {
                    if (!hasCameraPermission) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(16.dp))
                                .background(DeskSurfaceElevated)
                                .padding(18.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(10.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.QrCodeScanner,
                                contentDescription = null,
                                tint = AccentCyan,
                                modifier = Modifier.size(34.dp)
                            )
                            Text(
                                text = stringResource(R.string.qr_camera_permission_rationale),
                                style = MaterialTheme.typography.bodyMedium,
                                color = DeskTextSecondary
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                FilledTonalButton(
                                    onClick = { selectedTab = 1 },
                                    shape = CircleShape,
                                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                                    colors = ButtonDefaults.filledTonalButtonColors(
                                        containerColor = OledGlassControl,
                                        contentColor = DeskTextPrimary
                                    ),
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(38.dp)
                                ) {
                                    Text(stringResource(R.string.qr_tab_paste), fontSize = 12.5.sp)
                                }
                                Button(
                                    onClick = { permissionLauncher.launch(Manifest.permission.CAMERA) },
                                    shape = CircleShape,
                                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                                    colors = ButtonDefaults.buttonColors(
                                        containerColor = OledCtaWhite,
                                        contentColor = OledOnCtaWhite
                                    ),
                                    modifier = Modifier
                                        .weight(1.2f)
                                        .height(38.dp)
                                        .testTag("qr_grant_camera_btn")
                                ) {
                                    Text(
                                        stringResource(R.string.qr_grant_camera_btn),
                                        fontWeight = FontWeight.SemiBold,
                                        fontSize = 12.5.sp
                                    )
                                }
                            }
                        }
                    } else {
                        CameraQrPreviewBox(
                            onBarcodeRawValue = { raw ->
                                when (val result = QrPairingParser.parse(raw)) {
                                    is QrParseResult.Success -> {
                                        onParsed(result.payload)
                                    }
                                    is QrParseResult.Failure -> {
                                        errorMessage = localizedValidationReason(context, result.errorCode, result.reason)
                                    }
                                }
                            }
                        )
                    }
                } else {
                    TextField(
                        value = jsonInput,
                        onValueChange = { jsonInput = it },
                        label = { Text(stringResource(R.string.qr_json_payload_label)) },
                        placeholder = {
                            Text(
                                """{"v":"1.2","sessionId":"pair-1001","host":"192.168.1.42","port":8765,"certSha256":"..."}""",
                                fontFamily = JetBrainsMono,
                                fontSize = 11.sp
                            )
                        },
                        minLines = 4,
                        maxLines = 7,
                        shape = RoundedCornerShape(14.dp),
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
                            .testTag("qr_json_input")
                    )
                    Button(
                        onClick = {
                            when (val result = QrPairingParser.parse(jsonInput)) {
                                is QrParseResult.Success -> onParsed(result.payload)
                                is QrParseResult.Failure -> errorMessage = localizedValidationReason(context, result.errorCode, result.reason)
                            }
                        },
                        enabled = jsonInput.isNotBlank(),
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = OledCtaWhite,
                            contentColor = OledOnCtaWhite
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(38.dp)
                            .testTag("qr_json_apply_btn")
                    ) {
                        Text(
                            stringResource(R.string.qr_apply_pin_btn),
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 12.5.sp
                        )
                    }
                }
            }
        }
        }
    }
}

@Composable
private fun CameraQrPreviewBox(
    onBarcodeRawValue: (String) -> Unit
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val handledOnce = remember { AtomicBoolean(false) }

    val scanner = remember {
        BarcodeScanning.getClient(
            BarcodeScannerOptions.Builder()
                .setBarcodeFormats(Barcode.FORMAT_QR_CODE)
                .build()
        )
    }
    val cameraController = remember {
        LifecycleCameraController(context).apply {
            cameraSelector = CameraSelector.DEFAULT_BACK_CAMERA
            setEnabledUseCases(CameraController.IMAGE_ANALYSIS)
        }
    }

    DisposableEffect(lifecycleOwner, cameraController, scanner) {
        val executor = ContextCompat.getMainExecutor(context)
        cameraController.setImageAnalysisAnalyzer(
            executor,
            MlKitAnalyzer(
                listOf(scanner),
                ImageAnalysis.COORDINATE_SYSTEM_VIEW_REFERENCED,
                executor
            ) { result ->
                if (handledOnce.get()) return@MlKitAnalyzer
                val barcodes = result?.getValue(scanner).orEmpty()
                val raw = barcodes.firstNotNullOfOrNull { it.rawValue?.takeIf(String::isNotBlank) }
                if (raw != null && handledOnce.compareAndSet(false, true)) {
                    onBarcodeRawValue(raw)
                    // Allow subsequent scans if validation failed
                    handledOnce.set(false)
                }
            }
        )
        runCatching { cameraController.bindToLifecycle(lifecycleOwner) }
        onDispose {
            runCatching { cameraController.clearImageAnalysisAnalyzer() }
            runCatching { cameraController.unbind() }
            runCatching { scanner.close() }
        }
    }

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(260.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(DeskSurfacePill)
            .testTag("qr_camera_preview")
    ) {
        AndroidView(
            factory = { ctx ->
                PreviewView(ctx).apply {
                    controller = cameraController
                }
            },
            modifier = Modifier.matchParentSize()
        )
        Surface(
            color = DeskSurface.copy(alpha = 0.78f),
            shape = RoundedCornerShape(10.dp),
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(10.dp)
        ) {
            Text(
                text = stringResource(R.string.qr_camera_instruction),
                style = MaterialTheme.typography.labelSmall,
                color = DeskTextPrimary,
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp)
            )
        }
    }
}
