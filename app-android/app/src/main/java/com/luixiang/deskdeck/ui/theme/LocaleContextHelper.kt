package com.luixiang.deskdeck.ui.theme

import android.content.Context
import android.content.ContextWrapper
import android.content.res.Configuration
import android.content.res.Resources
import android.os.Build
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import com.luixiang.deskdeck.data.model.AppLanguage
import java.util.Locale

val LocalAppLanguage = compositionLocalOf { AppLanguage.SYSTEM }

/**
 * Resolves and applies [AppLanguage] without recreating [com.luixiang.deskdeck.MainActivity] and without
 * adding an `appcompat` dependency.
 *
 * Uses a [ContextWrapper] around the base Activity context so `Activity` window/token lookups
 * remain intact while `resources` and `LocalConfiguration` reflect the selected [AppLanguage].
 */
object LocaleContextHelper {

    private class LocalizedContextWrapper(
        base: Context,
        private val localizedResources: Resources
    ) : ContextWrapper(base) {
        override fun getResources(): Resources = localizedResources
    }

    private fun unwrapBaseContext(context: Context): Context {
        var current = context
        while (current is LocalizedContextWrapper) {
            current = current.baseContext
        }
        return current
    }

    fun resolveLocale(context: Context, language: AppLanguage): Locale {
        return when (language) {
            AppLanguage.SYSTEM -> systemLocale(unwrapBaseContext(context).resources.configuration)
            AppLanguage.ENGLISH -> Locale.ENGLISH
            AppLanguage.SPANISH -> Locale.forLanguageTag("es")
        }
    }

    fun wrapActivityContext(baseContext: Context, language: AppLanguage): Pair<Context, Configuration> {
        val rawBase = unwrapBaseContext(baseContext)
        val baseConfig = rawBase.resources.configuration
        if (language == AppLanguage.SYSTEM) {
            return rawBase to baseConfig
        }
        val targetLocale = resolveLocale(rawBase, language)
        val localizedConfig = Configuration(baseConfig).apply {
            setLocale(targetLocale)
        }
        val localizedResources = rawBase.createConfigurationContext(localizedConfig).resources
        val wrapped = LocalizedContextWrapper(rawBase, localizedResources)
        return wrapped to localizedConfig
    }

    fun wrapServiceContext(baseContext: Context, language: AppLanguage): Context {
        val rawBase = unwrapBaseContext(baseContext)
        if (language == AppLanguage.SYSTEM) return rawBase
        val targetLocale = resolveLocale(rawBase, language)
        val localizedConfig = Configuration(rawBase.resources.configuration).apply {
            setLocale(targetLocale)
        }
        return rawBase.createConfigurationContext(localizedConfig)
    }

    @Suppress("DEPRECATION")
    private fun systemLocale(configuration: Configuration): Locale {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            if (!configuration.locales.isEmpty) configuration.locales[0] else Locale.getDefault()
        } else {
            configuration.locale ?: Locale.getDefault()
        }
    }
}

/**
 * Provides [LocalAppLanguage], [LocalContext] and [LocalConfiguration] for the selected
 * [language]. Must also be invoked inside `Dialog { ... }` windows because Compose's
 * `DialogWrapper` creates a new `AndroidComposeView` that resets `LocalContext` and
 * `LocalConfiguration` back to the host `Activity`'s system locale.
 */
@Composable
fun ProvideAppLocale(
    language: AppLanguage = LocalAppLanguage.current,
    content: @Composable () -> Unit
) {
    val baseContext = LocalContext.current
    val (localizedContext, localizedConfiguration) = remember(baseContext, language) {
        LocaleContextHelper.wrapActivityContext(baseContext, language)
    }
    CompositionLocalProvider(
        LocalAppLanguage provides language,
        LocalContext provides localizedContext,
        LocalConfiguration provides localizedConfiguration,
        content = content
    )
}
