package com.luixiang.deskdeck.ui.components

import android.util.Base64
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Resolves a media album art URL or `data:image/...;base64,...` payload into a Coil-loadable model.
 * Base64 payloads are decoded off the Main thread on [decodeDispatcher].
 */
suspend fun resolveAlbumArtworkModel(
    albumArtUrl: String?,
    decodeDispatcher: CoroutineDispatcher = Dispatchers.Default
): Any? {
    val raw = albumArtUrl?.trim().orEmpty()
    return when {
        raw.isEmpty() -> null
        raw.startsWith("data:image/", ignoreCase = true) -> {
            val commaIdx = raw.indexOf(',')
            if (commaIdx > 0 && commaIdx < raw.lastIndex) {
                withContext(decodeDispatcher) {
                    runCatching {
                        Base64.decode(raw.substring(commaIdx + 1), Base64.DEFAULT)
                    }.getOrNull()
                }
            } else {
                null
            }
        }
        else -> raw
    }
}

/**
 * Shared Compose helper that resolves [albumArtUrl] into a Coil model asynchronously.
 * Returns `null` (safe fallback drawable) while Base64 artwork decodes on [decodeDispatcher].
 */
@Composable
fun rememberResolvedArtworkModel(
    albumArtUrl: String?,
    decodeDispatcher: CoroutineDispatcher = Dispatchers.Default
): State<Any?> {
    val raw = albumArtUrl?.trim().orEmpty()
    val isDataUri = raw.startsWith("data:image/", ignoreCase = true)
    val initialModel: Any? = if (raw.isEmpty() || isDataUri) null else raw

    return produceState<Any?>(
        initialValue = initialModel,
        key1 = raw,
        key2 = decodeDispatcher
    ) {
        value = if (isDataUri) {
            resolveAlbumArtworkModel(raw, decodeDispatcher)
        } else {
            initialModel
        }
    }
}
