package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class HostTelemetryRepositoryTest {

    @Test
    fun `parses unified CPU RAM and multi-disk telemetry JSON`() {
        val json = """
            {
              "type": "system",
              "cpuPercent": 74,
              "cpuTempC": 68,
              "ramUsedGb": 42.5,
              "ramTotalGb": 64.0,
              "disks": [
                {"drive": "C:", "percent": 82, "usedGb": 820, "totalGb": 1000},
                {"drive": "D:", "percent": 45, "usedGb": 900, "totalGb": 2000}
              ]
            }
        """.trimIndent()

        val parsed = HostTelemetryRepository.parseMetricsJson(json)
        assertNotNull(parsed)
        val sample = parsed!!
        assertEquals(74, sample.cpuPercent)
        assertEquals(68, sample.cpuTempC)
        assertEquals(42.5f, sample.ramUsedGb!!, 0.01f)
        assertEquals(64.0f, sample.ramTotalGb!!, 0.01f)
        val disks = sample.disks!!
        assertEquals(2, disks.size)
        assertEquals("C:", disks[0].drive)
        assertEquals(82, disks[0].percent)
        assertEquals("D:", disks[1].drive)
        assertEquals(45, disks[1].percent)

        HostTelemetryRepository.publishSample(sample)
        val snapshot = HostTelemetryRepository.telemetry.value
        assertEquals(74, snapshot.cpuPercent)
        assertEquals(42.5f, snapshot.ramUsedGb, 0.01f)
        assertEquals(82, snapshot.disks[0].percent)
    }

    @Test
    fun `ignores non-telemetry bridge frames`() {
        val mediaJson = """{"type":"media","title":"Midnight Circuit","isPlaying":true}"""
        assertNull(HostTelemetryRepository.parseMetricsJson(mediaJson))
    }

    @Test
    fun `parses network latency throughput and packet loss and appends pingHistory`() {
        val beforeSize = HostTelemetryRepository.telemetry.value.pingHistory.size
        val json = """
            {
              "type": "system",
              "netDownKbps": 1536.0,
              "netUpKbps": 320.0,
              "pingMs": 48,
              "packetLossPercent": 2
            }
        """.trimIndent()

        val parsed = HostTelemetryRepository.parseMetricsJson(json)
        assertNotNull(parsed)
        val sample = parsed!!
        assertEquals(1536.0f, sample.netDownKbps!!, 0.1f)
        assertEquals(320.0f, sample.netUpKbps!!, 0.1f)
        assertEquals(48, sample.pingMs)
        assertEquals(2, sample.packetLossPercent)

        HostTelemetryRepository.publishSample(sample)
        val snapshot = HostTelemetryRepository.telemetry.value
        assertEquals(48, snapshot.pingMs)
        assertEquals(2, snapshot.packetLossPercent)
        assertEquals(48f, snapshot.pingHistory.last(), 0.01f)
        assertEquals(1536.0f, snapshot.netDownHistory.last(), 0.1f)
        assertEquals(320.0f, snapshot.netUpHistory.last(), 0.1f)
        assertEquals(minOf(30, beforeSize + 1), snapshot.pingHistory.size)
    }
}
