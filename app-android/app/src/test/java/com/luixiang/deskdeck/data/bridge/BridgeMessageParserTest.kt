package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BridgeMessageParserTest {

    @Test
    fun `returns null for invalid JSON or unknown frame type`() {
        assertNull(BridgeMessageParser.parse("not-json", "1.2"))
        assertNull(BridgeMessageParser.parse("""{"type":"unknown_frame"}""", "1.2"))
        assertNull(BridgeMessageParser.parse("""{}""", "1.2"))
    }

    @Test
    fun `parses hello_ack for v1_2 explicit capabilities, default v1_2, and v1_1`() {
        val explicit = BridgeMessageParser.parse(
            """
            {
              "type": "hello_ack",
              "data": {
                "serverName": "Workstation",
                "version": "1.2.0",
                "protocolVersion": "1.2",
                "bindMode": "usb",
                "notchStyle": "notch",
                "enabledCapabilities": ["system_stats", "audio_mixer"]
              }
            }
            """.trimIndent(),
            defaultProtocolVersion = "1.2"
        )
        assertNotNull(explicit)
        assertEquals("1.2", explicit!!.negotiatedProtocolVersion)
        assertEquals(setOf("system_stats", "audio_mixer"), explicit.resolvedCapabilities)
        val helloEvent = explicit.events.single() as BridgeIncomingEvent.HelloAck
        assertEquals("Workstation", helloEvent.serverName)
        assertEquals("1.2.0", helloEvent.serverVersion)
        assertEquals("usb", helloEvent.bindMode)
        assertEquals("notch", helloEvent.notchStyle)

        val defaultCaps = BridgeMessageParser.parse(
            """{"type":"hello_ack","pcName":"FallbackPC"}""",
            defaultProtocolVersion = "1.2"
        )!!
        assertEquals("1.2", defaultCaps.negotiatedProtocolVersion)
        assertEquals(BridgeCapabilities.allV12.toSet(), defaultCaps.resolvedCapabilities)
        assertEquals("FallbackPC", (defaultCaps.events.single() as BridgeIncomingEvent.HelloAck).serverName)

        val v11 = BridgeMessageParser.parse(
            """{"type":"hello_ack","protocolVersion":"1.1","enabledCapabilities":["system_stats"]}""",
            defaultProtocolVersion = "1.2"
        )!!
        assertEquals("1.1", v11.negotiatedProtocolVersion)
        assertEquals(emptySet<String>(), v11.resolvedCapabilities)
    }

    @Test
    fun `parses ack frames for both ok and rejected outcomes`() {
        val okParsed = BridgeMessageParser.parse(
            """{"type":"ack","data":{"requestId":"r1","commandType":"media","ok":true,"message":"Done","timestampMs":12345}}""",
            "1.2"
        )!!
        val okAck = okParsed.lastCommandAck!!
        assertEquals("r1", okAck.requestId)
        assertEquals("media", okAck.commandType)
        assertTrue(okAck.ok)
        assertEquals("Done", okAck.message)
        assertEquals(12345L, okAck.timestampMs)

        val rejectedParsed = BridgeMessageParser.parse(
            """{"type":"ack","requestId":"r2","command":"system_power","ok":false}""",
            "1.2"
        )!!
        val rejAck = rejectedParsed.lastCommandAck!!
        assertEquals("r2", rejAck.requestId)
        assertEquals("system_power", rejAck.commandType)
        assertFalse(rejAck.ok)
        assertEquals("Rejected", rejAck.message)
    }

    @Test
    fun `parses system and telemetry frames including embedded brightness and powerProfile`() {
        val parsed = BridgeMessageParser.parse(
            """
            {
              "type": "telemetry",
              "data": {
                "cpuPercent": 55,
                "cpuTempC": 62,
                "ramUsedGb": 16.5,
                "ramTotalGb": 32.0,
                "brightnessPercent": 5,
                "powerProfile": "silent"
              }
            }
            """.trimIndent(),
            "1.2"
        )!!

        assertEquals(3, parsed.events.size)
        val sys = parsed.events[0] as BridgeIncomingEvent.SystemUpdate
        assertEquals(55, sys.cpuPercent)
        assertEquals(62, sys.cpuTempC)
        assertEquals(16.5f, sys.ramUsedGb!!, 0.01f)
        val brightness = parsed.events[1] as BridgeIncomingEvent.BrightnessUpdate
        assertEquals(10, brightness.brightnessPercent)
        val power = parsed.events[2] as BridgeIncomingEvent.PowerProfileUpdate
        assertEquals(PowerProfilePreset.SILENT, power.preset)
    }

    @Test
    fun `parses audio mixer frames with channel filtering, fallback names, and clamping`() {
        val parsed = BridgeMessageParser.parse(
            """
            {
              "type": "audioMixer",
              "data": {
                "micVolume": 140,
                "micMuted": true,
                "channels": [
                  {"id": "", "appName": "Ignored"},
                  {"id": "spotify", "appName": "Spotify", "iconKey": "", "volume": -10, "isMuted": true},
                  {"id": "discord", "name": "Discord", "iconKey": "chat", "volume": 125, "muted": false},
                  {"id": "raw_id", "volume": 60}
                ]
              }
            }
            """.trimIndent(),
            "1.2"
        )!!

        val audio = parsed.events.single() as BridgeIncomingEvent.AudioMixerUpdate
        assertEquals(100, audio.micVolumePercent)
        assertEquals(true, audio.isMicMuted)
        val channels = audio.channels!!
        assertEquals(3, channels.size)
        assertEquals("Spotify", channels[0].appName)
        assertEquals("music", channels[0].iconKey)
        assertEquals(0, channels[0].volumePercent)
        assertTrue(channels[0].isMuted)
        assertEquals("Discord", channels[1].appName)
        assertEquals("chat", channels[1].iconKey)
        assertEquals(100, channels[1].volumePercent)
        assertFalse(channels[1].isMuted)
        assertEquals("raw_id", channels[2].appName)
        assertEquals(60, channels[2].volumePercent)
    }

    @Test
    fun `parses brightness and power_profile frames and returns null when required fields missing`() {
        val b1 = BridgeMessageParser.parse("""{"type":"brightness","brightness":150}""", "1.2")!!
        assertEquals(100, (b1.events.single() as BridgeIncomingEvent.BrightnessUpdate).brightnessPercent)

        val b2 = BridgeMessageParser.parse("""{"type":"system_brightness","data":{"brightnessPercent":2}}""", "1.2")!!
        assertEquals(10, (b2.events.single() as BridgeIncomingEvent.BrightnessUpdate).brightnessPercent)

        assertNull(BridgeMessageParser.parse("""{"type":"brightness"}""", "1.2"))

        val p1 = BridgeMessageParser.parse("""{"type":"power_profile","profile":"gaming"}""", "1.2")!!
        assertEquals(PowerProfilePreset.GAMING, (p1.events.single() as BridgeIncomingEvent.PowerProfileUpdate).preset)

        val p2 = BridgeMessageParser.parse("""{"type":"system_power_profile","data":{"powerProfile":"performance"}}""", "1.2")!!
        assertEquals(PowerProfilePreset.PERFORMANCE, (p2.events.single() as BridgeIncomingEvent.PowerProfileUpdate).preset)

        assertNull(BridgeMessageParser.parse("""{"type":"power_profile","profile":"invalid_preset"}""", "1.2"))
    }

    @Test
    fun `parses media frames including lyrics, output devices, and blank albumArtUrl`() {
        val parsed = BridgeMessageParser.parse(
            """
            {
              "type": "media",
              "data": {
                "source": "Spotify",
                "title": "Midnight Circuit",
                "artist": "Neon Harbor",
                "albumArtUrl": "",
                "positionSec": 45,
                "durationSec": 210,
                "isPlaying": true,
                "volume": 72,
                "muted": false,
                "outputDevice": "Studio Monitors",
                "availableOutputDevices": ["Studio Monitors", "Headphones"],
                "lyrics": ["Line 1", "Line 2"],
                "activeLyricIndex": 1
              }
            }
            """.trimIndent(),
            "1.2"
        )!!

        val media = parsed.events.single() as BridgeIncomingEvent.MediaUpdate
        assertEquals("Spotify", media.source)
        assertEquals("Midnight Circuit", media.title)
        assertEquals("Neon Harbor", media.artist)
        assertEquals("", media.albumArtUrl)
        assertEquals(45, media.positionSec)
        assertEquals(210, media.durationSec)
        assertEquals(true, media.isPlaying)
        assertEquals(72, media.volume)
        assertEquals(false, media.isMuted)
        assertEquals("Studio Monitors", media.outputDevice)
        assertEquals(listOf("Studio Monitors", "Headphones"), media.availableOutputDevices)
        assertEquals(listOf("Line 1", "Line 2"), media.lyrics)
        assertEquals(1, media.activeLyricIndex)
    }

    @Test
    fun `parses agent_prompt and agent_prompt_resolved frames`() {
        assertNull(BridgeMessageParser.parse("""{"type":"agent_prompt"}""", "1.2"))
        assertNull(BridgeMessageParser.parse("""{"type":"agent_prompt_resolved"}""", "1.2"))

        val promptMsg = BridgeMessageParser.parse(
            """
            {
              "type": "agent_prompt",
              "data": {
                "promptId": "p-99",
                "kind": "choice",
                "clientName": "Claude Code",
                "signerVerified": true,
                "isScriptRunner": false,
                "title": "Run tests?",
                "detail": "Execute unit suite",
                "commandPreview": "./gradlew test",
                "choices": ["Allow", "Deny"],
                "remainingSec": 999
              }
            }
            """.trimIndent(),
            "1.2"
        )!!
        val prompt = (promptMsg.events.single() as BridgeIncomingEvent.AgentPromptReceived).prompt
        assertEquals("p-99", prompt.promptId)
        assertEquals(AgentPromptKind.CHOICE, prompt.kind)
        assertEquals("Claude Code", prompt.clientName)
        assertTrue(prompt.signerVerified)
        assertEquals(600, prompt.remainingSec)
        assertEquals(listOf("Allow", "Deny"), prompt.choices)

        val resolvedMsg = BridgeMessageParser.parse(
            """{"type":"agent_prompt_resolved","data":{"promptId":"p-99","resolution":"expired"}}""",
            "1.2"
        )!!
        val resolved = resolvedMsg.events.single() as BridgeIncomingEvent.AgentPromptResolved
        assertEquals("p-99", resolved.promptId)
        assertEquals("expired", resolved.resolution)
    }

    @Test
    fun `parses notes_sync, stay_awake, pomodoro, obs, devops, and notify frames`() {
        val notesMsg = BridgeMessageParser.parse(
            """
            {
              "type": "notes_sync",
              "data": {
                "notes": [
                  {"noteId": "n1", "title": "Standup", "body": "Ship tests", "pinned": true, "updatedAtMs": 5000},
                  {"title": "Missing ID"}
                ]
              }
            }
            """.trimIndent(),
            "1.2"
        )!!
        val notes = (notesMsg.events.single() as BridgeIncomingEvent.NotesSynced).notes
        assertEquals(1, notes.size)
        assertEquals("n1", notes[0].noteId)
        assertTrue(notes[0].pinned)

        val stayAwake = BridgeMessageParser.parse(
            """{"type":"stay_awake_state","enabled":true,"durationMinutes":60,"remainingSeconds":3500}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.StayAwakeUpdate
        assertTrue(stayAwake.enabled)
        assertEquals(60, stayAwake.durationMinutes)
        assertEquals(3500, stayAwake.remainingSeconds)

        val pomodoro = BridgeMessageParser.parse(
            """{"type":"pomodoro_state","isRunning":true,"remainingSeconds":1200,"totalSeconds":1500,"modeLabel":"Focus"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.PomodoroUpdate
        assertEquals(true, pomodoro.isRunning)
        assertEquals(1200, pomodoro.remainingSeconds)
        assertEquals(1500, pomodoro.totalSeconds)
        assertEquals("Focus", pomodoro.modeLabel)

        val obs = BridgeMessageParser.parse(
            """{"type":"obs","onAir":true,"subtitle":"Recording 60fps"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.OnAirUpdate
        assertTrue(obs.isOnAir)
        assertEquals("Recording 60fps", obs.subtitle)

        val devops = BridgeMessageParser.parse(
            """{"type":"devops","buildStatus":"passing","buildBranch":"main","deployStatus":"ready","deployEnv":"prod","roomTempC":23.5,"progressPercent":100}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.BuildUpdate
        assertEquals("passing", devops.buildStatus)
        assertEquals("main", devops.buildBranch)
        assertEquals("ready", devops.deployStatus)
        assertEquals("prod", devops.deployEnv)
        assertEquals(23.5f, devops.roomTempC!!, 0.01f)
        assertEquals(100, devops.progressPercent)

        val notify = BridgeMessageParser.parse(
            """{"type":"notification","title":"Build Done","body":"All green","accent":"amber"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.NotificationReceived
        assertEquals("Build Done", notify.notification.title)
        assertEquals("All green", notify.notification.body)
        assertEquals("amber", notify.notification.accentKey)
    }
}
