package com.luixiang.deskdeck.ui.modals

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AddPhotoAlternate
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.storage.CustomIconStorage
import com.luixiang.deskdeck.data.storage.CustomImageValidationResult
import com.luixiang.deskdeck.ui.components.DynamicControlCardIcon
import com.luixiang.deskdeck.ui.components.MaterialIconCatalog
import com.luixiang.deskdeck.ui.components.MaterialIconCategory
import com.luixiang.deskdeck.ui.components.macroAccentStyle
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.localizedValidationReason
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.DeskOnAccent
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import kotlinx.coroutines.launch
import java.util.UUID

private enum class IconPickerTab {
    MATERIAL,
    CUSTOM_IMAGE
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MacroEditorDialog(
    initialMacro: MacroButton?,
    onDismiss: () -> Unit,
    onSave: (MacroButton) -> Unit,
    onDelete: ((String) -> Unit)?
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    var label by remember(initialMacro) { mutableStateOf(initialMacro?.label ?: "New Action") }
    var payload by remember(initialMacro) { mutableStateOf(initialMacro?.payload ?: "CTRL+SHIFT+M") }
    var actionType by remember(initialMacro) { mutableStateOf(initialMacro?.actionType ?: MacroActionType.HOTKEY) }
    var iconKey by remember(initialMacro) { mutableStateOf(initialMacro?.iconKey ?: "bolt") }
    var accent by remember(initialMacro) { mutableStateOf(initialMacro?.accent ?: MacroAccent.TEAL) }

    var customImageUri by remember(initialMacro) { mutableStateOf(initialMacro?.customImageUri) }
    var imageUrlInput by remember(initialMacro) {
        val initial = initialMacro?.customImageUri.orEmpty()
        mutableStateOf(if (initial.startsWith(CustomIconStorage.LOCAL_ICON_PREFIX)) "" else initial)
    }
    var pickerTab by remember(initialMacro) {
        mutableStateOf(
            if (!initialMacro?.customImageUri.isNullOrBlank()) IconPickerTab.CUSTOM_IMAGE
            else IconPickerTab.MATERIAL
        )
    }
    var iconSearchQuery by remember { mutableStateOf("") }
    var selectedIconCategory by remember { mutableStateOf(MaterialIconCategory.ALL) }
    var imageImportError by remember { mutableStateOf<String?>(null) }

    val urlValidation = remember(imageUrlInput) {
        if (imageUrlInput.isBlank()) null
        else CustomIconStorage.validateCustomImageSource(imageUrlInput)
    }

    val effectiveCustomImage = remember(customImageUri) {
        val check = CustomIconStorage.validateCustomImageSource(customImageUri)
        if (check is CustomImageValidationResult.Valid) check.normalizedValue else null
    }

    val filteredIcons = remember(iconSearchQuery, selectedIconCategory, context) {
        MaterialIconCatalog.filter(
            query = iconSearchQuery,
            category = selectedIconCategory,
            localizedLabelProvider = { entry -> context.getString(entry.labelRes()) }
        )
    }

    // Zero-permission Android Photo Picker (Google Play compliant)
    val photoPickerLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.PickVisualMedia()
    ) { pickedUri ->
        if (pickedUri != null) {
            scope.launch {
                val result = CustomIconStorage.importPickedImage(context, pickedUri)
                result.onSuccess { localRef ->
                    customImageUri = localRef
                    imageUrlInput = ""
                    imageImportError = null
                    pickerTab = IconPickerTab.CUSTOM_IMAGE
                }.onFailure { err ->
                    imageImportError = err.localizedMessage ?: context.getString(R.string.macro_editor_import_error)
                }
            }
        }
    }

