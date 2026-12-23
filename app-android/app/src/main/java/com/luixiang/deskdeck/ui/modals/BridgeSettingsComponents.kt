package com.luixiang.deskdeck.ui.modals

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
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
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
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
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.DeskBorder
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.IsDeskDarkTheme
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime

/**
 * Clean grouped card surface used across Settings tabs so related rows sit together
 * with subtle hairline dividers in both Editorial Ivory (Light) and OLED Obsidian (Dark).
 */
@Composable
internal fun SettingsGroupedCard(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .deskGlassSurface(
                shape = RoundedCornerShape(18.dp),
                elevation = DeskCardElevation.HERO
            )
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
            content = content
        )
    }
}

@Composable
internal fun SettingsSectionLabel(
    text: String,
    modifier: Modifier = Modifier
) {
    Text(
        text = text.uppercase(),
        style = MaterialTheme.typography.labelSmall.copy(
            fontSize = 10.sp,
            fontWeight = FontWeight.SemiBold,
            letterSpacing = 0.8.sp
        ),
        color = DeskTextMuted,
        modifier = modifier.padding(horizontal = 4.dp)
    )
}

@Composable
internal fun DeskTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    keyboardType: KeyboardType = KeyboardType.Text,
    isSecret: Boolean = false
) {
    var secretVisible by remember { mutableStateOf(false) }
    TextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label, fontSize = 11.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        singleLine = true,
        shape = RoundedCornerShape(12.dp),
        visualTransformation = if (isSecret && !secretVisible) {
            PasswordVisualTransformation()
        } else {
            VisualTransformation.None
        },
        keyboardOptions = if (isSecret) {
            KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false)
        } else {
            KeyboardOptions(keyboardType = keyboardType)
        },
        trailingIcon = if (isSecret) {
            {
                IconButton(onClick = { secretVisible = !secretVisible }) {
                    Icon(
                        imageVector = if (secretVisible) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                        contentDescription = if (secretVisible) "Hide token" else "Show token",
                        tint = DeskTextSecondary
                    )
                }
            }
        } else {
            null
        },
        colors = TextFieldDefaults.colors(
            focusedContainerColor = DeskSurfaceElevated,
            unfocusedContainerColor = DeskSurfaceElevated,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
            focusedTextColor = DeskTextPrimary,
            unfocusedTextColor = DeskTextPrimary,
            focusedLabelColor = OledActiveLimeInk,
            unfocusedLabelColor = DeskTextSecondary
        ),
        modifier = modifier
    )
}

