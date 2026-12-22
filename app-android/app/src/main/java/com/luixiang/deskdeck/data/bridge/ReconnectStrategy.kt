package com.luixiang.deskdeck.data.bridge

import androidx.compose.runtime.Immutable
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToLong
import kotlin.random.Random

/**
 * Configuration parameters for exponential backoff reconnection.
 */
data class ReconnectPolicy(
    val initialDelayMs: Long = 1_500L,
    val maxDelayMs: Long = 30_000L,
    val backoffFactor: Double = 2.0,
    val jitterRatio: Double = 0.2,
    val maxAttempts: Int = Int.MAX_VALUE
) {
    init {
        require(initialDelayMs > 0L) { "initialDelayMs must be positive" }
        require(maxDelayMs >= initialDelayMs) { "maxDelayMs must be >= initialDelayMs" }
        require(backoffFactor >= 1.0) { "backoffFactor must be >= 1.0" }
        require(jitterRatio in 0.0..0.5) { "jitterRatio must be within 0.0..0.5" }
        require(maxAttempts >= 1) { "maxAttempts must be >= 1" }
    }
}

sealed class ReconnectDecision {
    data class Retry(val attempt: Int, val delayMs: Long) : ReconnectDecision()
    data class Stop(val reason: String) : ReconnectDecision()
}

@Immutable
data class ReconnectState(
    val isReconnecting: Boolean = false,
    val attempt: Int = 0,
    val nextDelayMs: Long = 0L,
    val nextRetryAtMs: Long? = null,
    val lastFailureReason: String? = null
)

interface ReconnectStrategy {
    fun nextDecision(
        attempt: Int,
        isAuthRejected: Boolean = false,
        autoReconnectEnabled: Boolean = true
    ): ReconnectDecision

    fun reset()
}

/**
 * Exponential backoff strategy with optional symmetric jitter to prevent
 * synchronized reconnect bursts when the desktop companion server restarts.
 */
class ExponentialBackoffReconnectStrategy(
    val policy: ReconnectPolicy = ReconnectPolicy(),
    private val randomFraction: () -> Double = { Random.nextDouble() }
) : ReconnectStrategy {

    override fun nextDecision(
        attempt: Int,
        isAuthRejected: Boolean,
        autoReconnectEnabled: Boolean
    ): ReconnectDecision {
        if (isAuthRejected) {
            return ReconnectDecision.Stop("Authentication rejected by PC server")
        }
        if (!autoReconnectEnabled) {
            return ReconnectDecision.Stop("Auto-reconnect disabled")
        }
        val safeAttempt = attempt.coerceAtLeast(1)
        if (safeAttempt > policy.maxAttempts) {
            return ReconnectDecision.Stop("Maximum reconnect attempts (${policy.maxAttempts}) reached")
        }

        val exponent = min(safeAttempt - 1, 20)
        val rawDelay = policy.initialDelayMs.toDouble() * policy.backoffFactor.pow(exponent)
        val cappedBase = min(rawDelay, policy.maxDelayMs.toDouble())

        val finalDelayMs = if (policy.jitterRatio > 0.0) {
            val unitRandom = randomFraction().coerceIn(0.0, 1.0)
            // Symmetric jitter in [-jitterRatio, +jitterRatio]
            val jitterMultiplier = 1.0 + ((unitRandom * 2.0) - 1.0) * policy.jitterRatio
            (cappedBase * jitterMultiplier)
                .roundToLong()
                .coerceIn(policy.initialDelayMs, policy.maxDelayMs)
        } else {
            cappedBase.roundToLong().coerceIn(policy.initialDelayMs, policy.maxDelayMs)
        }

        return ReconnectDecision.Retry(attempt = safeAttempt, delayMs = finalDelayMs)
    }

    override fun reset() {
        // Stateless per-attempt calculation; hook preserved for stateful strategy extensions.
    }
}
