package com.luixiang.deskdeck.ui.components

import android.util.Base64
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val MAX_ARTWORK_DECODED_BYTES = 256 * 1024
private val ALLOWED_ARTWORK_DATA_URI_PREFIX =
    Regex("^data:image/(png|jpeg|jpg|webp);base64,", RegexOption.IGNORE_CASE)

/**
 * Resolves a bounded `data:image/(png|jpeg|jpg|webp);base64,...` payload into a Coil-loadable
 * `ByteArray`. Rejects `file://`, `content://`, bare paths, `http://`, and `https://` URIs
 * (SEC-L4) so untrusted Bridge frames cannot trigger arbitrary local reads or external requests.
 * Base64 payloads are decoded off the Main thread on [decodeDispatcher].
 */
suspend fun resolveAlbumArtworkModel(
    albumArtUrl: String?,
    decodeDispatcher: CoroutineDispatcher = Dispatchers.Default
): Any? {
    val raw = albumArtUrl?.trim().orEmpty()
    if (raw.isEmpty()) return null
    val match = ALLOWED_ARTWORK_DATA_URI_PREFIX.find(raw) ?: return null
    val payload = raw.substring(match.range.last + 1).trim()
    if (payload.isEmpty()) return null
    // Quick pre-decode upper-bound guard (4/3 expansion + whitespace slack).
    val maxB64Chars = ((MAX_ARTWORK_DECODED_BYTES * 4) / 3) + 4096
    if (payload.length > maxB64Chars) return null
    return withContext(decodeDispatcher) {
        val decoded = runCatching {
            Base64.decode(payload, Base64.DEFAULT)
        }.getOrNull() ?: return@withContext null
        if (decoded.isEmpty() || decoded.size > MAX_ARTWORK_DECODED_BYTES) {
            null
        } else {
            decoded
        }
    }
}

/**
 * Shared Compose helper that resolves [albumArtUrl] into a Coil model asynchronously.
 * Returns `null` (safe fallback drawable) while Base64 artwork decodes on [decodeDispatcher]
 * or when the URI is rejected by [resolveAlbumArtworkModel].
 */
@Composable
fun rememberResolvedArtworkModel(
    albumArtUrl: String?,
    decodeDispatcher: CoroutineDispatcher = Dispatchers.Default
): State<Any?> {
    val raw = albumArtUrl?.trim().orEmpty()
    val isAllowedDataUri = raw.isNotEmpty() && ALLOWED_ARTWORK_DATA_URI_PREFIX.containsMatchIn(raw)

    return produceState<Any?>(
        initialValue = null,
        key1 = raw,
        key2 = decodeDispatcher
    ) {
        value = if (isAllowedDataUri) {
            resolveAlbumArtworkModel(raw, decodeDispatcher)
        } else {
            null
        }
    }
}