    val previewAccentStyle = macroAccentStyle(accent)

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
                .widthIn(max = 560.dp)
                .testTag("macro_editor_dialog")
        ) {
            Column(
                modifier = Modifier
                    .padding(20.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = if (initialMacro == null) stringResource(R.string.macro_editor_create_title) else stringResource(R.string.macro_editor_edit_title),
                        style = MaterialTheme.typography.titleLarge,
                        color = DeskTextPrimary
                    )
                    IconButton(onClick = onDismiss) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = stringResource(R.string.cd_close),
                            tint = DeskTextSecondary
                        )
                    }
                }

                TextField(
                    value = label,
                    onValueChange = { label = it },
                    label = { Text(stringResource(R.string.macro_editor_label_field)) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = editorFieldColors(),
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("macro_label_input")
                )

                Text(stringResource(R.string.macro_editor_action_type), style = MaterialTheme.typography.labelLarge, color = DeskTextSecondary)
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MacroActionType.entries.forEach { type ->
                        val selected = actionType == type
                        Surface(
                            onClick = { actionType = type },
                            color = if (selected) AccentCyan.copy(alpha = 0.16f) else DeskSurfaceElevated,
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(
                                text = stringResource(type.labelRes()),
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    fontSize = 12.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal
                                ),
                                color = if (selected) AccentCyan else DeskTextSecondary,
                                modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp)
                            )
                        }
                    }
                }

                TextField(
                    value = payload,
                    onValueChange = { payload = it },
                    label = { Text(stringResource(R.string.macro_editor_payload_field)) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = editorFieldColors(),
                    modifier = Modifier.fillMaxWidth()
                )

                // --- Dynamic Icon & Custom Image Assignment Section ---
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            text = stringResource(R.string.icon_picker_section_title),
                            style = MaterialTheme.typography.labelLarge,
                            color = DeskTextSecondary
                        )
                        Text(
                            text = stringResource(R.string.icon_picker_preview_label),
                            style = MaterialTheme.typography.bodySmall.copy(fontSize = 11.sp),
                            color = DeskTextMuted
                        )
                    }
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        if (effectiveCustomImage != null) {
                            TextButton(
                                onClick = {
                                    customImageUri = null
                                    imageUrlInput = ""
                                    imageImportError = null
                                },
                                modifier = Modifier.testTag("icon_clear_custom_btn")
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.DeleteOutline,
                                    contentDescription = null,
                                    tint = AccentCoral,
                                    modifier = Modifier.size(16.dp)
                                )
                                Spacer(modifier = Modifier.width(4.dp))
                                Text(
                                    text = stringResource(R.string.icon_picker_clear_image),
                                    color = AccentCoral,
                                    fontSize = 12.sp
                                )
                            }
                        }
                        Box(modifier = Modifier.testTag("icon_live_preview")) {
                            DynamicControlCardIcon(
                                iconKey = iconKey,
                                customImageUri = effectiveCustomImage,
                                iconTint = previewAccentStyle.iconColor,
                                badgeContainerColor = previewAccentStyle.iconBadgeColor,
                                contentDescription = label,
                                badgeSize = 44.dp,
                                iconSize = 22.dp
                            )
                        }
                    }
                }

                // Segmented switcher: Material Icon vs Custom Image
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(DeskSurfaceElevated)
                        .padding(4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    IconPickerTabPill(
                        label = stringResource(R.string.icon_picker_tab_material),
                        selected = pickerTab == IconPickerTab.MATERIAL,
                        onClick = { pickerTab = IconPickerTab.MATERIAL },
                        modifier = Modifier
                            .weight(1f)
                            .testTag("icon_mode_material")
                    )
                    IconPickerTabPill(
                        label = stringResource(R.string.icon_picker_tab_custom),
                        selected = pickerTab == IconPickerTab.CUSTOM_IMAGE,
                        onClick = { pickerTab = IconPickerTab.CUSTOM_IMAGE },
                        modifier = Modifier
                            .weight(1f)
                            .testTag("icon_mode_custom")
                    )
                }

                if (pickerTab == IconPickerTab.MATERIAL) {
                    TextField(
                        value = iconSearchQuery,
                        onValueChange = { iconSearchQuery = it },
                        placeholder = {
                            Text(
                                text = stringResource(R.string.icon_picker_search_hint),
                                color = DeskTextMuted,
                                fontSize = 13.sp
                            )
                        },
                        leadingIcon = {
                            Icon(
                                imageVector = Icons.Rounded.Search,
                                contentDescription = null,
                                tint = DeskTextSecondary,
                                modifier = Modifier.size(18.dp)
                            )
                        },
                        trailingIcon = {
                            if (iconSearchQuery.isNotEmpty()) {
                                IconButton(
                                    onClick = { iconSearchQuery = "" },
                                    modifier = Modifier.testTag("icon_search_clear_btn")
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Close,
                                        contentDescription = stringResource(R.string.cd_clear_search),
                                        tint = DeskTextSecondary,
                                        modifier = Modifier.size(16.dp)
                                    )
                                }
                            }
                        },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        colors = editorFieldColors(),
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("icon_search_input")
                    )

                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        val categories = listOf(
                            MaterialIconCategory.ALL to stringResource(R.string.icon_picker_category_all),
                            MaterialIconCategory.APPS_DEV to stringResource(R.string.icon_picker_category_apps),
                            MaterialIconCategory.AUDIO_MEDIA to stringResource(R.string.icon_picker_category_media),
                            MaterialIconCategory.SYSTEM_POWER to stringResource(R.string.icon_picker_category_system),
                            MaterialIconCategory.STUDIO_COMMS to stringResource(R.string.icon_picker_category_studio),
                            MaterialIconCategory.PRODUCTIVITY to stringResource(R.string.icon_picker_category_productivity)
                        )
                        categories.forEach { (category, catLabel) ->
                            val selected = selectedIconCategory == category
                            Surface(
                                onClick = { selectedIconCategory = category },
                                shape = RoundedCornerShape(10.dp),
                                color = if (selected) AccentCyan.copy(alpha = 0.16f) else DeskSurfaceElevated,
                                modifier = Modifier.testTag("icon_cat_${category.name}")
                            ) {
                                Text(
                                    text = catLabel,
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                    ),
                                    color = if (selected) AccentCyan else DeskTextSecondary,
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp)
                                )
                            }
                        }
                    }

                    if (filteredIcons.isEmpty()) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(14.dp))
                                .background(DeskSurfaceElevated)
                                .padding(16.dp)
                                .testTag("icon_search_empty"),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Text(
                                text = stringResource(R.string.icon_picker_empty_search),
                                style = MaterialTheme.typography.bodySmall,
                                color = DeskTextSecondary
                            )
                            TextButton(
                                onClick = {
                                    iconSearchQuery = ""
                                    selectedIconCategory = MaterialIconCategory.ALL
                                }
                            ) {
                                Text(
                                    text = stringResource(R.string.icon_picker_clear_search),
                                    color = AccentCyan
                                )
                            }
                        }
                    } else {
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            filteredIcons.forEach { entry ->
                                val selected = iconKey == entry.key && effectiveCustomImage == null
                                Box(
                                    modifier = Modifier
                                        .size(48.dp)
                                        .clip(RoundedCornerShape(12.dp))
                                        .background(
                                            if (selected) AccentCyan.copy(alpha = 0.18f)
                                            else DeskSurfaceElevated
                                        )
                                        .clickable {
                                            iconKey = entry.key
                                            customImageUri = null
                                            imageUrlInput = ""
                                            imageImportError = null
                                        }
                                        .testTag("icon_option_${entry.key}"),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Icon(
                                        imageVector = entry.icon,
                                        contentDescription = stringResource(entry.labelRes()),
                                        tint = if (selected) AccentCyan else DeskTextPrimary,
                                        modifier = Modifier.size(20.dp)
                                    )
                                }
                            }
                        }
                    }
                } else {
                    // Custom Image Tab: Android Photo Picker + Validated Image URL
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(16.dp))
                            .background(DeskSurfaceElevated)
                            .padding(14.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        FilledTonalButton(
                            onClick = {
                                photoPickerLauncher.launch(
                                    PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)
                                )
                            },
                            shape = RoundedCornerShape(12.dp),
                            colors = ButtonDefaults.filledTonalButtonColors(
                                containerColor = AccentCyan.copy(alpha = 0.16f),
                                contentColor = AccentCyan
                            ),
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 48.dp)
                                .testTag("icon_pick_gallery_btn")
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.AddPhotoAlternate,
                                contentDescription = stringResource(R.string.cd_pick_custom_image),
                                modifier = Modifier.size(18.dp)
                            )
                            Spacer(modifier = Modifier.width(8.dp))
                            Text(
                                text = stringResource(R.string.icon_picker_choose_gallery),
                                fontWeight = FontWeight.SemiBold
                            )
                        }

                        Text(
                            text = stringResource(R.string.icon_picker_gallery_hint),
                            style = MaterialTheme.typography.bodySmall.copy(fontSize = 11.sp),
                            color = DeskTextMuted
                        )

                        if (customImageUri?.startsWith(CustomIconStorage.LOCAL_ICON_PREFIX) == true) {
                            Text(
                                text = stringResource(R.string.icon_picker_local_saved),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontFamily = JetBrainsMono,
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = AccentGreen,
                                modifier = Modifier.testTag("icon_local_saved_badge")
                            )
                        }

                        TextField(
                            value = imageUrlInput,
                            onValueChange = { next ->
                                imageUrlInput = next
                                imageImportError = null
                                val trimmed = next.trim()
                                customImageUri = if (trimmed.isEmpty()) {
                                    null
                                } else {
                                    when (val res = CustomIconStorage.validateCustomImageSource(trimmed)) {
                                        is CustomImageValidationResult.Valid -> res.normalizedValue
                                        is CustomImageValidationResult.Invalid -> null
                                    }
                                }
                            },
                            label = { Text(stringResource(R.string.icon_picker_url_label)) },
                            placeholder = {
                                Text(
                                    text = stringResource(R.string.icon_picker_url_placeholder),
                                    color = DeskTextMuted,
                                    fontSize = 12.sp
                                )
                            },
                            singleLine = true,
                            shape = RoundedCornerShape(12.dp),
                            colors = TextFieldDefaults.colors(
                                focusedContainerColor = DeskSurface,
                                unfocusedContainerColor = DeskSurface,
                                focusedIndicatorColor = Color.Transparent,
                                unfocusedIndicatorColor = Color.Transparent,
                                focusedTextColor = DeskTextPrimary,
                                unfocusedTextColor = DeskTextPrimary,
                                focusedLabelColor = AccentCyan,
                                unfocusedLabelColor = DeskTextSecondary
                            ),
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("icon_url_input")
                        )

                        val validationError = imageImportError
                            ?: (urlValidation as? CustomImageValidationResult.Invalid)?.let { inv ->
                                localizedValidationReason(context, inv.errorCode, inv.reason)
                            }

                        if (validationError != null) {
                            Text(
                                text = validationError,
                                style = MaterialTheme.typography.bodySmall.copy(fontSize = 11.sp),
                                color = AccentCoral,
                                modifier = Modifier.testTag("icon_url_error")
                            )
                        } else if (urlValidation is CustomImageValidationResult.Valid) {
                            Text(
                                text = stringResource(R.string.macro_editor_valid_url_fallback, iconKey),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontFamily = JetBrainsMono,
                                    fontSize = 11.sp
                                ),
                                color = AccentGreen,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.testTag("icon_url_valid_badge")
                            )
                        }
                    }
                }

                Text(stringResource(R.string.macro_editor_accent_color), style = MaterialTheme.typography.labelLarge, color = DeskTextSecondary)
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MacroAccent.entries.forEach { colorOption ->
                        val style = macroAccentStyle(colorOption)
                        val selected = accent == colorOption
                        Box(
                            modifier = Modifier
                                .size(36.dp)
                                .clip(CircleShape)
                                .background(if (selected) style.iconColor.copy(alpha = 0.28f) else DeskSurfaceElevated)
                                .clickable { accent = colorOption },
                            contentAlignment = Alignment.Center
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(if (selected) 15.dp else 10.dp)
                                    .clip(CircleShape)
                                    .background(style.iconColor)
                            )
                        }
                    }
                }

                Spacer(modifier = Modifier.height(4.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    if (initialMacro != null && onDelete != null) {
                        FilledTonalButton(
                            onClick = {
                                onDelete(initialMacro.id)
                                onDismiss()
                            },
                            shape = CircleShape,
                            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                            colors = ButtonDefaults.filledTonalButtonColors(
                                containerColor = AccentCoral.copy(alpha = 0.16f),
                                contentColor = AccentCoral
                            ),
                            modifier = Modifier.height(38.dp)
                        ) {
                            Text(stringResource(R.string.macro_editor_delete_btn), color = AccentCoral, fontSize = 12.5.sp)
                        }
                    }
                    Spacer(modifier = Modifier.weight(1f))
                    FilledTonalButton(
                        onClick = onDismiss,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                        colors = ButtonDefaults.filledTonalButtonColors(
                            containerColor = OledGlassControl,
                            contentColor = DeskTextSecondary
                        ),
                        modifier = Modifier.height(38.dp)
                    ) {
                        Text(stringResource(R.string.action_cancel), color = DeskTextSecondary, fontSize = 12.5.sp)
                    }
                    Button(
                        onClick = {
                            onSave(
                                MacroButton(
                                    id = initialMacro?.id ?: "macro_${UUID.randomUUID().toString().take(8)}",
                                    label = label.trim().ifEmpty { "Action" },
                                    iconKey = iconKey,
                                    accent = accent,
                                    actionType = actionType,
                                    payload = payload.trim().ifEmpty { "CTRL+SHIFT+M" },
                                    customImageUri = effectiveCustomImage
                                )
                            )
                            onDismiss()
                        },
                        enabled = urlValidation !is CustomImageValidationResult.Invalid,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = OledCtaWhite,
                            contentColor = OledOnCtaWhite
                        ),
                        modifier = Modifier
                            .height(38.dp)
                            .testTag("save_macro_btn")
                    ) {
                        Text(stringResource(R.string.macro_editor_save_btn), fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp)
                    }
                }
            }
        }
        }
    }
}

@Composable
private fun IconPickerTabPill(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Box(
        modifier = modifier
            .heightIn(min = 40.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(if (selected) AccentCyan.copy(alpha = 0.18f) else DeskSurfacePill.copy(alpha = 0f))
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium.copy(
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
            ),
            color = if (selected) AccentCyan else DeskTextSecondary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

@Composable
private fun editorFieldColors() = TextFieldDefaults.colors(
    focusedContainerColor = DeskSurfaceElevated,
    unfocusedContainerColor = DeskSurfaceElevated,
    focusedIndicatorColor = Color.Transparent,
    unfocusedIndicatorColor = Color.Transparent,
    focusedTextColor = DeskTextPrimary,
    unfocusedTextColor = DeskTextPrimary,
    focusedLabelColor = AccentCyan,
    unfocusedLabelColor = DeskTextSecondary
)
