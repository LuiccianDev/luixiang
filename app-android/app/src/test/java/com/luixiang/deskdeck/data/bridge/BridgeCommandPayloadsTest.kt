package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BridgeCommandPayloadsTest {

    @Test
    fun `nextRequestId and baseCommand produce non-empty request metadata`() {
        val reqId = BridgeCommandPayloads.nextRequestId()
        assertEquals(12, reqId.length)
        assertFalse(reqId.contains("-"))

        val base = BridgeCommandPayloads.baseCommand("ping")
        assertEquals("ping", base.getString("type"))
        assertEquals(12, base.getString("requestId").length)
        assertTrue(base.getLong("timestampMs") > 0L)
    }

    @Test
    fun `buildHelloHandshake includes capabilities and adds pairingSessionId only for WIFI_LAN`() {
        val usbCfg = BridgeConfig(mode = ConnectionMode.USB_ADB, pairingSessionId = "sess-123")
        val usbHello = BridgeCommandPayloads.buildHelloHandshake(usbCfg, "1.2")
        assertEquals("hello", usbHello.getString("type"))
        assertEquals("DeskDeck-Android", usbHello.getString("client"))
        assertEquals("1.2", usbHello.getString("protocolVersion"))
        assertEquals("USB_ADB", usbHello.getString("mode"))
        assertEquals(BridgeCapabilities.allV12.size, usbHello.getJSONArray("capabilities").length())
        assertFalse(usbHello.has("pairingSessionId"))

        val wifiCfg = BridgeConfig(mode = ConnectionMode.WIFI_LAN, pairingSessionId = "  sess-456  ")
        val wifiHello = BridgeCommandPayloads.buildHelloHandshake(wifiCfg, "1.2")
        assertEquals("sess-456", wifiHello.getString("pairingSessionId"))

        val wifiBlankSession = BridgeConfig(mode = ConnectionMode.WIFI_LAN, pairingSessionId = "   ")
        assertFalse(BridgeCommandPayloads.buildHelloHandshake(wifiBlankSession, "1.2").has("pairingSessionId"))
    }

    @Test
    fun `audio, brightness, stayAwake, pomodoro, and phoneStatus clamp out-of-range values`() {
        val masterLow = BridgeCommandPayloads.masterAudio(-25, true)
        assertEquals("audio", masterLow.getString("type"))
        assertEquals("master", masterLow.getString("target"))
        assertTrue(masterLow.isNull("channelId"))
        assertEquals(0, masterLow.getInt("volume"))
        assertTrue(masterLow.getBoolean("isMuted"))

        val masterHigh = BridgeCommandPayloads.masterAudio(200, false)
        assertEquals(100, masterHigh.getInt("volume"))

        val appAudio = BridgeCommandPayloads.appAudio("spotify", 150, false)
        assertEquals("app", appAudio.getString("target"))
        assertEquals("spotify", appAudio.getString("channelId"))
        assertEquals(100, appAudio.getInt("volume"))

        val micAudio = BridgeCommandPayloads.micAudio(-5, true)
        assertEquals("mic", micAudio.getString("target"))
        assertEquals(0, micAudio.getInt("volume"))
        assertTrue(micAudio.getBoolean("isMuted"))

        assertEquals(10, BridgeCommandPayloads.brightness(0).getInt("brightnessPercent"))
        assertEquals(100, BridgeCommandPayloads.brightness(180).getInt("brightnessPercent"))

        assertEquals(15, BridgeCommandPayloads.stayAwakeSet(true, 1).getInt("durationMinutes"))
        assertEquals(240, BridgeCommandPayloads.stayAwakeSet(false, 999).getInt("durationMinutes"))

        assertEquals(1, BridgeCommandPayloads.pomodoroControl("start", 0).getInt("durationMinutes"))
        assertEquals(120, BridgeCommandPayloads.pomodoroControl("start", 500).getInt("durationMinutes"))

        assertEquals(0, BridgeCommandPayloads.phoneStatus(-10, false).getInt("batteryPercent"))
        assertEquals(100, BridgeCommandPayloads.phoneStatus(140, true).getInt("batteryPercent"))
    }

    @Test
    fun `builds macro, media, obs, rule, power, process, agent, note, notch, and shelf payloads`() {
        val macro = MacroButton("m1", "Terminal", "terminal", MacroAccent.SLATE, MacroActionType.APP_LAUNCH, "wt.exe")
        val macroJson = BridgeCommandPayloads.macroAction(macro)
        assertEquals("action", macroJson.getString("type"))
        assertEquals("m1", macroJson.getString("id"))
        assertEquals("APP_LAUNCH", macroJson.getString("actionType"))
        assertEquals("wt.exe", macroJson.getString("payload"))

        val mediaNoVal = BridgeCommandPayloads.mediaCommand("play_pause", null)
        assertEquals("play_pause", mediaNoVal.getString("command"))
        assertFalse(mediaNoVal.has("value"))

        val mediaSeek = BridgeCommandPayloads.mediaCommand("seek", 90)
        assertEquals(90, mediaSeek.getInt("value"))

        assertTrue(BridgeCommandPayloads.obsToggle(true).getBoolean("onAir"))

        val rule = BridgeCommandPayloads.ruleToggle("r-1", false)
        assertEquals("r-1", rule.getString("ruleId"))
        assertFalse(rule.getBoolean("active"))

        val outDev = BridgeCommandPayloads.audioOutputDevice("Headphones")
        assertEquals("output_device", outDev.getString("target"))
        assertEquals("Headphones", outDev.getString("outputDevice"))

        val power = BridgeCommandPayloads.power(PcPowerAction.LOCK)
        assertEquals("system_power", power.getString("type"))
        assertEquals(PcPowerAction.LOCK.command, power.getString("action"))

        val profile = BridgeCommandPayloads.powerProfile(PowerProfilePreset.SILENT)
        assertEquals("power_profile", profile.getString("type"))
        assertEquals(PowerProfilePreset.SILENT.wireValue, profile.getString("profile"))

        val kill = BridgeCommandPayloads.killProcess(4242, "chrome.exe")
        assertEquals("process_kill", kill.getString("type"))
        assertEquals(4242, kill.getInt("pid"))
        assertEquals("chrome.exe", kill.getString("name"))

        val agentNullChoice = BridgeCommandPayloads.agentReply("p1", AgentPromptDecision.ALLOW, null)
        assertEquals("agent_reply", agentNullChoice.getString("type"))
        assertEquals("allow", agentNullChoice.getString("decision"))
        assertEquals(JSONObject.NULL, agentNullChoice.get("choiceLabel"))

        val agentWithChoice = BridgeCommandPayloads.agentReply("p2", AgentPromptDecision.CHOICE, "Option A")
        assertEquals("Option A", agentWithChoice.getString("choiceLabel"))

        val note = DeskNote("n1", "Title", "Body", pinned = true, updatedAtMs = 100L)
        val noteJson = BridgeCommandPayloads.noteUpsert(note, deleted = true)
        assertEquals("note_upsert", noteJson.getString("type"))
        assertEquals("n1", noteJson.getString("noteId"))
        assertTrue(noteJson.getBoolean("pinned"))
        assertTrue(noteJson.getBoolean("deleted"))

        val notchNoView = BridgeCommandPayloads.notchControl(NotchControlAction.COLLAPSE, "   ")
        assertEquals("collapse", notchNoView.getString("action"))
        assertFalse(notchNoView.has("viewId"))

        val notchWithView = BridgeCommandPayloads.notchControl(NotchControlAction.OPEN_VIEW, "media")
        assertEquals("media", notchWithView.getString("viewId"))

        val shelf = BridgeCommandPayloads.shelfPush("link", "Docs", "https://example.com")
        assertEquals("shelf_push", shelf.getString("type"))
        assertEquals("link", shelf.getString("kind"))
        assertEquals("Docs", shelf.getString("title"))
        assertEquals("https://example.com", shelf.getString("content"))
    }
}
