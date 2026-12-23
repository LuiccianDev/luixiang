package com.luixiang.deskdeck.data.storage

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileOutputStream
import java.net.URI
import java.util.UUID

sealed interface CustomImageValidationResult {
    data class Valid(val normalizedValue: String, val isLocalFile: Boolean) : CustomImageValidationResult
    data class Invalid(val reason: String, val errorCode: String? = null) : CustomImageValidationResult
}

/**
 * Validates custom control-card image references and safely imports Android Photo Picker
 * images into confined app-private storage (zero storage permissions required).
 */
object CustomIconStorage {

    const val LOCAL_ICON_PREFIX = "local_icon:"
    private const val ICON_DIR_NAME = "custom_icons"
    private const val MAX_INPUT_BYTES = 5 * 1024 * 1024 // 5 MB read cap
    private const val MAX_ICON_DIMENSION_PX = 256
    private val SAFE_LOCAL_FILENAME = Regex("^[a-zA-Z0-9._-]{1,80}$")

    fun iconDirectory(context: Context): File =
        File(context.filesDir, ICON_DIR_NAME).apply {
            if (!exists()) mkdirs()
        }

    /**
     * Validates a custom image URI or local icon reference.
     * - Allows `local_icon:<safe-filename>` stored inside app-private storage.
     * - Allows `https://` image URLs with a valid host.
     * - Allows `http://` ONLY for validated local/private LAN companion hosts (via [BridgeEndpointValidator]).
     * - Blocks `javascript:`, `data:`, `file://`, path traversal, and public cleartext `http://`.
     */
    fun validateCustomImageSource(raw: String?): CustomImageValidationResult {
        val trimmed = raw?.trim().orEmpty()
        if (trimmed.isEmpty()) {
            return CustomImageValidationResult.Invalid("Image URL cannot be empty.", "IconEmptyUrl")
        }

        if (trimmed.startsWith(LOCAL_ICON_PREFIX)) {
            val fileName = trimmed.removePrefix(LOCAL_ICON_PREFIX)
            if (fileName.contains("..") || fileName.contains('/') || fileName.contains('\\') ||
                !SAFE_LOCAL_FILENAME.matches(fileName)
            ) {
                return CustomImageValidationResult.Invalid("Invalid local icon reference.", "IconInvalidLocal")
            }
            return CustomImageValidationResult.Valid(trimmed, isLocalFile = true)
        }

        val parsed = runCatching { URI(trimmed) }.getOrNull()
            ?: return CustomImageValidationResult.Invalid("Enter a valid image URL.", "IconInvalidUrl")

        val scheme = parsed.scheme?.lowercase()
        val host = parsed.host?.trim().orEmpty()

        return when (scheme) {
            "https" -> {
                if (host.isEmpty()) {
                    CustomImageValidationResult.Invalid("HTTPS URL must include a valid host.", "IconHttpsHost")
                } else {
                    CustomImageValidationResult.Valid(trimmed, isLocalFile = false)
                }
            }

            "http" -> {
                val hostCheck = BridgeEndpointValidator.validateHost(host)
                if (hostCheck.isAllowed) {
                    CustomImageValidationResult.Valid(trimmed, isLocalFile = false)
                } else {
                    CustomImageValidationResult.Invalid(
                        "Use HTTPS for external images (HTTP is only allowed for local PC/LAN hosts).",
                        "IconExternalHttp"
                    )
                }
            }

            else -> CustomImageValidationResult.Invalid(
                "Only HTTPS or local LAN HTTP image URLs are allowed.",
                "IconUnsupportedScheme"
            )
        }
    }

