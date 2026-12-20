package com.example.ui.modals

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.R
import com.example.data.model.AppLanguage
import com.example.data.model.AppThemeMode
import com.example.ui.labelRes
import com.example.ui.components.DeskCardElevation
import com.example.ui.components.deskGlassSurface
import com.example.ui.theme.AccentCyan
import com.example.ui.theme.DeskBorder
import com.example.ui.theme.DeskSurface
import com.example.ui.theme.DeskSurfaceElevated
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.IsDeskDarkTheme
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledActiveLimeInk
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledOnActiveLime

@Composable
internal fun DeskTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    keyboardType: KeyboardType = KeyboardType.Text
) {
    TextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label, fontSize = 12.sp) },
        singleLine = true,
        shape = RoundedCornerShape(12.dp),
        keyboardOptions = KeyboardOptions(keyboardType = keyboardType),
        colors = TextFieldDefaults.colors(
            focusedContainerColor = DeskSurfaceElevated,
            unfocusedContainerColor = DeskSurfaceElevated,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
            focusedTextColor = DeskTextPrimary,
            unfocusedTextColor = DeskTextPrimary,
            focusedLabelColor = AccentCyan,
            unfocusedLabelColor = DeskTextSecondary
        ),
        modifier = modifier
    )
}

@Composable
internal fun ThemeAppearanceSection(
    themeMode: AppThemeMode,
    language: AppLanguage,
    ambientMotionEnabled: Boolean,
    showBottomQuickControls: Boolean,
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetAppLanguage: (AppLanguage) -> Unit,
    onSetAmbientMotionEnabled: (Boolean) -> Unit,
    onSetShowBottomQuickControls: (Boolean) -> Unit
) {
    val isDark = IsDeskDarkTheme
    val subtitleText = when (themeMode) {
        AppThemeMode.SYSTEM -> stringResource(R.string.theme_subtitle_system)
        AppThemeMode.LIGHT -> stringResource(R.string.theme_subtitle_light)
        AppThemeMode.DARK -> stringResource(R.string.theme_subtitle_dark)
    }

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .deskGlassSurface(
                shape = RoundedCornerShape(16.dp),
                elevation = DeskCardElevation.SUBTLE
            )
            .testTag("settings_appearance_section")
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(CircleShape)
                        .background(OledActiveLimeInk.copy(alpha = 0.14f)),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = if (isDark) Icons.Rounded.DarkMode else Icons.Rounded.LightMode,
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(17.dp)
                    )
                }
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = if (isDark) stringResource(R.string.theme_obsidian_title) else stringResource(R.string.theme_ivory_title),
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                        color = DeskTextPrimary
                    )
                    Text(
                        text = subtitleText,
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary
                    )
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(CircleShape)
                    .background(DeskSurface)
                    .padding(3.dp)
                    .testTag("settings_theme_switcher"),
                horizontalArrangement = Arrangement.spacedBy(3.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                AppThemeMode.entries.forEach { mode ->
                    val selected = themeMode == mode
                    val modeIcon = when (mode) {
                        AppThemeMode.SYSTEM -> Icons.Rounded.BrightnessAuto
                        AppThemeMode.LIGHT -> Icons.Rounded.LightMode
                        AppThemeMode.DARK -> Icons.Rounded.DarkMode
                    }
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(32.dp)
                            .clip(CircleShape)
                            .background(if (selected) OledActiveLime else Color.Transparent)
                            .clickable { onSetThemeMode(mode) }
                            .padding(horizontal = 8.dp)
                            .testTag("theme_mode_${mode.name}"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center
                    ) {
                        Icon(
                            imageVector = modeIcon,
                            contentDescription = null,
                            tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                            modifier = Modifier.size(14.dp)
                        )
                        Spacer(modifier = Modifier.width(5.dp))
                        Text(
                            text = stringResource(mode.labelRes()),
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontSize = 11.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                            ),
                            color = if (selected) OledOnActiveLime else DeskTextSecondary,
                            maxLines = 1
                        )
                    }
                }
            }

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    Text(
                        text = stringResource(R.string.ambient_motion_title),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary
                    )
                    Text(
                        text = stringResource(R.string.ambient_motion_subtitle),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary
                    )
                }
                Switch(
                    checked = ambientMotionEnabled,
                    onCheckedChange = onSetAmbientMotionEnabled,
                    colors = SwitchDefaults.colors(
                        checkedTrackColor = OledActiveLime,
                        checkedThumbColor = OledOnActiveLime
                    ),
                    modifier = Modifier.testTag("settings_ambient_motion_switch")
                )
            }

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    Text(
                        text = stringResource(R.string.quick_controls_title),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary
                    )
                    Text(
                        text = stringResource(R.string.quick_controls_subtitle),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary
                    )
                }
                Switch(
                    checked = showBottomQuickControls,
                    onCheckedChange = onSetShowBottomQuickControls,
                    colors = SwitchDefaults.colors(
                        checkedTrackColor = OledActiveLime,
                        checkedThumbColor = OledOnActiveLime
                    ),
                    modifier = Modifier.testTag("settings_quick_controls_switch")
                )
            }

            HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Language,
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(16.dp)
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text(
                            text = stringResource(R.string.language_mode_label),
                            style = MaterialTheme.typography.bodyMedium.copy(
                                fontSize = 12.5.sp,
                                fontWeight = FontWeight.Medium
                            ),
                            color = DeskTextPrimary
                        )
                        Text(
                            text = stringResource(R.string.language_mode_subtitle),
                            style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                            color = DeskTextSecondary
                        )
                    }
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(CircleShape)
                        .background(DeskSurface)
                        .padding(3.dp)
                        .testTag("settings_language_switcher"),
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    AppLanguage.entries.forEach { lang ->
                        val selected = language == lang
                        val label = when (lang) {
                            AppLanguage.SYSTEM -> stringResource(R.string.language_system)
                            AppLanguage.ENGLISH -> stringResource(R.string.language_english)
                            AppLanguage.SPANISH -> stringResource(R.string.language_spanish)
                        }
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .height(30.dp)
                                .clip(CircleShape)
                                .background(if (selected) OledActiveLime else Color.Transparent)
                                .clickable { onSetAppLanguage(lang) }
                                .padding(horizontal = 8.dp)
                                .testTag("language_mode_${lang.name}"),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.Center
                        ) {
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelMedium.copy(
                                    fontSize = 11.5.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                ),
                                color = if (selected) OledOnActiveLime else DeskTextSecondary,
                                maxLines = 1
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun SettingToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(DeskSurfaceElevated)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
            Text(title, style = MaterialTheme.typography.bodyLarge, color = DeskTextPrimary)
            Text(subtitle, style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp), color = DeskTextSecondary)
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedTrackColor = OledActiveLime,
                checkedThumbColor = OledOnActiveLime
            )
        )
    }
}

@Composable
internal fun ThresholdSliderRow(
    label: String,
    value: Int,
    unit: String = "%",
    valueRange: ClosedFloatingPointRange<Float> = 10f..99f,
    accentColor: Color = AccentCyan,
    onValueChange: (Int) -> Unit
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(label, style = MaterialTheme.typography.bodyMedium, color = DeskTextSecondary)
            Text(
                text = "$value$unit",
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontWeight = FontWeight.SemiBold
                ),
                color = accentColor
            )
        }
        Slider(
            value = value.toFloat(),
            onValueChange = { onValueChange(it.toInt()) },
            valueRange = valueRange,
            colors = SliderDefaults.colors(
                thumbColor = accentColor,
                activeTrackColor = accentColor,
                inactiveTrackColor = DeskBorder
            ),
            modifier = Modifier
                .fillMaxWidth()
                .height(28.dp)
        )
    }
}
