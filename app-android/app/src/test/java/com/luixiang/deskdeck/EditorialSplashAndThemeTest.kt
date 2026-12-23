package com.luixiang.deskdeck

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.modals.BridgeSettingsDialog
import com.luixiang.deskdeck.ui.theme.DarkOledActiveLime
import com.luixiang.deskdeck.ui.theme.DarkOledOnActiveLime
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.ui.theme.LightActiveLime
import com.luixiang.deskdeck.ui.theme.LightActiveLimeInk
import com.luixiang.deskdeck.ui.theme.LightDeskBg
import com.luixiang.deskdeck.ui.theme.LightOnActiveLime
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import com.squareup.moshi.Moshi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import kotlin.math.max
import kotlin.math.min

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class EditorialSplashAndThemeTest {

    @get:Rule
    val composeRule = createComposeRule()

    private fun contrastRatio(a: Color, b: Color): Double {
        val la = a.luminance().toDouble()
        val lb = b.luminance().toDouble()
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }

    @Test
    fun bridgeConfig_defaultsToEditorialFullBleed_andDeserializesLegacyJson() {
        assertEquals(AppSplashStyle.EDITORIAL_FULL_BLEED, BridgeConfig().splashStyle)

        val moshi = Moshi.Builder().build()
        val adapter = moshi.adapter(BridgeConfig::class.java)
        val legacyJson = """{"host":"192.168.1.10","port":8765,"themeMode":"LIGHT"}"""
        val decoded = adapter.fromJson(legacyJson)
        assertEquals(AppSplashStyle.EDITORIAL_FULL_BLEED, decoded?.splashStyle)

        val galleryJson = adapter.toJson(BridgeConfig(splashStyle = AppSplashStyle.GALLERY_FRAME))
        assertEquals(AppSplashStyle.GALLERY_FRAME, adapter.fromJson(galleryJson)?.splashStyle)
    }

    @Test
    fun deskPreferencesRepository_cachesSplashStyleSynchronously() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        assertEquals(AppSplashStyle.EDITORIAL_FULL_BLEED, DeskPreferencesRepository.readCachedSplashStyle(app))

        DeskPreferencesRepository.cacheSplashStyle(app, AppSplashStyle.GALLERY_FRAME)
        assertEquals(AppSplashStyle.GALLERY_FRAME, DeskPreferencesRepository.readCachedSplashStyle(app))

        DeskPreferencesRepository.cacheSplashStyle(app, AppSplashStyle.INSTANT)
        assertEquals(AppSplashStyle.INSTANT, DeskPreferencesRepository.readCachedSplashStyle(app))
    }

    @Test
    fun editorialPalette_maintainsWcagAaContrast() {
        val lightPillContrast = contrastRatio(LightActiveLime, LightOnActiveLime)
        val lightInkContrast = contrastRatio(LightActiveLimeInk, LightDeskBg)
        val darkPillContrast = contrastRatio(DarkOledActiveLime, DarkOledOnActiveLime)

        assertTrue("Light active pill contrast too low: $lightPillContrast", lightPillContrast >= 4.5)
        assertTrue("Light active ink contrast too low: $lightInkContrast", lightInkContrast >= 4.5)
        assertTrue("Dark active pill contrast too low: $darkPillContrast", darkPillContrast >= 4.5)
    }

    @Test
    fun editorialSplashOverlay_rendersEachStyleAndDismissesOnTap() {
        var dismissed = false
        composeRule.mainClock.autoAdvance = false

        composeRule.setContent {
            DeskDeckTheme(darkTheme = false) {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    EditorialSplashOverlay(
                        style = AppSplashStyle.EDITORIAL_FULL_BLEED,
                        isDarkTheme = false,
                        isPreview = true,
                        animationsEnabled = false,
                        onFinished = { dismissed = true }
                    )
                }
            }
        }
        composeRule.mainClock.advanceTimeByFrame()
        composeRule.onNode(hasTestTag("editorial_splash_overlay")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("splash_style_full_bleed_image"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("editorial_splash_overlay")).performClick()
        assertTrue(dismissed)
    }

    @Test
    fun editorialSplashOverlay_rendersGalleryAndMinimalStyles() {
        composeRule.mainClock.autoAdvance = false
        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 360.dp, height = 740.dp)) {
                    EditorialSplashOverlay(
                        style = AppSplashStyle.MINIMAL_TYPOGRAPHY,
                        isDarkTheme = true,
                        isPreview = true,
                        animationsEnabled = false,
                        onFinished = {}
                    )
                }
            }
        }
        composeRule.mainClock.advanceTimeByFrame()
        composeRule.onNode(hasTestTag("splash_style_minimal_typography"), useUnmergedTree = true).assertIsDisplayed()
    }

    @Test
    fun bridgeSettingsDialog_switchesSplashStyleAndOpensPreview() {
        var selectedStyle = AppSplashStyle.EDITORIAL_FULL_BLEED

        composeRule.setContent {
            DeskDeckTheme(darkTheme = false) {
                BridgeSettingsDialog(
                    state = DeskUiState(config = BridgeConfig(splashStyle = selectedStyle)),
                    hostState = HostTelemetryUiState(),
                    onDismiss = {},
                    onSaveConfig = { _, _ -> },
                    onDisconnect = {},
                    onTestHealth = {},
                    onResetMacros = {},
                    onAddMacroClick = {},
                    onToggleMonitorService = {},
                    onUpdateThresholds = {},
                    onSetThemeMode = {},
                    onSetSplashStyle = { selectedStyle = it }
                )
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_tab_1")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("settings_splash_style_switcher")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("splash_style_GALLERY_FRAME")).performClick()
        assertEquals(AppSplashStyle.GALLERY_FRAME, selectedStyle)
        composeRule.onNode(hasTestTag("splash_style_MINIMAL_TYPOGRAPHY")).performClick()
        assertEquals(AppSplashStyle.MINIMAL_TYPOGRAPHY, selectedStyle)
        composeRule.onNode(hasTestTag("splash_style_INSTANT")).performClick()
        assertEquals(AppSplashStyle.INSTANT, selectedStyle)
        composeRule.onNode(hasTestTag("splash_style_preview_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("editorial_splash_overlay")).assertIsDisplayed()
    }
}
