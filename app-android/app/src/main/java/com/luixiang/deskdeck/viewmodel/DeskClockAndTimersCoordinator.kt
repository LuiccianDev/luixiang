package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeviceBatteryInfo
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.delay
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Locale
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

/**
 * Coordinates clock ticks, battery presence sync, Pomodoro focus timer, quick timer,
 * stopwatch, and persistent counter using the parent ViewModel's scope and singleton repository.
 */
internal class DeskClockAndTimersCoordinator(
    private val scope: CoroutineScope,
    private val uiState: MutableStateFlow<DeskUiState>,
    private val prefsRepo: DeskPreferencesRepository,
    private val bridgeClient: DeskDeckClient,
    private val stopwatchRunningFlow: MutableStateFlow<Boolean>,
    private val appForegroundFlow: StateFlow<Boolean>,
    private val latestBattery: AtomicReference<DeviceBatteryInfo>,
    private val clockLoopWakeups: AtomicInteger,
    private val stopwatchLoopWakeups: AtomicInteger,
    private val localeProvider: () -> Locale = { Locale.ENGLISH },
    private val clockDispatcher: CoroutineDispatcher = Dispatchers.Default,
    private val ioDispatcher: CoroutineDispatcher = Dispatchers.IO
) {
    private var cachedDateKey: String = ""
    private var cachedDateFormatted: String = ""
    private var cachedMonthYearLabel: String = ""

    fun startClockAndBatteryLoop() {
        scope.launch(clockDispatcher) {
            val activeWorkFlow = uiState
                .map { state ->
                    state.connectionStatus == ConnectionStatus.CONNECTED ||
                        state.focusTimer.isRunning ||
                        state.quickTimer.isRunning ||
                        state.stayAwake.enabled
                }
                .distinctUntilChanged()

            combine(appForegroundFlow, activeWorkFlow) { foreground, hasActiveWork ->
                foreground || hasActiveWork
            }
                .distinctUntilChanged()
                .collectLatest { shouldRun ->
                    if (!shouldRun) return@collectLatest
                    var lastReportedPercent = -1
                    var lastReportedCharging: Boolean? = null
                    var secondsSincePhoneStatus = 0

                    while (isActive) {
                        clockLoopWakeups.incrementAndGet()
                        val now = readCurrentClock()
                        val battery = latestBattery.get()
                        val currentStatus = uiState.value.connectionStatus

                        if (currentStatus == ConnectionStatus.CONNECTED) {
                            val batteryChanged = battery.percent != lastReportedPercent ||
                                battery.isCharging != lastReportedCharging
                            if (batteryChanged || secondsSincePhoneStatus >= 30) {
                                lastReportedPercent = battery.percent
                                lastReportedCharging = battery.isCharging
                                secondsSincePhoneStatus = 0
                                val cfg = uiState.value.config
                                launch(ioDispatcher) {
                                    bridgeClient.sendPhoneStatus(cfg, battery.percent, battery.isCharging)
                                }
                            } else {
                                secondsSincePhoneStatus++
                            }
                        } else {
                            secondsSincePhoneStatus = 30
                        }

                        uiState.update { state ->
                            var focus = state.focusTimer
                            if (focus.isRunning && focus.remainingSeconds > 0) {
                                val nextRem = focus.remainingSeconds - 1
                                focus = if (nextRem <= 0) {
                                    focus.copy(
                                        remainingSeconds = focus.totalSeconds,
                                        isRunning = false,
                                        completedSessions = focus.completedSessions + 1
                                    )
                                } else {
                                    focus.copy(remainingSeconds = nextRem)
                                }
                            }

                            var quick = state.quickTimer
                            if (quick.isRunning && quick.remainingSeconds > 0) {
                                val nextRem = quick.remainingSeconds - 1
                                quick = if (nextRem <= 0) {
                                    quick.copy(remainingSeconds = 0, isRunning = false)
                                } else {
                                    quick.copy(remainingSeconds = nextRem)
                                }
                            }

                            var stayAwake = state.stayAwake
                            if (stayAwake.enabled && stayAwake.remainingSeconds > 0) {
                                val nextRem = stayAwake.remainingSeconds - 1
                                stayAwake = if (nextRem <= 0) {
                                    stayAwake.copy(
                                        enabled = false,
                                        remainingSeconds = stayAwake.durationMinutes * 60
                                    )
                                } else {
                                    stayAwake.copy(remainingSeconds = nextRem)
                                }
                            }

                            val updatedPrompts = if (state.connectionStatus == ConnectionStatus.CONNECTED &&
                                state.agentPrompts.isNotEmpty()
                            ) {
                                state.agentPrompts.map { item ->
                                    item.copy(remainingSec = (item.remainingSec - 1).coerceAtLeast(0))
                                }
                            } else {
                                state.agentPrompts
                            }

                            state.copy(
                                clock = now,
                                deviceBattery = battery,
                                focusTimer = focus,
                                quickTimer = quick,
                                stayAwake = stayAwake,
                                agentPrompts = updatedPrompts
                            )
                        }
                        delay(1000L)
                    }
                }
        }
    }

    fun startStopwatchLoop() {
        scope.launch(clockDispatcher) {
            stopwatchRunningFlow.collectLatest { running ->
                if (!running) return@collectLatest
                while (isActive) {
                    delay(100L)
                    stopwatchLoopWakeups.incrementAndGet()
                    uiState.update { state ->
                        if (!state.stopwatch.isRunning) {
                            state
                        } else {
                            state.copy(
                                stopwatch = state.stopwatch.copy(
                                    elapsedMs = state.stopwatch.elapsedMs + 100L
                                )
                            )
                        }
                    }
                }
            }
        }
    }

    fun readCurrentClock(locale: Locale = localeProvider()): ClockSnapshot {
        val cal = Calendar.getInstance()
        val hour = cal.get(Calendar.HOUR_OF_DAY)
        val minute = cal.get(Calendar.MINUTE)
        val second = cal.get(Calendar.SECOND)
        val year = cal.get(Calendar.YEAR)
        val dayOfYear = cal.get(Calendar.DAY_OF_YEAR)
        val dateKey = "$year-$dayOfYear-${locale.toLanguageTag()}"
        if (dateKey != cachedDateKey) {
            cachedDateKey = dateKey
            val dayFormatter = SimpleDateFormat("EEEE d MMMM", locale)
            val monthYearFormatter = SimpleDateFormat("MMMM yyyy", locale)
            cachedDateFormatted = dayFormatter.format(cal.time)
            cachedMonthYearLabel = monthYearFormatter.format(cal.time).uppercase(locale)
        }

        val secondsToday = hour * 3600 + minute * 60 + second
        val dayProg = secondsToday / 86400f

        val dow = ((cal.get(Calendar.DAY_OF_WEEK) + 5) % 7) // Monday = 0 .. Sunday = 6
        val weekProg = ((dow + dayProg) / 7f).coerceIn(0f, 1f)

        val dayOfMonth = cal.get(Calendar.DAY_OF_MONTH)
        val maxDayOfMonth = cal.getActualMaximum(Calendar.DAY_OF_MONTH).coerceAtLeast(28)
        val monthProg = (((dayOfMonth - 1) + dayProg) / maxDayOfMonth.toFloat()).coerceIn(0f, 1f)

        val maxDayOfYear = cal.getActualMaximum(Calendar.DAY_OF_YEAR).coerceAtLeast(365)
        val yearProg = (((dayOfYear - 1) + dayProg) / maxDayOfYear.toFloat()).coerceIn(0f, 1f)

        return ClockSnapshot(
            hour24 = hour,
            minute = minute,
            second = second,
            dateFormatted = cachedDateFormatted,
            monthYearLabel = cachedMonthYearLabel,
            weekOfYear = cal.get(Calendar.WEEK_OF_YEAR),
            dayOfMonth = dayOfMonth,
            year = year,
            monthZeroBased = cal.get(Calendar.MONTH),
            dayProgress = dayProg,
            weekProgress = weekProg,
            monthProgress = monthProg,
            yearProgress = yearProg
        )
    }

    fun refreshClockNow() {
        val now = readCurrentClock()
        uiState.update { it.copy(clock = now) }
    }

    fun toggleFocusTimer() {
        val nextRunning = !uiState.value.focusTimer.isRunning
        uiState.update { it.copy(focusTimer = it.focusTimer.copy(isRunning = nextRunning)) }
        scope.launch {
            if (!uiState.value.hasCapability(BridgeCapabilities.STAY_AWAKE_POMODORO)) return@launch
            val cmd = if (nextRunning) "start" else "pause"
            val mins = (uiState.value.focusTimer.totalSeconds / 60).coerceAtLeast(1)
            bridgeClient.sendPomodoroControl(uiState.value.config, cmd, mins)
        }
    }

    fun resetFocusTimer() {
        uiState.update {
            it.copy(
                focusTimer = it.focusTimer.copy(
                    remainingSeconds = it.focusTimer.totalSeconds,
                    isRunning = false
                )
            )
        }
        scope.launch {
            if (!uiState.value.hasCapability(BridgeCapabilities.STAY_AWAKE_POMODORO)) return@launch
            val mins = (uiState.value.focusTimer.totalSeconds / 60).coerceAtLeast(1)
            bridgeClient.sendPomodoroControl(uiState.value.config, "reset", mins)
        }
    }

    fun skipFocusTimer() {
        uiState.update {
            val isFocus = it.focusTimer.modeLabel == "Focus"
            val nextDuration = if (isFocus) 5 * 60 else 25 * 60
            it.copy(
                focusTimer = it.focusTimer.copy(
                    modeLabel = if (isFocus) "Short Break" else "Focus",
                    totalSeconds = nextDuration,
                    remainingSeconds = nextDuration,
                    isRunning = false,
                    completedSessions = if (isFocus) it.focusTimer.completedSessions + 1 else it.focusTimer.completedSessions
                )
            )
        }
        scope.launch {
            if (!uiState.value.hasCapability(BridgeCapabilities.STAY_AWAKE_POMODORO)) return@launch
            val mins = (uiState.value.focusTimer.totalSeconds / 60).coerceAtLeast(1)
            bridgeClient.sendPomodoroControl(uiState.value.config, "skip", mins)
        }
    }

    fun startQuickTimerMinutes(minutes: Int) {
        val secs = minutes * 60
        uiState.update {
            it.copy(
                quickTimer = com.luixiang.deskdeck.data.model.QuickTimerState(
                    totalSeconds = secs,
                    remainingSeconds = secs,
                    isRunning = true
                )
            )
        }
    }

    fun toggleQuickTimer() {
        uiState.update {
            if (it.quickTimer.remainingSeconds <= 0) it
            else it.copy(quickTimer = it.quickTimer.copy(isRunning = !it.quickTimer.isRunning))
        }
    }

    fun toggleStopwatch() {
        var nextRunning = false
        uiState.update {
            nextRunning = !it.stopwatch.isRunning
            it.copy(stopwatch = it.stopwatch.copy(isRunning = nextRunning))
        }
        stopwatchRunningFlow.value = nextRunning
    }

    fun resetStopwatch() {
        stopwatchRunningFlow.value = false
        uiState.update {
            it.copy(stopwatch = com.luixiang.deskdeck.data.model.StopwatchState(elapsedMs = 0L, isRunning = false))
        }
    }

    fun adjustCounter(delta: Int) {
        val next = (uiState.value.counterValue + delta).coerceAtLeast(0)
        scope.launch { prefsRepo.saveCounter(next) }
    }

    fun resetCounter() {
        scope.launch { prefsRepo.saveCounter(0) }
    }
}