@Composable
internal fun ThemeAppearanceSection(
    themeMode: AppThemeMode,
    splashStyle: AppSplashStyle,
    language: AppLanguage,
    ambientMotionEnabled: Boolean,
    showBottomQuickControls: Boolean,
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetSplashStyle: (AppSplashStyle) -> Unit,
    onPreviewSplashStyle: (AppSplashStyle) -> Unit,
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

    SettingsGroupedCard(modifier = Modifier.testTag("settings_appearance_section")) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(CircleShape)
                    .background(OledActiveLimeInk.copy(alpha = 0.14f)),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = if (isDark) Icons.Rounded.DarkMode else Icons.Rounded.LightMode,
                    contentDescription = null,
                    tint = OledActiveLimeInk,
                    modifier = Modifier.size(16.dp)
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(
                    text = if (isDark) stringResource(R.string.theme_obsidian_title) else stringResource(R.string.theme_ivory_title),
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontSize = 13.5.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextPrimary
                )
                Text(
                    text = subtitleText,
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                    color = DeskTextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(CircleShape)
                .background(DeskSurfaceElevated)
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
                        .height(31.dp)
                        .clip(CircleShape)
                        .background(if (selected) OledActiveLime else Color.Transparent)
                        .clickable { onSetThemeMode(mode) }
                        .padding(horizontal = 6.dp)
                        .testTag("theme_mode_${mode.name}"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.Center
                ) {
                    Icon(
                        imageVector = modeIcon,
                        contentDescription = null,
                        tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                        modifier = Modifier.size(13.5.dp)
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text(
                        text = stringResource(mode.labelRes()),
                        style = MaterialTheme.typography.labelMedium.copy(
                            fontSize = 11.sp,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                        ),
                        color = if (selected) OledOnActiveLime else DeskTextSecondary,
                        maxLines = 1
                    )
                }
            }
        }

        HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)

        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(7.dp),
                    modifier = Modifier.weight(1f)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.AutoAwesome,
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(15.dp)
                    )
                    Text(
                        text = stringResource(R.string.splash_style_label),
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary
                    )
                }
                Row(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(DeskSurfaceElevated)
                        .clickable { onPreviewSplashStyle(splashStyle) }
                        .padding(horizontal = 10.dp, vertical = 4.dp)
                        .testTag("splash_style_preview_btn"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Visibility,
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(12.5.dp)
                    )
                    Text(
                        text = stringResource(R.string.splash_style_preview),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = OledActiveLimeInk,
                        maxLines = 1
                    )
                }
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(CircleShape)
                    .background(DeskSurfaceElevated)
                    .padding(3.dp)
                    .testTag("settings_splash_style_switcher"),
                horizontalArrangement = Arrangement.spacedBy(3.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                AppSplashStyle.entries.forEach { style ->
                    val selected = splashStyle == style
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(29.dp)
                            .clip(CircleShape)
                            .background(if (selected) OledActiveLime else Color.Transparent)
                            .clickable { onSetSplashStyle(style) }
                            .padding(horizontal = 4.dp)
                            .testTag("splash_style_${style.name}"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center
                    ) {
                        Text(
                            text = stringResource(style.labelRes()),
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontSize = 10.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                            ),
                            color = if (selected) OledOnActiveLime else DeskTextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
            }
        }

        HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
        CompactSwitchRow(
            title = stringResource(R.string.ambient_motion_title),
            checked = ambientMotionEnabled,
            onCheckedChange = onSetAmbientMotionEnabled,
            switchTestTag = "settings_ambient_motion_switch"
        )

        HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
        CompactSwitchRow(
            title = stringResource(R.string.quick_controls_title),
            checked = showBottomQuickControls,
            onCheckedChange = onSetShowBottomQuickControls,
            switchTestTag = "settings_quick_controls_switch"
        )

        HorizontalDivider(thickness = 0.6.dp, color = OledGlassBorder)
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(7.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Language,
                    contentDescription = null,
                    tint = OledActiveLimeInk,
                    modifier = Modifier.size(15.dp)
                )
                Text(
                    text = stringResource(R.string.language_mode_label),
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = DeskTextPrimary
                )
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(CircleShape)
                    .background(DeskSurfaceElevated)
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
                            .height(29.dp)
                            .clip(CircleShape)
                            .background(if (selected) OledActiveLime else Color.Transparent)
                            .clickable { onSetAppLanguage(lang) }
                            .padding(horizontal = 6.dp)
                            .testTag("language_mode_${lang.name}"),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center
                    ) {
                        Text(
                            text = label,
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontSize = 11.sp,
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

@Composable
internal fun CompactSwitchRow(
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    switchTestTag: String? = null,
    onRowClick: (() -> Unit)? = null
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .then(if (onRowClick != null) Modifier.clickable(onClick = onRowClick) else Modifier),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(end = 10.dp),
            verticalArrangement = Arrangement.spacedBy(1.dp)
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyMedium.copy(
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Medium
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            if (!subtitle.isNullOrBlank()) {
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                    color = DeskTextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedTrackColor = OledActiveLime,
                checkedThumbColor = OledOnActiveLime,
                uncheckedBorderColor = OledGlassBorder
            ),
            modifier = if (switchTestTag != null) Modifier.testTag(switchTestTag) else Modifier
        )
    }
}

@Composable
internal fun SettingToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    SettingsGroupedCard {
        CompactSwitchRow(
            title = title,
            subtitle = subtitle,
            checked = checked,
            onCheckedChange = onCheckedChange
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
            Text(label, style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.sp), color = DeskTextSecondary)
            Text(
                text = "$value$unit",
                style = MaterialTheme.typography.labelSmall.copy(
                    fontFamily = JetBrainsMono,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 11.5.sp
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
                .height(26.dp)
        )
    }
}
