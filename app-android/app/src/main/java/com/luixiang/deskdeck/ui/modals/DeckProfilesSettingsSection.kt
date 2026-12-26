package com.luixiang.deskdeck.ui.modals

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.ui.components.IosSegmentedControl
import com.luixiang.deskdeck.ui.components.lucideDrawableForKey
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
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

/**
 * Modular Settings section for choosing the active Control Deck profile (built-in Work / Gaming
 * or user-created custom profiles) and creating/removing custom profiles with chosen preset types
 * and included launcher/macro actions.
 */
@Composable
internal fun DeckProfilesSettingsSection(
    activeMacroProfile: MacroProfileId,
    activeCustomProfileId: String?,
    customDeckProfiles: List<CustomDeckProfile>,
    macroProfiles: Map<MacroProfileId, List<MacroButton>>,
    onSelectMacroProfile: (MacroProfileId) -> Unit,
    onSelectCustomProfile: (String) -> Unit,
    onCreateCustomProfile: (name: String, preset: DeckProfilePreset, macros: List<MacroButton>) -> Unit,
    onDeleteCustomProfile: (String) -> Unit
) {
    var showCreateDialog by remember { mutableStateOf(false) }
    val builtinProfiles = listOf(MacroProfileId.WORK, MacroProfileId.GAMING)

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .testTag("settings_deck_profiles_section"),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column(modifier = Modifier.weight(1f)) {
                SettingsSectionLabel(text = stringResource(R.string.deck_profiles_section_header))
                Text(
                    text = stringResource(R.string.deck_profiles_section_subtitle),
                    style = MaterialTheme.typography.bodySmall.copy(fontSize = 11.sp),
                    color = DeskTextSecondary
                )
            }
            Spacer(modifier = Modifier.width(8.dp))
            FilledTonalButton(
                onClick = { showCreateDialog = true },
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = OledActiveSoftTint,
                    contentColor = OledActiveLimeInk
                ),
                modifier = Modifier
                    .height(32.dp)
                    .testTag("settings_create_profile_btn")
            ) {
                Icon(
                    painter = painterResource(LucideR.drawable.lucide_ic_plus),
                    contentDescription = null,
                    tint = OledActiveLimeInk,
                    modifier = Modifier.size(14.dp)
                )
                Spacer(modifier = Modifier.width(4.dp))
                Text(
                    text = stringResource(R.string.deck_profiles_create_btn),
                    fontSize = 11.5.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1
                )
            }
        }

        SettingsGroupedCard {
            builtinProfiles.forEachIndexed { idx, profileId ->
                if (idx > 0) {
                    HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
                }
                val isSelected = activeCustomProfileId == null && activeMacroProfile == profileId
                val keyCount = (macroProfiles[profileId] ?: DefaultDeskData.defaultMacrosByProfile[profileId].orEmpty()).size
                ProfileRow(
                    title = stringResource(profileId.labelRes()),
                    meta = "${stringResource(R.string.deck_profiles_builtin_badge)} · ${stringResource(R.string.deck_profiles_count_meta, keyCount)}",
                    iconKey = if (profileId == MacroProfileId.WORK) "work" else "game",
                    isSelected = isSelected,
                    onClick = { onSelectMacroProfile(profileId) },
                    onDelete = null,
                    modifier = Modifier.testTag("settings_profile_row_${profileId.name}")
                )
            }

            customDeckProfiles.forEach { profile ->
                HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
                val isSelected = activeCustomProfileId == profile.id
                ProfileRow(
                    title = profile.name,
                    meta = "${stringResource(profile.preset.labelRes())} · ${stringResource(R.string.deck_profiles_count_meta, profile.macros.size)}",
                    iconKey = profile.iconKey,
                    isSelected = isSelected,
                    onClick = { onSelectCustomProfile(profile.id) },
                    onDelete = { onDeleteCustomProfile(profile.id) },
                    modifier = Modifier.testTag("settings_profile_row_${profile.id}")
                )
            }
        }
    }

    if (showCreateDialog) {
        DeckProfileEditorDialog(
            onDismiss = { showCreateDialog = false },
            onCreate = { name, preset, macros ->
                onCreateCustomProfile(name, preset, macros)
                showCreateDialog = false
            }
        )
    }
}

