package com.luixiang.deskdeck.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import com.composables.icons.lucide.R as LucideR
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import coil.compose.SubcomposeAsyncImage
import coil.request.ImageRequest
import com.luixiang.deskdeck.data.storage.CustomIconStorage
import com.luixiang.deskdeck.data.storage.CustomImageValidationResult

/**
 * Unified icon specification for DeskDeck control cards.
 * Supports either a catalog Material Icon or a validated custom image (local Photo Picker import
 * or HTTPS/LAN URL) with an automatic Material Icon fallback.
 */
sealed interface ControlCardIconSpec {
    data class MaterialIcon(val iconKey: String) : ControlCardIconSpec
    data class CustomImage(
        val imageSource: String,
        val fallbackIconKey: String
    ) : ControlCardIconSpec
}

/**
 * Resolves a command trigger's [iconKey] and optional [customImageUri] into a validated
 * [ControlCardIconSpec]. Invalid or blank image references safely fall back to [ControlCardIconSpec.MaterialIcon].
 */
fun resolveControlCardIconSpec(
    iconKey: String,
    customImageUri: String? = null
): ControlCardIconSpec {
    val validation = CustomIconStorage.validateCustomImageSource(customImageUri)
    return if (validation is CustomImageValidationResult.Valid) {
        ControlCardIconSpec.CustomImage(
            imageSource = validation.normalizedValue,
            fallbackIconKey = iconKey
        )
    } else {
        ControlCardIconSpec.MaterialIcon(iconKey = iconKey)
    }
}

/**
 * Reusable dynamic icon loader for DeskDeck control cards.
 * Renders a rounded image badge matching Material Icon size when a custom image is assigned,
 * crossfading smoothly via Coil with automatic fallback to the assigned Material Icon during
 * loading or on network/file errors.
 */
@Composable
fun DynamicControlCardIcon(
    iconSpec: ControlCardIconSpec,
    iconTint: Color,
    badgeContainerColor: Color,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    badgeSize: Dp = 40.dp,
    iconSize: Dp = 20.dp,
    customCornerRadius: Dp = 12.dp
) {
    val context = LocalContext.current

    when (iconSpec) {
        is ControlCardIconSpec.MaterialIcon -> {
            MaterialIconBadge(
                iconKey = iconSpec.iconKey,
                iconTint = iconTint,
                badgeContainerColor = badgeContainerColor,
                contentDescription = contentDescription,
                badgeSize = badgeSize,
                iconSize = iconSize,
                modifier = modifier
            )
        }

        is ControlCardIconSpec.CustomImage -> {
            // Remote URLs only need pure in-memory validation (zero disk I/O);
            // local_icon:* files resolve canonicalFile/isFile off the Main thread on Dispatchers.IO.
            val immediateRemoteModel = remember(iconSpec.imageSource) {
                val validation = CustomIconStorage.validateCustomImageSource(iconSpec.imageSource)
                if (validation is CustomImageValidationResult.Valid && !validation.isLocalFile) {
                    validation.normalizedValue
                } else {
                    null
                }
            }
            val coilModel by produceState<Any?>(
                initialValue = immediateRemoteModel,
                key1 = context,
                key2 = iconSpec.imageSource
            ) {
                value = immediateRemoteModel
                    ?: CustomIconStorage.resolveCoilModelAsync(context, iconSpec.imageSource)
            }
            if (coilModel == null) {
                MaterialIconBadge(
                    iconKey = iconSpec.fallbackIconKey,
                    iconTint = iconTint,
                    badgeContainerColor = badgeContainerColor,
                    contentDescription = contentDescription,
                    badgeSize = badgeSize,
                    iconSize = iconSize,
                    modifier = modifier
                )
            } else {
                val request = remember(context, coilModel) {
                    ImageRequest.Builder(context)
                        .data(coilModel)
                        .crossfade(200)
                        .build()
                }
                Box(
                    modifier = modifier
                        .size(badgeSize)
                        .clip(RoundedCornerShape(customCornerRadius))
                        .background(badgeContainerColor)
                        .testTag("dynamic_custom_image_badge"),
                    contentAlignment = Alignment.Center
                ) {
                    SubcomposeAsyncImage(
                        model = request,
                        contentDescription = contentDescription,
                        contentScale = ContentScale.Crop,
                        modifier = Modifier.fillMaxSize(),
                        loading = {
                            Icon(
                                imageVector = MaterialIconCatalog.iconForKey(iconSpec.fallbackIconKey),
                                contentDescription = contentDescription,
                                tint = iconTint,
                                modifier = Modifier.size(iconSize)
                            )
                        },
                        error = {
                            Icon(
                                imageVector = MaterialIconCatalog.iconForKey(iconSpec.fallbackIconKey),
                                contentDescription = contentDescription,
                                tint = iconTint,
                                modifier = Modifier.size(iconSize)
                            )
                        }
                    )
                }
            }
        }
    }
}

/**
 * Convenience overload resolving [iconKey] and optional [customImageUri] directly.
 */
@Composable
fun DynamicControlCardIcon(
    iconKey: String,
    customImageUri: String?,
    iconTint: Color,
    badgeContainerColor: Color,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    badgeSize: Dp = 40.dp,
    iconSize: Dp = 20.dp,
    customCornerRadius: Dp = 12.dp
) {
    val spec = remember(iconKey, customImageUri) {
        resolveControlCardIconSpec(iconKey = iconKey, customImageUri = customImageUri)
    }
    DynamicControlCardIcon(
        iconSpec = spec,
        iconTint = iconTint,
        badgeContainerColor = badgeContainerColor,
        contentDescription = contentDescription,
        modifier = modifier,
        badgeSize = badgeSize,
        iconSize = iconSize,
        customCornerRadius = customCornerRadius
    )
}

@Composable
private fun MaterialIconBadge(
    iconKey: String,
    iconTint: Color,
    badgeContainerColor: Color,
    contentDescription: String?,
    badgeSize: Dp,
    iconSize: Dp,
    modifier: Modifier = Modifier
) {
    val lucideRes = remember(iconKey) { lucideDrawableForKey(iconKey) }
    Box(
        modifier = modifier
            .size(badgeSize)
            .clip(CircleShape)
            .background(badgeContainerColor)
            .testTag("dynamic_material_icon_badge"),
        contentAlignment = Alignment.Center
    ) {
        if (lucideRes != null) {
            Icon(
                painter = painterResource(lucideRes),
                contentDescription = contentDescription,
                tint = iconTint,
                modifier = Modifier.size(iconSize)
            )
        } else {
            Icon(
                imageVector = MaterialIconCatalog.iconForKey(iconKey),
                contentDescription = contentDescription,
                tint = iconTint,
                modifier = Modifier.size(iconSize)
            )
        }
    }
}