    /**
     * Resolves a validated custom image reference into a Coil-loadable model (`File` or `String` URL),
     * enforcing strict canonical path confinement for local files.
     */
    fun resolveCoilModel(context: Context, customImageUri: String?): Any? {
        val validation = validateCustomImageSource(customImageUri)
        if (validation !is CustomImageValidationResult.Valid) return null

        if (!validation.isLocalFile) {
            return validation.normalizedValue
        }

        val fileName = validation.normalizedValue.removePrefix(LOCAL_ICON_PREFIX)
        val baseDir = iconDirectory(context).canonicalFile
        val resolved = File(baseDir, fileName).canonicalFile

        val basePrefix = baseDir.path + File.separator
        if (!resolved.path.startsWith(basePrefix) || !resolved.isFile) {
            return null
        }
        return resolved
    }

    /**
     * Offloads [resolveCoilModel] (including `canonicalFile` and `isFile` syscalls for local icons)
     * onto [Dispatchers.IO] so Compose composition never blocks the Main thread on disk I/O.
     */
    suspend fun resolveCoilModelAsync(
        context: Context,
        customImageUri: String?
    ): Any? = withContext(Dispatchers.IO) {
        resolveCoilModel(context, customImageUri)
    }

    /**
     * Imports a user-selected image from the Android Photo Picker into app-private storage,
     * downscaling cleanly to a crisp square-friendly PNG icon.
     */
    suspend fun importPickedImage(context: Context, sourceUri: Uri): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            val bytes = readBoundedBytes(context, sourceUri)
                ?: error("Unable to open selected image.")

            val boundsOptions = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size, boundsOptions)
            if (boundsOptions.outWidth <= 0 || boundsOptions.outHeight <= 0) {
                error("Selected file is not a supported image.")
            }

            val sampleSize = computeInSampleSize(
                width = boundsOptions.outWidth,
                height = boundsOptions.outHeight,
                maxDim = MAX_ICON_DIMENSION_PX
            )
            val decodeOptions = BitmapFactory.Options().apply { inSampleSize = sampleSize }
            val decoded = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, decodeOptions)
                ?: error("Unable to decode selected image.")

            val scaled = scaleDownIfNeeded(decoded, MAX_ICON_DIMENSION_PX)
            if (scaled !== decoded) {
                decoded.recycle()
            }

            val fileName = "icon_${UUID.randomUUID().toString().replace("-", "").take(16)}.png"
            val baseDir = iconDirectory(context).canonicalFile
            val outFile = File(baseDir, fileName).canonicalFile
            require(outFile.path.startsWith(baseDir.path + File.separator)) {
                "Resolved icon path escaped private storage."
            }

            FileOutputStream(outFile).use { stream ->
                scaled.compress(Bitmap.CompressFormat.PNG, 100, stream)
            }
            scaled.recycle()

            "$LOCAL_ICON_PREFIX$fileName"
        }
    }

    private fun readBoundedBytes(context: Context, uri: Uri): ByteArray? {
        val stream = context.contentResolver.openInputStream(uri) ?: return null
        stream.use { input ->
            val out = ByteArrayOutputStream()
            val buffer = ByteArray(8 * 1024)
            var total = 0
            while (true) {
                val read = input.read(buffer)
                if (read <= 0) break
                total += read
                if (total > MAX_INPUT_BYTES) {
                    error("Image is too large (max 5 MB).")
                }
                out.write(buffer, 0, read)
            }
            return out.toByteArray()
        }
    }

    private fun computeInSampleSize(width: Int, height: Int, maxDim: Int): Int {
        var sample = 1
        var halfW = width / 2
        var halfH = height / 2
        while (halfW / sample >= maxDim && halfH / sample >= maxDim) {
            sample *= 2
        }
        return sample.coerceAtLeast(1)
    }

    private fun scaleDownIfNeeded(bitmap: Bitmap, maxDim: Int): Bitmap {
        val w = bitmap.width
        val h = bitmap.height
        if (w <= maxDim && h <= maxDim) return bitmap
        val ratio = maxDim.toFloat() / maxOf(w, h).toFloat()
        val targetW = (w * ratio).toInt().coerceAtLeast(1)
        val targetH = (h * ratio).toInt().coerceAtLeast(1)
        return Bitmap.createScaledBitmap(bitmap, targetW, targetH, true)
    }
}
