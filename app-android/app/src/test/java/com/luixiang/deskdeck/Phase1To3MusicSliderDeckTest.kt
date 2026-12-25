package com.luixiang.deskdeck

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.ui.pages.MusicFocusOverlay
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.CoalescingSliderDispatcher
import com.luixiang.deskdeck.viewmodel.SliderOptimisticGuard
import com.luixiang.deskdeck.viewmodel.computeActivePages
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class Phase1To3MusicSliderDeckTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun sliderOptimisticGuard_locksDuringWindowAndReleasesAfter() {
        var now = 1_000L
        val guard = SliderOptimisticGuard(lockWindowMs = 600L, nowMs = { now })

        assertFalse(guard.isLocked(SliderOptimisticGuard.KEY_MASTER_VOLUME))
        guard.markLocalChange(SliderOptimisticGuard.KEY_MASTER_VOLUME)
        assertTrue(guard.isLocked(SliderOptimisticGuard.KEY_MASTER_VOLUME))

        now += 599L
        assertTrue(guard.isLocked(SliderOptimisticGuard.KEY_MASTER_VOLUME))

        now += 1L
        assertFalse(guard.isLocked(SliderOptimisticGuard.KEY_MASTER_VOLUME))
    }

    @Test(timeout = 5_000L)
    fun coalescingSliderDispatcher_coalescesBurstAndFlushesFinalValue() = runBlocking {
        val dispatched = mutableListOf<Int>()
        val dispatcher = CoalescingSliderDispatcher(scope = this, throttleMs = 40L)

        for (v in 50..70) {
            dispatcher.submit(SliderOptimisticGuard.KEY_MASTER_VOLUME) {
                dispatched.add(v)
            }
        }
        delay(120L)

        assertTrue("Expected coalesced sends (< 6), got ${dispatched.size}", dispatched.size < 6)
        assertEquals(70, dispatched.last())
    }

    @Test
    fun computeActivePages_excludesToolkitPage() {
        val pages = computeActivePages(
            enabledPageNames = DeskPageId.entries.map { it.name },
            connectionStatus = ConnectionStatus.CONNECTED,
            hasCapability = { true }
        )
        assertFalse(pages.contains(DeskPageId.PRODUCTIVITY))
        assertTrue(pages.contains(DeskPageId.HOME))
        assertTrue(pages.contains(DeskPageId.MUSIC))
        assertEquals(DeskPageId.MUSIC, pages[1])
        assertTrue(pages.contains(DeskPageId.NOTES))
    }

    @Test
    fun defaultGamingMacros_excludesGameBar() {
        assertFalse(DefaultDeskData.gamingMacros.any { it.label.equals("Game Bar", ignoreCase = true) })
        assertTrue(DefaultDeskData.gamingMacros.any { it.payload == "steam" })
        assertTrue(DefaultDeskData.gamingMacros.any { it.payload == "discord" })
        assertTrue(DefaultDeskData.gamingMacros.any { it.payload == "spotify" })
    }

    @Test
    fun musicFocusOverlay_rendersTrackAndHandlesBackAndNoLyricsState() {
        var closed = false
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 412.dp, height = 860.dp)) {
                    MusicFocusOverlay(
                        media = MediaState(
                            title = "Midnight Circuit",
                            artist = "Neon Harbor",
                            source = "Spotify",
                            lyrics = emptyList()
                        ),
                        showLyricsSupport = true,
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onSeek = {},
                        onVolumeChange = {},
                        onToggleMute = {},
                        onSelectOutputDevice = {},
                        onClose = { closed = true }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("music_focus_overlay")).assertIsDisplayed()
        composeRule.onNodeWithText("Midnight Circuit").assertIsDisplayed()
        composeRule.onNode(hasTestTag("music_focus_lyrics_toggle_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("music_focus_no_lyrics")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("music_focus_back_btn")).assertDoesNotExist()
        assertFalse(closed)
    }

    @Test
    fun musicFocusOverlay_rendersLiveLyricsWhenPresent() {
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 412.dp, height = 860.dp)) {
                    MusicFocusOverlay(
                        media = MediaState(
                            title = "Glass Horizon",
                            artist = "Kestrel Drive",
                            source = "Spotify",
                            positionSec = 25,
                            durationSec = 200,
                            lyrics = listOf(
                                "First line in the night",
                                "Second active line glowing"
                            ),
                            activeLyricIndex = 1
                        ),
                        showLyricsSupport = true,
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onSeek = {},
                        onVolumeChange = {},
                        onToggleMute = {},
                        onSelectOutputDevice = {},
                        onClose = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("music_focus_lyrics_toggle_btn")).performClick()
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("music_focus_lyrics_list")).assertIsDisplayed()
        composeRule.onNodeWithText("Second active line glowing").assertIsDisplayed()
    }

    @Test
    fun musicFocusOverlay_exposesInlineVolumeSliderAndMuteToggle() {
        var lastVolume = -1
        var muteToggled = false
        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 412.dp, height = 860.dp)) {
                    MusicFocusOverlay(
                        media = MediaState(
                            title = "Midnight Circuit",
                            artist = "Neon Harbor",
                            source = "Spotify",
                            volume = 42,
                            isMuted = false,
                            outputDevice = "Windows Studio Speakers",
                            availableOutputDevices = listOf("Windows Studio Speakers", "Headphones")
                        ),
                        showLyricsSupport = true,
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onSeek = {},
                        onVolumeChange = { lastVolume = it },
                        onToggleMute = { muteToggled = true },
                        onSelectOutputDevice = {},
                        onClose = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("music_focus_volume_slider")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("music_focus_mute_btn")).assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        assertTrue(muteToggled)

        composeRule.onNode(hasTestTag("music_focus_volume_slider")).performTouchInput {
            click(Offset(width * 0.75f, height * 0.5f))
        }
        composeRule.waitForIdle()
        assertTrue("Expected updated volume >= 60, got $lastVolume", lastVolume >= 60)
    }
}
