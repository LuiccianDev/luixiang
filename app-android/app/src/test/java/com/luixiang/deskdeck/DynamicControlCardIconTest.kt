package com.luixiang.deskdeck

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.storage.CustomIconStorage
import com.luixiang.deskdeck.data.storage.CustomImageValidationResult
import com.luixiang.deskdeck.ui.components.ControlCardIconSpec
import com.luixiang.deskdeck.ui.components.DynamicControlCardIcon
import com.luixiang.deskdeck.ui.components.MaterialIconCatalog
import com.luixiang.deskdeck.ui.components.MaterialIconCategory
import com.luixiang.deskdeck.ui.components.resolveControlCardIconSpec
import com.luixiang.deskdeck.ui.modals.MacroEditorDialog
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DynamicControlCardIconTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun materialIconCatalog_filtersByKeywordAndCategoryAndPreservesLegacyAliases() {
        val searchResults = MaterialIconCatalog.filter(query = "vscode")
        assertTrue(searchResults.any { it.key == "code" })
        assertTrue(MaterialIconCatalog.filter(query = "warp").any { it.key == "warp" })
        assertTrue(MaterialIconCatalog.filter(query = "antigravity").any { it.key == "antigravity" })
        assertTrue(MaterialIconCatalog.filter(query = "whatsapp").any { it.key == "whatsapp" })

        val studioResults = MaterialIconCatalog.filter(
            query = "",
            category = MaterialIconCategory.STUDIO_COMMS
        )
        assertTrue(studioResults.isNotEmpty())
        assertTrue(studioResults.all { it.category == MaterialIconCategory.STUDIO_COMMS })

        val emptyResults = MaterialIconCatalog.filter(query = "nonexistent_icon_xyz")
        assertTrue(emptyResults.isEmpty())

        // Legacy key aliases must resolve cleanly to their respective icons
        assertEquals(
            MaterialIconCatalog.iconForKey("browser"),
            MaterialIconCatalog.iconForKey("globe")
        )
        assertEquals(
            MaterialIconCatalog.iconForKey("mute"),
            MaterialIconCatalog.iconForKey("volume_off")
        )
        assertNotNull(MaterialIconCatalog.iconForKey("screen_off"))
    }

    @Test
    fun customIconStorage_validatesSafeSourcesAndBlocksUnsafeSchemesOrTraversal() {
        val validHttps = CustomIconStorage.validateCustomImageSource("https://cdn.example.com/icons/obs.png")
        assertTrue(validHttps is CustomImageValidationResult.Valid)

        val validLanHttp = CustomIconStorage.validateCustomImageSource("http://192.168.1.42:8765/icons/mic.png")
        assertTrue(validLanHttp is CustomImageValidationResult.Valid)

        val validLoopbackHttp = CustomIconStorage.validateCustomImageSource("http://127.0.0.1:8765/icon.png")
        assertTrue(validLoopbackHttp is CustomImageValidationResult.Valid)

        val validLocal = CustomIconStorage.validateCustomImageSource("local_icon:icon_a1b2c3d4.png")
        assertTrue(validLocal is CustomImageValidationResult.Valid && validLocal.isLocalFile)

        // Unsafe / disallowed inputs
        val blockedInputs = listOf(
            null,
            "",
            "   ",
            "javascript:alert(1)",
            "data:image/png;base64,iVBORw0KGgo=",
            "file:///etc/passwd",
            "local_icon:../secret.png",
            "local_icon:sub/dir.png",
            "http://public.example.com/icon.png"
        )
        blockedInputs.forEach { bad ->
            val res = CustomIconStorage.validateCustomImageSource(bad)
            assertTrue("Expected invalid result for '$bad'", res is CustomImageValidationResult.Invalid)
        }
    }

    @Test
    fun resolveControlCardIconSpec_returnsCustomImageForValidUrlAndFallsBackToMaterialForInvalid() {
        val validSpec = resolveControlCardIconSpec(
            iconKey = "video",
            customImageUri = "https://example.com/obs.png"
        )
        assertTrue(validSpec is ControlCardIconSpec.CustomImage)
        val customSpec = validSpec as ControlCardIconSpec.CustomImage
        assertEquals("https://example.com/obs.png", customSpec.imageSource)
        assertEquals("video", customSpec.fallbackIconKey)

        val fallbackFromNull = resolveControlCardIconSpec(iconKey = "mic", customImageUri = null)
        assertEquals(ControlCardIconSpec.MaterialIcon("mic"), fallbackFromNull)

        val fallbackFromInvalid = resolveControlCardIconSpec(
            iconKey = "mic",
            customImageUri = "javascript:alert(1)"
        )
        assertEquals(ControlCardIconSpec.MaterialIcon("mic"), fallbackFromInvalid)
    }

    @Test
    fun dynamicControlCardIcon_rendersMaterialAndCustomImageBadges() {
        composeRule.setContent {
            DeskDeckTheme {
                DynamicControlCardIcon(
                    iconKey = "rocket",
                    customImageUri = null,
                    iconTint = Color.Cyan,
                    badgeContainerColor = Color.DarkGray,
                    contentDescription = "Deploy"
                )
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dynamic_material_icon_badge")).assertIsDisplayed()
    }

    @Test
    fun dynamicControlCardIcon_rendersRoundedBadgeForValidCustomImageUrl() {
        composeRule.setContent {
            DeskDeckTheme {
                DynamicControlCardIcon(
                    iconKey = "video",
                    customImageUri = "https://example.com/stream.png",
                    iconTint = Color.Cyan,
                    badgeContainerColor = Color.DarkGray,
                    contentDescription = "OBS Scene"
                )
            }
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("dynamic_custom_image_badge")).assertIsDisplayed()
    }

    @Test
    fun macroEditorDialog_supportsMaterialSearchUrlValidationAndSavingCustomImage() {
        var savedMacro: MacroButton? = null

        composeRule.setContent {
            DeskDeckTheme {
                MacroEditorDialog(
                    initialMacro = null,
                    onDismiss = {},
                    onSave = { savedMacro = it },
                    onDelete = null
                )
            }
        }
        composeRule.waitForIdle()

        // Search Material Icons and select "rocket" as fallback / icon key
        composeRule.onNode(hasTestTag("icon_search_input")).performScrollTo().performTextInput("rocket")
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("icon_option_rocket")).performScrollTo().performClick()
        composeRule.waitForIdle()

        // Switch to Custom Image tab
        composeRule.onNode(hasTestTag("icon_mode_custom")).performScrollTo().performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("icon_pick_gallery_btn")).performScrollTo().assertIsDisplayed()

        // Enter unsafe URL -> shows error and disables Save button
        composeRule.onNode(hasTestTag("icon_url_input")).performScrollTo().performTextInput("javascript:alert(1)")
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("icon_url_error")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("save_macro_btn")).performScrollTo().assertIsNotEnabled()

        // Replace with valid HTTPS URL -> shows valid badge and enables Save button
        composeRule.onNode(hasTestTag("icon_url_input")).performScrollTo().performTextClearance()
        composeRule.onNode(hasTestTag("icon_url_input")).performTextInput("https://example.com/stream.png")
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("icon_url_valid_badge")).performScrollTo().assertIsDisplayed()
        composeRule.onNode(hasTestTag("save_macro_btn")).performScrollTo().assertIsEnabled()

        // Save and verify resulting MacroButton retains both iconKey fallback and customImageUri
        composeRule.onNode(hasTestTag("save_macro_btn")).performClick()
        composeRule.waitForIdle()

        assertNotNull(savedMacro)
        assertEquals("rocket", savedMacro?.iconKey)
        assertEquals("https://example.com/stream.png", savedMacro?.customImageUri)
    }
}
