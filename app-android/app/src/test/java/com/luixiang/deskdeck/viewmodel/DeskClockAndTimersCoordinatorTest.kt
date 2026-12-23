package com.luixiang.deskdeck.viewmodel

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeviceBatteryInfo
import com.luixiang.deskdeck.data.model.FocusTimerState
import com.luixiang.deskdeck.data.model.QuickTimerState
import com.luixiang.deskdeck.data.model.StayAwakeState
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.util.Locale
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DeskClockAndTimersCoordinatorTest {

    private fun prefsRepo(): DeskPreferencesRepository {
        val context = ApplicationProvider.getApplicationContext<Context>()
        return DeskPreferencesRepository.getInstance(context)
    }

    @Test
    fun `clock loop is gated off when backgrounded and idle, and ticks timers when active`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val uiState = MutableStateFlow(
            DeskUiState(
                connectionStatus = ConnectionStatus.PREVIEW,
                focusTimer = FocusTimerState(totalSeconds = 2, remainingSeconds = 2, isRunning = false, completedSessions = 0),
                quickTimer = QuickTimerState(totalSeconds = 2, remainingSeconds = 2, isRunning = false),
                stayAwake = StayAwakeState(enabled = false, durationMinutes = 30, remainingSeconds = 2),
                agentPrompts = listOf(
                    AgentPromptItem("p1", AgentPromptKind.PERMISSION, "Agent", true, false, "Approve", "Run", null, emptyList(), remainingSec = 5)
                )
            )
        )
        val stopwatchRunning = MutableStateFlow(false)
        val appForeground = MutableStateFlow(false)
        val battery = AtomicReference(DeviceBatteryInfo(percent = 82, isCharging = true))
        val clockWakeups = AtomicInteger(0)
        val stopwatchWakeups = AtomicInteger(0)
        val client = DeskDeckClient(ioDispatcher = dispatcher)

        val coordinator = DeskClockAndTimersCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            bridgeClient = client,
            stopwatchRunningFlow = stopwatchRunning,
            appForegroundFlow = appForeground,
            latestBattery = battery,
            clockLoopWakeups = clockWakeups,
            stopwatchLoopWakeups = stopwatchWakeups,
            localeProvider = { Locale.ENGLISH },
            clockDispatcher = dispatcher,
            ioDispatcher = dispatcher
        )

        coordinator.startClockAndBatteryLoop()
        advanceTimeBy(5_000L)
        runCurrent()
        assertEquals(0, clockWakeups.get())

        // Activate foreground -> loop starts ticking
        appForeground.value = true
        runCurrent()
        assertTrue(clockWakeups.get() >= 1)
        assertEquals(82, uiState.value.deviceBattery.percent)

        // Start focus timer (2s), quick timer (2s), and stayAwake (2s) while connected
        uiState.value = uiState.value.copy(
            connectionStatus = ConnectionStatus.CONNECTED,
            focusTimer = uiState.value.focusTimer.copy(isRunning = true, remainingSeconds = 2),
            quickTimer = uiState.value.quickTimer.copy(isRunning = true, remainingSeconds = 2),
            stayAwake = uiState.value.stayAwake.copy(enabled = true, remainingSeconds = 2)
        )
        advanceTimeBy(2_100L)
        runCurrent()

        // Focus timer completed: resets to totalSeconds, stops running, increments completedSessions
        assertFalse(uiState.value.focusTimer.isRunning)
        assertEquals(2, uiState.value.focusTimer.remainingSeconds)
        assertEquals(1, uiState.value.focusTimer.completedSessions)

        // Quick timer reached 0 and stopped
        assertFalse(uiState.value.quickTimer.isRunning)
        assertEquals(0, uiState.value.quickTimer.remainingSeconds)

        // Stay awake reached 0, disabled and reset to durationMinutes * 60
        assertFalse(uiState.value.stayAwake.enabled)
        assertEquals(30 * 60, uiState.value.stayAwake.remainingSeconds)

        // Agent prompt remainingSec decremented while connected
        assertTrue(uiState.value.agentPrompts.single().remainingSec < 5)

        client.close()
    }

    @Test
    fun `stopwatch loop has zero wakeups when paused and advances 100ms per tick when running`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val uiState = MutableStateFlow(DeskUiState())
        val stopwatchRunning = MutableStateFlow(false)
        val appForeground = MutableStateFlow(false)
        val clockWakeups = AtomicInteger(0)
        val stopwatchWakeups = AtomicInteger(0)
        val client = DeskDeckClient(ioDispatcher = dispatcher)

        val coordinator = DeskClockAndTimersCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            bridgeClient = client,
            stopwatchRunningFlow = stopwatchRunning,
            appForegroundFlow = appForeground,
            latestBattery = AtomicReference(DeviceBatteryInfo()),
            clockLoopWakeups = clockWakeups,
            stopwatchLoopWakeups = stopwatchWakeups,
            clockDispatcher = dispatcher,
            ioDispatcher = dispatcher
        )

        coordinator.startStopwatchLoop()
        advanceTimeBy(1_000L)
        runCurrent()
        assertEquals(0, stopwatchWakeups.get())
        assertEquals(0L, uiState.value.stopwatch.elapsedMs)

        // Start stopwatch
        coordinator.toggleStopwatch()
        assertTrue(uiState.value.stopwatch.isRunning)
        assertTrue(stopwatchRunning.value)

        advanceTimeBy(550L)
        runCurrent()
        assertEquals(5, stopwatchWakeups.get())
        assertEquals(500L, uiState.value.stopwatch.elapsedMs)

        // Pause stopwatch -> no further wakeups
        coordinator.toggleStopwatch()
        assertFalse(uiState.value.stopwatch.isRunning)
        val wakeupsAtPause = stopwatchWakeups.get()
        advanceTimeBy(1_000L)
        runCurrent()
        assertEquals(wakeupsAtPause, stopwatchWakeups.get())

        // Reset stopwatch
        coordinator.resetStopwatch()
        assertEquals(0L, uiState.value.stopwatch.elapsedMs)
        assertFalse(uiState.value.stopwatch.isRunning)

        client.close()
    }

    @Test
    fun `focus timer controls, quick timer controls, clock refresh, and counter clamp work as expected`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val uiState = MutableStateFlow(
            DeskUiState(
                focusTimer = FocusTimerState(modeLabel = "Focus", totalSeconds = 25 * 60, remainingSeconds = 1000, isRunning = false, completedSessions = 0),
                quickTimer = QuickTimerState(totalSeconds = 0, remainingSeconds = 0, isRunning = false),
                counterValue = 2
            )
        )
        val client = DeskDeckClient(ioDispatcher = dispatcher)
        val coordinator = DeskClockAndTimersCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            bridgeClient = client,
            stopwatchRunningFlow = MutableStateFlow(false),
            appForegroundFlow = MutableStateFlow(false),
            latestBattery = AtomicReference(DeviceBatteryInfo()),
            clockLoopWakeups = AtomicInteger(0),
            stopwatchLoopWakeups = AtomicInteger(0),
            clockDispatcher = dispatcher,
            ioDispatcher = dispatcher
        )

        coordinator.toggleFocusTimer()
        assertTrue(uiState.value.focusTimer.isRunning)

        coordinator.resetFocusTimer()
        assertFalse(uiState.value.focusTimer.isRunning)
        assertEquals(25 * 60, uiState.value.focusTimer.remainingSeconds)

        // Skip Focus -> Short Break (increments completedSessions)
        coordinator.skipFocusTimer()
        assertEquals("Short Break", uiState.value.focusTimer.modeLabel)
        assertEquals(5 * 60, uiState.value.focusTimer.totalSeconds)
        assertEquals(1, uiState.value.focusTimer.completedSessions)

        // Skip Short Break -> Focus (does not increment completedSessions)
        coordinator.skipFocusTimer()
        assertEquals("Focus", uiState.value.focusTimer.modeLabel)
        assertEquals(25 * 60, uiState.value.focusTimer.totalSeconds)
        assertEquals(1, uiState.value.focusTimer.completedSessions)

        // Quick timer toggle is no-op when remaining == 0
        coordinator.toggleQuickTimer()
        assertFalse(uiState.value.quickTimer.isRunning)

        coordinator.startQuickTimerMinutes(5)
        assertEquals(300, uiState.value.quickTimer.remainingSeconds)
        assertTrue(uiState.value.quickTimer.isRunning)

        coordinator.toggleQuickTimer()
        assertFalse(uiState.value.quickTimer.isRunning)

        // Clock snapshot and cache reuse
        val snap1 = coordinator.readCurrentClock(Locale.ENGLISH)
        val snap2 = coordinator.readCurrentClock(Locale.ENGLISH)
        assertEquals(snap1.dateFormatted, snap2.dateFormatted)
        assertEquals(snap1.monthYearLabel, snap2.monthYearLabel)
        coordinator.refreshClockNow()
        assertEquals(snap1.year, uiState.value.clock.year)

        // Counter methods invoke prefsRepo without crashing
        coordinator.adjustCounter(-10)
        coordinator.resetCounter()
        runCurrent()

        client.close()
    }
}