@Composable
private fun ProfileRow(
    title: String,
    meta: String,
    iconKey: String,
    isSelected: Boolean,
    onClick: () -> Unit,
    onDelete: (() -> Unit)?,
    modifier: Modifier = Modifier
) {
    val iconRes = lucideDrawableForKey(iconKey) ?: LucideR.drawable.lucide_ic_sparkles
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(if (isSelected) OledActiveSoftTint else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(CircleShape)
                .background(if (isSelected) OledActiveLime else DeskSurfaceElevated),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                painter = painterResource(iconRes),
                contentDescription = null,
                tint = if (isSelected) OledOnActiveLime else DeskTextPrimary,
                modifier = Modifier.size(16.dp)
            )
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyMedium.copy(
                    fontSize = 13.sp,
                    fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Medium
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                text = meta,
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontSize = 10.sp
                ),
                color = if (isSelected) OledActiveLimeInk else DeskTextSecondary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        if (isSelected) {
            Surface(
                color = Color.White,
                border = BorderStroke(0.75.dp, Color(0xFFF6C9DA)),
                shape = CircleShape
            ) {
                Text(
                    text = stringResource(R.string.deck_profiles_active_badge),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 9.5.sp,
                        fontWeight = FontWeight.Bold
                    ),
                    color = OledActiveLimeInk,
                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                )
            }
        }
        if (onDelete != null) {
            IconButton(
                onClick = onDelete,
                modifier = Modifier
                    .size(30.dp)
                    .testTag("delete_profile_btn")
            ) {
                Icon(
                    painter = painterResource(LucideR.drawable.lucide_ic_trash_2),
                    contentDescription = stringResource(R.string.cd_delete_profile),
                    tint = AccentCoral,
                    modifier = Modifier.size(15.dp)
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DeckProfileEditorDialog(
    onDismiss: () -> Unit,
    onCreate: (name: String, preset: DeckProfilePreset, macros: List<MacroButton>) -> Unit
) {
    val presets = DeckProfilePreset.entries
    var name by remember { mutableStateOf("") }
    var selectedPreset by remember { mutableStateOf(DeckProfilePreset.CUSTOM) }
    var selectedIds by remember {
        mutableStateOf(
            setOf("m_warp", "m_antigravity", "m_whatsapp", "m2", "m5")
        )
    }

    fun applyPresetSelection(preset: DeckProfilePreset) {
        selectedPreset = preset
        selectedIds = when (preset) {
            DeckProfilePreset.WORK -> DefaultDeskData.defaultMacros.map { it.id }.toSet()
            DeckProfilePreset.GAMING -> setOf("m_steam", "m6", "m_whatsapp", "m5", "m7", "m9", "m10")
            DeckProfilePreset.CUSTOM -> setOf("m_warp", "m_antigravity", "m_whatsapp")
        }
    }

    val presetLabels = presets.map { stringResource(it.labelRes()) }
    val presetIdx = presets.indexOf(selectedPreset).coerceAtLeast(0)

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        com.luixiang.deskdeck.ui.theme.ProvideAppLocale {
            Surface(
                color = DeskSurface,
                shape = RoundedCornerShape(24.dp),
                border = BorderStroke(1.dp, OledGlassBorder),
                modifier = Modifier
                    .fillMaxWidth(0.92f)
                    .widthIn(max = 520.dp)
                    .heightIn(max = 640.dp)
                    .testTag("deck_profile_editor_dialog")
            ) {
                Column(
                    modifier = Modifier
                        .padding(18.dp)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text(
                            text = stringResource(R.string.deck_profiles_create_title),
                            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold),
                            color = DeskTextPrimary
                        )
                        Surface(
                            onClick = onDismiss,
                            shape = CircleShape,
                            color = OledGlassControl,
                            border = BorderStroke(0.75.dp, OledGlassBorder),
                            modifier = Modifier.size(30.dp)
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    Icons.Rounded.Close,
                                    contentDescription = stringResource(R.string.cd_close),
                                    tint = DeskTextSecondary,
                                    modifier = Modifier.size(16.dp)
                                )
                            }
                        }
                    }

                    DeskTextField(
                        value = name,
                        onValueChange = { name = it },
                        label = stringResource(R.string.deck_profiles_name_label),
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("profile_name_input")
                    )

                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        SettingsSectionLabel(text = stringResource(R.string.deck_profiles_type_label))
                        IosSegmentedControl(
                            options = presetLabels,
                            selectedIndex = presetIdx,
                            onSelect = { idx -> applyPresetSelection(presets[idx]) },
                            itemTestTags = presets.map { "profile_preset_${it.name}" },
                            height = 36.dp
                        )
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        SettingsSectionLabel(
                            text = "${stringResource(R.string.deck_profiles_actions_label)} (${selectedIds.size})"
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(7.dp),
                            verticalArrangement = Arrangement.spacedBy(7.dp)
                        ) {
                            DefaultDeskData.customProfileStarterMacros.forEach { macro ->
                                val isChecked = selectedIds.contains(macro.id)
                                val iconRes = lucideDrawableForKey(macro.iconKey, macro.label)
                                    ?: LucideR.drawable.lucide_ic_zap
                                Row(
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .background(if (isChecked) OledActiveSoftTint else DeskSurfaceElevated)
                                        .border(
                                            width = 1.dp,
                                            color = if (isChecked) Color(0xFFF6C9DA) else OledGlassBorder,
                                            shape = CircleShape
                                        )
                                        .clickable {
                                            selectedIds = if (isChecked) {
                                                selectedIds - macro.id
                                            } else {
                                                selectedIds + macro.id
                                            }
                                        }
                                        .padding(horizontal = 11.dp, vertical = 7.dp)
                                        .testTag("profile_action_chip_${macro.payload}"),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                                ) {
                                    Icon(
                                        painter = painterResource(iconRes),
                                        contentDescription = null,
                                        tint = if (isChecked) OledActiveLimeInk else DeskTextSecondary,
                                        modifier = Modifier.size(13.dp)
                                    )
                                    Text(
                                        text = macro.label,
                                        style = MaterialTheme.typography.labelSmall.copy(
                                            fontSize = 11.5.sp,
                                            fontWeight = if (isChecked) FontWeight.SemiBold else FontWeight.Medium
                                        ),
                                        color = if (isChecked) OledActiveLimeInk else DeskTextPrimary,
                                        maxLines = 1
                                    )
                                }
                            }
                        }
                    }

                    Spacer(modifier = Modifier.height(4.dp))

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.End
                    ) {
                        Button(
                            onClick = {
                                val chosenMacros = DefaultDeskData.customProfileStarterMacros
                                    .filter { selectedIds.contains(it.id) }
                                    .map { it.copy(id = "cp_${it.id}") }
                                onCreate(
                                    name.trim().ifEmpty { "Custom" },
                                    selectedPreset,
                                    chosenMacros
                                )
                            },
                            enabled = name.isNotBlank() && selectedIds.isNotEmpty(),
                            shape = CircleShape,
                            contentPadding = PaddingValues(horizontal = 18.dp, vertical = 0.dp),
                            colors = ButtonDefaults.buttonColors(
                                containerColor = OledCtaWhite,
                                contentColor = OledOnCtaWhite,
                                disabledContainerColor = DeskSurfaceElevated,
                                disabledContentColor = DeskTextMuted
                            ),
                            modifier = Modifier
                                .height(38.dp)
                                .testTag("save_custom_profile_btn")
                        ) {
                            Text(
                                text = stringResource(R.string.deck_profiles_save_btn),
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold
                            )
                        }
                    }
                }
            }
        }
    }
}
