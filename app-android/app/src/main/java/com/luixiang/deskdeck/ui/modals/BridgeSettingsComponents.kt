package com.luixiang.deskdeck.ui.modals

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.IosSegmentedControl
import com.luixiang.deskdeck.ui.components.IosSlider
import com.luixiang.deskdeck.ui.components.IosToggleSwitch
import com.luixiang.deskdeck.ui.components.deskGlassSurface
import com.luixiang.deskdeck.ui.labelRes
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledGlassBorder

/**
 * Clean grouped Porcelain Light card surface used across Settings modules.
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
                elevation = DeskCardElevation.STANDARD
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

/**
 * Light-Only Preferences card (language, startup cover, ambient glow, bottom bar/rail controls).
 * Dark Mode switcher is permanently removed.
 */
@Composable
internal fun PreferencesAppearanceSection(
    splashStyle: AppSplashStyle,
    language: AppLanguage,
    ambientMotionEnabled: Boolean,
    showBottomQuickControls: Boolean,
    onSetSplashStyle: (AppSplashStyle) -> Unit,
    onPreviewSplashStyle: (AppSplashStyle) -> Unit,
    onSetAppLanguage: (AppLanguage) -> Unit,
    onSetAmbientMotionEnabled: (Boolean) -> Unit,
    onSetShowBottomQuickControls: (Boolean) -> Unit
) {
    SettingsGroupedCard(modifier = Modifier.testTag("settings_appearance_section")) {
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(7.dp)
            ) {
                Icon(
                    painter = painterResource(LucideR.drawable.lucide_ic_languages),
                    contentDescription = null,
                    tint = DeskTextSecondary,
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
            val langs = AppLanguage.entries
            val langLabels = langs.map { lang ->
                when (lang) {
                    AppLanguage.SYSTEM -> stringResource(R.string.language_system)
                    AppLanguage.ENGLISH -> stringResource(R.string.language_english)
                    AppLanguage.SPANISH -> stringResource(R.string.language_spanish)
                }
            }
            IosSegmentedControl(
                options = langLabels,
                selectedIndex = langs.indexOf(language).coerceAtLeast(0),
                onSelect = { idx -> onSetAppLanguage(langs[idx]) },
                itemTestTags = langs.map { "language_mode_${it.name}" },
                height = 32.dp,
                modifier = Modifier.testTag("settings_language_switcher")
            )
        }

        HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)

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
                        painter = painterResource(LucideR.drawable.lucide_ic_sparkles),
                        contentDescription = null,
                        tint = DeskTextSecondary,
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
                        .padding(horizontal = 10.dp, vertical = 5.dp)
                        .testTag("splash_style_preview_btn"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    Icon(
                        painter = painterResource(LucideR.drawable.lucide_ic_eye),
                        contentDescription = null,
                        tint = DeskTextSecondary,
                        modifier = Modifier.size(13.dp)
                    )
                    Text(
                        text = stringResource(R.string.splash_style_preview),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.sp,
                            fontWeight = FontWeight.Medium
                        ),
                        color = DeskTextPrimary,
                        maxLines = 1
                    )
                }
            }
            val splashStyles = AppSplashStyle.entries
            IosSegmentedControl(
                options = splashStyles.map { stringResource(it.labelRes()) },
                selectedIndex = splashStyles.indexOf(splashStyle).coerceAtLeast(0),
                onSelect = { idx -> onSetSplashStyle(splashStyles[idx]) },
                itemTestTags = splashStyles.map { "splash_style_${it.name}" },
                height = 32.dp,
                modifier = Modifier.testTag("settings_splash_style_switcher")
            )
        }

        HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
        CompactSwitchRow(
            title = stringResource(R.string.ambient_motion_title),
            checked = ambientMotionEnabled,
            onCheckedChange = onSetAmbientMotionEnabled,
            switchTestTag = "settings_ambient_motion_switch"
        )

        HorizontalDivider(thickness = 0.75.dp, color = OledGlassBorder)
        CompactSwitchRow(
            title = stringResource(R.string.quick_controls_title),
            checked = showBottomQuickControls,
            onCheckedChange = onSetShowBottomQuickControls,
            switchTestTag = "settings_quick_controls_switch"
        )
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
        IosToggleSwitch(
            checked = checked,
            onCheckedChange = onCheckedChange,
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
        IosSlider(
            value = value.toFloat(),
            onValueChange = { onValueChange(it.toInt()) },
            valueRange = valueRange,
            activeColor = accentColor,
            thumbSize = 18.dp,
            trackHeight = 3.5.dp,
            modifier = Modifier.fillMaxWidth()
        )
    }
}
