package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.BridgeMessageParser
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Cross-platform contract tests verifying that JSON frames emitted by `rust-windows`
 * (Bridge v1.2 `system`, `media`, `brightness`, `power_profile`, `obs`, `devops`, `notify`)
 * parse cleanly through [BridgeMessageParser] and [HostTelemetryRepository].
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BridgeV12ContractTest {

    @Test
    fun `parses full Rust system snapshot including all v1_2 sensors and host control state`() {
        val rustSystemJson = """
            {
              "type": "system",
              "cpuPercent": 42,
              "cpuTempC": 64,
              "cpuModel": "AMD Ryzen 9 7950X",
              "ramPercent": 58,
              "ramUsedGb": 18.6,
              "ramTotalGb": 32.0,
              "gpuPercent": 67,
              "gpuTempC": 71,
              "gpuPowerW": 215,
              "gpuModel": "NVIDIA GeForce RTX 4080",
              "vramUsedGb": 7.4,
              "vramTotalGb": 16.0,
              "netDownKbps": 1245.5,
              "netUpKbps": 312.2,
              "pingMs": 14,
              "packetLossPercent": 0,
              "uptime": "2d 4h 18m",
              "disks": [
                {"drive": "C:", "percent": 68, "usedGb": 680, "totalGb": 1000}
              ],
              "processes": [
                {"pid": 4242, "name": "Code", "cpuPercent": 9.4, "memoryMb": 1120, "category": "Dev"}
              ],
              "batteryPercent": 85,
              "batteryCharging": true,
              "brightnessPercent": 75,
              "powerProfile": "performance",
              "stayAwake": true,
              "mcpListening": false,
              "mcpClients": 0,
              "media": {
                "type": "media",
                "source": "Spotify",
                "title": "Midnight City",
                "artist": "M83",
                "positionSec": 45,
                "durationSec": 243,
                "isPlaying": true,
                "outputDevice": "Headphones (USB DAC)",
                "availableOutputDevices": ["Speakers (Realtek)", "Headphones (USB DAC)"],
                "lyrics": ["Waiting in a car"],
                "activeLyricIndex": 0
              },
              "devPorts": [],
              "sampledAtMs": 1765000000000
            }
        """.trimIndent()

        val sample = HostTelemetryRepository.parseMetricsJson(rustSystemJson)
        assertNotNull(sample)
        sample!!
        assertEquals(42, sample.cpuPercent)
        assertEquals(64, sample.cpuTempC)
        assertEquals("AMD Ryzen 9 7950X", sample.cpuModel)
        assertEquals(67, sample.gpuPercent)
        assertEquals(71, sample.gpuTempC)
        assertEquals(215, sample.gpuPowerW)
        assertEquals("NVIDIA GeForce RTX 4080", sample.gpuModel)
        assertEquals(7.4f, sample.vramUsedGb!!, 0.01f)
        assertEquals(16.0f, sample.vramTotalGb!!, 0.01f)
        assertEquals(1245.5f, sample.netDownKbps!!, 0.1f)
        assertEquals(312.2f, sample.netUpKbps!!, 0.1f)
        assertEquals(14, sample.pingMs)
        assertEquals(0, sample.packetLossPercent)
        assertEquals("2d 4h 18m", sample.uptimeText)
        assertEquals(1, sample.disks!!.size)
        assertEquals("C:", sample.disks!![0].drive)
        assertEquals(1, sample.processes!!.size)
        assertEquals(4242, sample.processes!![0].pid)
        assertEquals("Code", sample.processes!![0].name)
        assertEquals(1120, sample.processes!![0].memoryMb)
        assertEquals(85, sample.hostBatteryPercent)
        assertEquals(true, sample.hostBatteryCharging)

        val parsed = BridgeMessageParser.parse(rustSystemJson, "1.2")
        assertNotNull(parsed)
        val events = parsed!!.events
        assertTrue(events.any { it is BridgeIncomingEvent.SystemUpdate })
        assertTrue(events.any { it is BridgeIncomingEvent.BrightnessUpdate && it.brightnessPercent == 75 })
        assertTrue(
            events.any {
                it is BridgeIncomingEvent.PowerProfileUpdate && it.preset == PowerProfilePreset.PERFORMANCE
            }
        )
    }

    @Test
    fun `parses minimal Rust desktop system snapshot keeping unavailable optional fields null`() {
        val minimalJson = """
            {
              "type": "system",
              "cpuPercent": 12,
              "ramPercent": 30,
              "ramUsedGb": 9.6,
              "ramTotalGb": 32.0,
              "stayAwake": false,
              "mcpListening": false,
              "mcpClients": 0,
              "devPorts": [],
              "sampledAtMs": 1765000000000
            }
        """.trimIndent()

        val sample = HostTelemetryRepository.parseMetricsJson(minimalJson)
        assertNotNull(sample)
        sample!!
        assertEquals(12, sample.cpuPercent)
        assertNull(sample.hostBatteryPercent)
        assertNull(sample.hostBatteryCharging)
        assertNull(sample.gpuTempC)
        assertNull(sample.pingMs)
        assertNull(sample.disks)
        assertNull(sample.processes)
    }

    @Test
    fun `parses Rust media brightness power_profile obs devops and notify frames`() {
        val mediaJson = """
            {
              "type": "media",
              "source": "Spotify",
              "title": "Midnight City",
              "artist": "M83",
              "positionSec": 45,
              "durationSec": 243,
              "isPlaying": true,
              "outputDevice": "Headphones (USB DAC)",
              "availableOutputDevices": ["Speakers (Realtek)", "Headphones (USB DAC)"],
              "lyrics": ["Waiting in a car"],
              "activeLyricIndex": 0
            }
        """.trimIndent()
        val mediaEvent = BridgeMessageParser.parse(mediaJson, "1.2")!!
            .events
            .single() as BridgeIncomingEvent.MediaUpdate
        assertEquals("Spotify", mediaEvent.source)
        assertEquals("Headphones (USB DAC)", mediaEvent.outputDevice)
        assertEquals(
            listOf("Speakers (Realtek)", "Headphones (USB DAC)"),
            mediaEvent.availableOutputDevices
        )

        val brightnessEvent = BridgeMessageParser.parse(
            """{"type":"brightness","brightnessPercent":65}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.BrightnessUpdate
        assertEquals(65, brightnessEvent.brightnessPercent)

        val powerEvent = BridgeMessageParser.parse(
            """{"type":"power_profile","profile":"silent"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.PowerProfileUpdate
        assertEquals(PowerProfilePreset.SILENT, powerEvent.preset)

        val obsEvent = BridgeMessageParser.parse(
            """{"type":"obs","onAir":true,"subtitle":"Recording 1080p"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.OnAirUpdate
        assertTrue(obsEvent.isOnAir)
        assertEquals("Recording 1080p", obsEvent.subtitle)

        val obsOffEvent = BridgeMessageParser.parse(
            """{"type":"obs","onAir":false}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.OnAirUpdate
        assertFalse(obsOffEvent.isOnAir)
        assertNull(obsOffEvent.subtitle)

        val devopsEvent = BridgeMessageParser.parse(
            """{"type":"devops","buildStatus":"passing","buildBranch":"main","deployStatus":"deployed","deployEnv":"prod","roomTempC":23.5,"progressPercent":100}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.BuildUpdate
        assertEquals("passing", devopsEvent.buildStatus)
        assertEquals("main", devopsEvent.buildBranch)
        assertEquals("deployed", devopsEvent.deployStatus)
        assertEquals("prod", devopsEvent.deployEnv)
        assertEquals(23.5f, devopsEvent.roomTempC!!, 0.01f)
        assertEquals(100, devopsEvent.progressPercent)

        val notifyEvent = BridgeMessageParser.parse(
            """{"type":"notify","title":"Deploy Done","body":"v1.2 live","accent":"amber"}""",
            "1.2"
        )!!.events.single() as BridgeIncomingEvent.NotificationReceived
        assertEquals("Deploy Done", notifyEvent.notification.title)
        assertEquals("v1.2 live", notifyEvent.notification.body)
        assertEquals("amber", notifyEvent.notification.accentKey)
    }
}
