package com.luixiang.deskdeck.viewmodel

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.util.concurrent.ConcurrentHashMap

/**
 * Prevents Bluetooth/Wi-Fi slider snap-back by:
 * 1. Recording an optimistic lock window (~600ms) after local user drags so delayed host broadcasts
 *    never overwrite the slider mid-drag.
 * 2. Coalescing high-frequency slider drags (~50ms) while always flushing the final value on release.
 */
internal class SliderOptimisticGuard(
    private val lockWindowMs: Long = DEFAULT_LOCK_WINDOW_MS,
    private val nowMs: () -> Long = { System.currentTimeMillis() }
) {
    private val lastLocalChangeMs = ConcurrentHashMap<String, Long>()

    fun markLocalChange(key: String) {
        lastLocalChangeMs[key] = nowMs()
    }

    fun isLocked(key: String): Boolean {
        val last = lastLocalChangeMs[key] ?: return false
        return (nowMs() - last) < lockWindowMs
    }

    companion object {
        const val DEFAULT_LOCK_WINDOW_MS = 600L
        const val KEY_MASTER_VOLUME = "master_volume"
        const val KEY_MIC_VOLUME = "mic_volume"
        const val KEY_BRIGHTNESS = "brightness"
        const val KEY_MEDIA_SEEK = "media_seek"

        fun appKey(channelId: String): String = "app:$channelId"
    }
}

internal class CoalescingSliderDispatcher(
    private val scope: CoroutineScope,
    private val throttleMs: Long = 50L,
    private val nowMs: () -> Long = { System.currentTimeMillis() }
) {
    private val lock = Any()
    private val lastDispatchMs = HashMap<String, Long>()
    private val pendingActions = HashMap<String, suspend () -> Unit>()
    private val scheduledJobs = HashMap<String, Job>()

    fun submit(key: String, action: suspend () -> Unit) {
        var runImmediately: (suspend () -> Unit)? = null
        synchronized(lock) {
            val now = nowMs()
            val elapsed = now - (lastDispatchMs[key] ?: 0L)
            if (elapsed >= throttleMs && scheduledJobs[key]?.isActive != true) {
                lastDispatchMs[key] = now
                pendingActions.remove(key)
                runImmediately = action
            } else {
                pendingActions[key] = action
                if (scheduledJobs[key]?.isActive != true) {
                    val waitMs = (throttleMs - elapsed).coerceAtLeast(10L)
                    scheduledJobs[key] = scope.launch {
                        delay(waitMs)
                        val next: (suspend () -> Unit)? = synchronized(lock) {
                            scheduledJobs.remove(key)
                            val act = pendingActions.remove(key)
                            if (act != null) {
                                lastDispatchMs[key] = nowMs()
                            }
                            act
                        }
                        next?.invoke()
                    }
                }
            }
        }
        if (runImmediately != null) {
            scope.launch {
                runImmediately.invoke()
            }
        }
    }
}
