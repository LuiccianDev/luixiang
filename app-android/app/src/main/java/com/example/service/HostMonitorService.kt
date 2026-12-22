package com.example.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import com.example.MainActivity
import com.example.R
import com.example.data.model.AlertMetricType
import com.example.data.model.AlertThresholds
import com.example.data.model.BridgeCapabilities
import com.example.data.model.BridgeConfig
import com.example.data.model.SystemTelemetry
import com.example.data.model.TelemetryTransportMode
import com.example.data.model.ThresholdAlert
import com.example.data.bridge.BridgeEndpointValidator
import com.example.data.bridge.ExponentialBackoffReconnectStrategy
import com.example.data.bridge.ReconnectDecision
import com.example.data.preferences.DeskPreferencesRepository
import com.example.data.telemetry.HostTelemetryRepository
import com.example.ui.theme.LocaleContextHelper
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import io.ktor.client.HttpClient
import io.ktor.client.engine.okhttp.OkHttp
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.plugins.ResponseException
import io.ktor.client.plugins.websocket.WebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpHeaders
import io.ktor.http.isSuccess
import io.ktor.websocket.Frame
import io.ktor.websocket.readText
import kotlinx.coroutines.CancellationException
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale
import java.util.UUID

class HostMonitorService : Service() {

    companion object {
        const val ACTION_START = "com.example.action.START_HOST_MONITOR"
        const val ACTION_STOP = "com.example.action.STOP_HOST_MONITOR"
        const val ACTION_REFRESH_NOW = "com.example.action.REFRESH_HOST_MONITOR"

        private const val CHANNEL_MONITOR_ID = "deskdeck_host_monitor"
        private const val CHANNEL_ALERTS_ID = "deskdeck_threshold_alerts"
        private const val ONGOING_NOTIFICATION_ID = 4101
        private const val ALERT_NOTIFICATION_BASE_ID = 4200
        private const val ALERT_COOLDOWN_MS = 60_000L
        private const val WS_STALE_TIMEOUT_MS = 3_500L

        fun start(context: Context) {
            val intent = Intent(context, HostMonitorService::class.java).apply {
                action = ACTION_START
            }
            ContextCompat.startForegroundService(context, intent)
        }

        fun stop(context: Context) {
            val intent = Intent(context, HostMonitorService::class.java).apply {
                action = ACTION_STOP
            }
            context.startService(intent)
        }

        fun refreshNow(context: Context) {
            val intent = Intent(context, HostMonitorService::class.java).apply {
                action = ACTION_REFRESH_NOW
            }
            context.startService(intent)
        }

        internal fun formatOngoingNotificationSummary(
            telemetry: SystemTelemetry,
            mode: TelemetryTransportMode,
            pcName: String
        ): Pair<String, String> {
            val title = "$pcName · ${mode.badge}"
            val primaryDisk = telemetry.disks.firstOrNull()
            val diskText = if (primaryDisk != null) " · ${primaryDisk.drive} ${primaryDisk.percent}%" else ""
            val body = String.format(
                Locale.US,
                "CPU %d%% · RAM %.1f/%.0f GB%s",
                telemetry.cpuPercent,
                telemetry.ramUsedGb,
                telemetry.ramTotalGb,
                diskText
            )
            return title to body
        }
    }

    internal var ioDispatcher: CoroutineDispatcher = Dispatchers.IO
    internal var serviceScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    internal var clockMs: () -> Long = { System.currentTimeMillis() }
    internal var wsClientFactory: ((BridgeConfig) -> HttpClient)? = null
    internal var httpClientFactory: ((BridgeConfig) -> HttpClient)? = null
    internal var wsSessionHandler: (suspend (BridgeConfig, onConnected: () -> Unit, onTextFrame: (String) -> Unit) -> Unit)? = null

    private val wsClientLock = Any()

    @Volatile
    private var clientConfigKey: String = ""

    private var _wsClient: HttpClient? = null
    private var _httpClient: HttpClient? = null

    private fun getWsClient(config: BridgeConfig): HttpClient {
        wsClientFactory?.let { return it(config) }
        val key = "${config.mode.name}|${config.effectiveHost}|${config.certSha256}"
        synchronized(wsClientLock) {
            if (_wsClient == null || clientConfigKey != key) {
                _wsClient?.close()
                _httpClient?.close()
                _wsClient = HttpClient(OkHttp) {
                    engine {
                        preconfigured = com.example.data.bridge.BridgeOkHttpFactory.createClient(
                            configProvider = { config },
                            connectTimeoutMs = 2_000L,
                            readTimeoutMs = 0L,
                            pingIntervalMs = 15_000L
                        )
                    }
                    install(WebSockets) {
                        pingIntervalMillis = 15_000L
                    }
                    install(HttpTimeout) {
                        connectTimeoutMillis = 2_000L
                    }
                }
                _httpClient = HttpClient(OkHttp) {
                    expectSuccess = false
                    engine {
                        preconfigured = com.example.data.bridge.BridgeOkHttpFactory.createClient(
                            configProvider = { config },
                            connectTimeoutMs = 1_200L,
                            readTimeoutMs = 1_500L
                        )
                    }
                    install(HttpTimeout) {
                        connectTimeoutMillis = 1_200L
                        requestTimeoutMillis = 1_500L
                        socketTimeoutMillis = 1_500L
                    }
                }
                clientConfigKey = key
            }
            return _wsClient!!
        }
    }

    private fun getHttpClient(config: BridgeConfig): HttpClient {
        httpClientFactory?.let { return it(config) }
        getWsClient(config)
        return _httpClient!!
    }

    private lateinit var prefsRepo: DeskPreferencesRepository
    private lateinit var notificationManager: NotificationManager

    @Volatile
    internal var currentConfig: BridgeConfig = BridgeConfig()

    @Volatile
    internal var currentThresholds: AlertThresholds = AlertThresholds()

    @Volatile
    internal var wsConnected: Boolean = false

    @Volatile
    internal var lastWsFrameMs: Long = 0L

    @Volatile
    internal var authRejected: Boolean = false

    private var wsJob: Job? = null
    private var monitorLoopJob: Job? = null
    private var lastWsRetryMs = 0L
    private var wsRetryAttempt = 0
    private var nextWsRetryDelayMs = 1_500L
    private val wsReconnectStrategy = ExponentialBackoffReconnectStrategy()
    private val lastAlertTimestampByKey = mutableMapOf<String, Long>()
    private var lastNotificationSignature: String? = null

    private val openActivityPendingIntent: PendingIntent by lazy {
        PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private val stopServicePendingIntent: PendingIntent by lazy {
        PendingIntent.getService(
            this,
            1,
            Intent(this, HostMonitorService::class.java).apply { action = ACTION_STOP },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    override fun onCreate() {
        super.onCreate()
        prefsRepo = DeskPreferencesRepository.getInstance(applicationContext)
        notificationManager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        createNotificationChannels()

        serviceScope.launch {
            prefsRepo.bridgeConfigFlow.collectLatest { cfg ->
                val endpointChanged = cfg.wsUrl != currentConfig.wsUrl ||
                    cfg.authToken != currentConfig.authToken ||
                    cfg.certSha256 != currentConfig.certSha256
                currentConfig = cfg
                if (endpointChanged) {
                    authRejected = false
                    wsRetryAttempt = 0
                    nextWsRetryDelayMs = wsReconnectStrategy.policy.initialDelayMs
                    wsReconnectStrategy.reset()
                    if (monitorLoopJob?.isActive == true) {
                        openWebSocket(cfg)
                    }
                }
            }
        }
        serviceScope.launch {
            prefsRepo.alertThresholdsFlow.collectLatest { thresholds ->
                currentThresholds = thresholds
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopMonitoringAndSelf()
                return START_NOT_STICKY
            }

            ACTION_REFRESH_NOW -> {
                authRejected = false
                if (monitorLoopJob?.isActive == true) {
                    serviceScope.launch {
                        openWebSocket(currentConfig)
                        pollHttpMetricsOnce(currentConfig)
                    }
                } else {
                    startForegroundNotification()
                    startMonitoringPipeline()
                }
                return START_STICKY
            }

            else -> {
                startForegroundNotification()
                if (monitorLoopJob?.isActive != true) {
                    startMonitoringPipeline()
                }
                return START_STICKY
            }
        }
    }

    private fun startForegroundNotification() {
        val notification = buildOngoingNotification(
            telemetry = HostTelemetryRepository.telemetry.value,
            mode = TelemetryTransportMode.WEBSOCKET,
            pcName = currentConfig.pcName
        )
        val fgType = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
        } else {
            0
        }
        ServiceCompat.startForeground(this, ONGOING_NOTIFICATION_ID, notification, fgType)
    }

    internal fun startMonitoringPipeline() {
        authRejected = false
        HostTelemetryRepository.updateStatus(
            isRunning = true,
            transportMode = TelemetryTransportMode.WEBSOCKET,
            latencyMs = null,
            detail = "Connecting WebSocket to ${currentConfig.effectiveHost}:${currentConfig.port}..."
        )
        openWebSocket(currentConfig)

        monitorLoopJob?.cancel()
        monitorLoopJob = serviceScope.launch(ioDispatcher) {
            while (isActive) {
                val cfg = currentConfig
                val now = clockMs()
                val wsFresh = wsConnected && (now - lastWsFrameMs) < WS_STALE_TIMEOUT_MS

                val activeMode = if (wsFresh) {
                    TelemetryTransportMode.WEBSOCKET
                } else if (authRejected) {
                    wsReconnectStrategy.nextDecision(
                        attempt = wsRetryAttempt + 1,
                        isAuthRejected = authRejected,
                        autoReconnectEnabled = cfg.autoReconnect
                    )
                    TelemetryTransportMode.PREVIEW
                } else {
                    val httpOk = pollHttpMetricsOnce(cfg)
                    if (authRejected) {
                        wsReconnectStrategy.nextDecision(
                            attempt = wsRetryAttempt + 1,
                            isAuthRejected = authRejected,
                            autoReconnectEnabled = cfg.autoReconnect
                        )
                        TelemetryTransportMode.PREVIEW
                    } else {
                        if (!wsConnected && cfg.autoReconnect && (now - lastWsRetryMs) >= nextWsRetryDelayMs) {
                            val decision = wsReconnectStrategy.nextDecision(
                                attempt = wsRetryAttempt + 1,
                                isAuthRejected = authRejected,
                                autoReconnectEnabled = cfg.autoReconnect
                            )
                            if (decision is ReconnectDecision.Retry) {
                                wsRetryAttempt = decision.attempt
                                nextWsRetryDelayMs = decision.delayMs
                                lastWsRetryMs = now
                                openWebSocket(cfg)
                            }
                        }
                        if (httpOk) {
                            TelemetryTransportMode.HTTP_POLL
                        } else if (!authRejected) {
                            HostTelemetryRepository.updateStatus(
                                isRunning = true,
                                transportMode = TelemetryTransportMode.PREVIEW,
                                latencyMs = null,
                                detail = "Host ${cfg.effectiveHost}:${cfg.port} unreachable · waiting for Notch v1.2"
                            )
                            TelemetryTransportMode.PREVIEW
                        } else {
                            TelemetryTransportMode.PREVIEW
                        }
                    }
                }

                val latest = HostTelemetryRepository.telemetry.value
                if (activeMode != TelemetryTransportMode.PREVIEW) {
                    evaluateThresholds(latest, currentThresholds)
                }
                updateOngoingNotificationIfChanged(latest, activeMode, cfg.pcName)

                delay(currentThresholds.refreshIntervalMs.coerceAtLeast(1000L))
            }
        }
    }

    internal fun openWebSocket(config: BridgeConfig) {
        closeWebSocket()
        val validation = BridgeEndpointValidator.validate(config)
        if (!validation.isAllowed) {
            HostTelemetryRepository.updateStatus(
                isRunning = true,
                transportMode = TelemetryTransportMode.PREVIEW,
                latencyMs = null,
                detail = validation.reason
            )
            return
        }

        wsJob = serviceScope.launch(ioDispatcher) {
            try {
                val customHandler = wsSessionHandler
                if (customHandler != null) {
                    customHandler(
                        config,
                        {
                            wsConnected = true
                            authRejected = false
                            wsRetryAttempt = 0
                            nextWsRetryDelayMs = wsReconnectStrategy.policy.initialDelayMs
                            wsReconnectStrategy.reset()
                            lastWsFrameMs = clockMs()
                            HostTelemetryRepository.updateStatus(
                                isRunning = true,
                                transportMode = TelemetryTransportMode.WEBSOCKET,
                                latencyMs = 0L,
                                detail = "Ktor WS live · ${config.pcName} (${config.mode.badge})"
                            )
                        },
                        { rawText ->
                            val sample = HostTelemetryRepository.parseMetricsJson(rawText)
                            if (sample != null) {
                                lastWsFrameMs = clockMs()
                                HostTelemetryRepository.publishSample(sample)
                                HostTelemetryRepository.updateStatus(
                                    isRunning = true,
                                    transportMode = TelemetryTransportMode.WEBSOCKET,
                                    latencyMs = sample.pingMs?.toLong() ?: 1L,
                                    detail = "Ktor WS live · ${config.pcName} (${config.mode.badge})"
                                )
                            }
                        }
                    )
                } else {
                    getWsClient(config).webSocket(
                        urlString = config.wsUrl,
                        request = {
                            headers.remove(HttpHeaders.Origin)
                            val trimmed = config.authToken.trim()
                            if (trimmed.isNotEmpty()) {
                                header(HttpHeaders.Authorization, "Bearer $trimmed")
                            }
                        }
                    ) {
                        wsConnected = true
                        authRejected = false
                        wsRetryAttempt = 0
                        nextWsRetryDelayMs = wsReconnectStrategy.policy.initialDelayMs
                        wsReconnectStrategy.reset()
                        lastWsFrameMs = clockMs()
                        HostTelemetryRepository.updateStatus(
                            isRunning = true,
                            transportMode = TelemetryTransportMode.WEBSOCKET,
                            latencyMs = 0L,
                            detail = "Ktor WS live · ${config.pcName} (${config.mode.badge})"
                        )
                        val hello = JSONObject()
                            .put("type", "hello")
                            .put("requestId", UUID.randomUUID().toString().replace("-", "").take(12))
                            .put("client", "DeskDeck-Monitor")
                            .put("protocolVersion", "1.2")
                            .put("mode", config.mode.name)
                            .put("capabilities", JSONArray(listOf(BridgeCapabilities.SYSTEM_STATS)))
                        send(Frame.Text(hello.toString()))

                        val subscribe = JSONObject()
                            .put("type", "subscribe_metrics")
                            .put("intervalMs", currentThresholds.refreshIntervalMs)
                        send(Frame.Text(subscribe.toString()))

                        for (frame in incoming) {
                            if (frame is Frame.Text) {
                                val sample = HostTelemetryRepository.parseMetricsJson(frame.readText())
                                if (sample != null) {
                                    lastWsFrameMs = clockMs()
                                    HostTelemetryRepository.publishSample(sample)
                                    HostTelemetryRepository.updateStatus(
                                        isRunning = true,
                                        transportMode = TelemetryTransportMode.WEBSOCKET,
                                        latencyMs = sample.pingMs?.toLong() ?: 1L,
                                        detail = "Ktor WS live · ${config.pcName} (${config.mode.badge})"
                                    )
                                }
                            }
                        }
                    }
                }
            } catch (ce: CancellationException) {
                throw ce
            } catch (t: Throwable) {
                val authCode = extractAuthRejectionCode(t)
                if (authCode != null) {
                    markAuthRejected(authCode)
                }
                // Non-auth errors handled by monitorLoopJob HTTP fallback & retry cadence
            } finally {
                wsConnected = false
            }
        }
    }

    internal fun closeWebSocket() {
        wsConnected = false
        wsJob?.cancel()
        wsJob = null
    }

    internal suspend fun pollHttpMetricsOnce(config: BridgeConfig): Boolean = withContext(ioDispatcher) {
        if (!BridgeEndpointValidator.validate(config).isAllowed) {
            return@withContext false
        }
        val start = clockMs()
        try {
            val resp = getHttpClient(config).get("${config.httpBaseUrl}/api/metrics") {
                headers.remove(HttpHeaders.Origin)
                val trimmed = config.authToken.trim()
                if (trimmed.isNotEmpty()) {
                    header(HttpHeaders.Authorization, "Bearer $trimmed")
                }
            }
            if (resp.status.value == 401 || resp.status.value == 403) {
                markAuthRejected(resp.status.value)
                return@withContext false
            }
            if (!resp.status.isSuccess()) return@withContext false
            val body = resp.bodyAsText()
            if (body.isBlank()) return@withContext false
            val sample = HostTelemetryRepository.parseMetricsJson(body) ?: return@withContext false
            val latency = clockMs() - start
            authRejected = false
            HostTelemetryRepository.publishSample(sample)
            HostTelemetryRepository.updateStatus(
                isRunning = true,
                transportMode = TelemetryTransportMode.HTTP_POLL,
                latencyMs = latency,
                detail = "HTTP 1s fallback · ${config.pcName} (${latency} ms)"
            )
            true
        } catch (ce: CancellationException) {
            throw ce
        } catch (t: Throwable) {
            val authCode = extractAuthRejectionCode(t)
            if (authCode != null) {
                markAuthRejected(authCode)
            }
            false
        }
    }

    internal fun markAuthRejected(code: Int) {
        authRejected = true
        HostTelemetryRepository.updateStatus(
            isRunning = true,
            transportMode = TelemetryTransportMode.PREVIEW,
            latencyMs = null,
            detail = "Authentication rejected (HTTP $code) — verify Bearer token"
        )
    }

    internal fun extractAuthRejectionCode(t: Throwable): Int? {
        if (t is ResponseException) {
            val code = t.response.status.value
            if (code == 401 || code == 403) return code
        }
        val msg = t.message.orEmpty()
        return when {
            msg.contains("401") || msg.contains("Unauthorized", ignoreCase = true) -> 401
            msg.contains("403") || msg.contains("Forbidden", ignoreCase = true) -> 403
            else -> null
        }
    }

    private fun localizedContext(): Context {
        return LocaleContextHelper.wrapServiceContext(this, currentConfig.language)
    }

    internal fun evaluateThresholds(telemetry: SystemTelemetry, thresholds: AlertThresholds) {
        if (!thresholds.alertsEnabled) return
        val now = clockMs()
        val ctx = localizedContext()

        if (telemetry.cpuPercent >= thresholds.cpuThresholdPercent) {
            fireThresholdAlertIfReady(
                key = "cpu",
                metricType = AlertMetricType.CPU,
                title = ctx.getString(R.string.notif_alert_cpu_title, telemetry.cpuPercent),
                message = ctx.getString(
                    R.string.notif_alert_cpu_body,
                    currentConfig.pcName,
                    thresholds.cpuThresholdPercent,
                    telemetry.cpuTempC
                ),
                currentPercent = telemetry.cpuPercent,
                thresholdPercent = thresholds.cpuThresholdPercent,
                unit = "%",
                nowMs = now
            )
        }

        if (telemetry.cpuTempC >= thresholds.cpuTempThresholdC) {
            fireThresholdAlertIfReady(
                key = "cpu_temp",
                metricType = AlertMetricType.CPU_TEMP,
                title = ctx.getString(R.string.notif_alert_cpu_temp_title, telemetry.cpuTempC),
                message = ctx.getString(
                    R.string.notif_alert_cpu_temp_body,
                    currentConfig.pcName,
                    telemetry.cpuTempC,
                    thresholds.cpuTempThresholdC
                ),
                currentPercent = telemetry.cpuTempC,
                thresholdPercent = thresholds.cpuTempThresholdC,
                unit = "°C",
                nowMs = now
            )
        }

        if (telemetry.gpuTempC >= thresholds.gpuTempThresholdC) {
            fireThresholdAlertIfReady(
                key = "gpu_temp",
                metricType = AlertMetricType.GPU_TEMP,
                title = ctx.getString(R.string.notif_alert_gpu_temp_title, telemetry.gpuTempC),
                message = ctx.getString(
                    R.string.notif_alert_gpu_temp_body,
                    currentConfig.pcName,
                    telemetry.gpuTempC,
                    thresholds.gpuTempThresholdC
                ),
                currentPercent = telemetry.gpuTempC,
                thresholdPercent = thresholds.gpuTempThresholdC,
                unit = "°C",
                nowMs = now
            )
        }

        val ramPercent = if (telemetry.ramTotalGb > 0f) {
            ((telemetry.ramUsedGb / telemetry.ramTotalGb) * 100f).toInt()
        } else 0
        if (ramPercent >= thresholds.ramThresholdPercent) {
            fireThresholdAlertIfReady(
                key = "ram",
                metricType = AlertMetricType.RAM,
                title = ctx.getString(R.string.notif_alert_ram_title, ramPercent),
                message = ctx.getString(
                    R.string.notif_alert_ram_body,
                    currentConfig.pcName,
                    String.format(Locale.US, "%.1f", telemetry.ramUsedGb),
                    String.format(Locale.US, "%.0f", telemetry.ramTotalGb),
                    thresholds.ramThresholdPercent
                ),
                currentPercent = ramPercent,
                thresholdPercent = thresholds.ramThresholdPercent,
                unit = "%",
                nowMs = now
            )
        }

        telemetry.disks.forEach { disk ->
            if (disk.percent >= thresholds.diskThresholdPercent) {
                fireThresholdAlertIfReady(
                    key = "disk_${disk.drive}",
                    metricType = AlertMetricType.DISK,
                    title = ctx.getString(R.string.notif_alert_disk_title, disk.drive, disk.percent),
                    message = ctx.getString(
                        R.string.notif_alert_disk_body,
                        currentConfig.pcName,
                        disk.drive,
                        thresholds.diskThresholdPercent
                    ),
                    currentPercent = disk.percent,
                    thresholdPercent = thresholds.diskThresholdPercent,
                    unit = "%",
                    nowMs = now
                )
            }
        }
    }

    internal fun fireThresholdAlertIfReady(
        key: String,
        metricType: AlertMetricType,
        title: String,
        message: String,
        currentPercent: Int,
        thresholdPercent: Int,
        unit: String = "%",
        nowMs: Long
    ) {
        val lastFired = lastAlertTimestampByKey[key] ?: 0L
        if (nowMs - lastFired < ALERT_COOLDOWN_MS) return
        lastAlertTimestampByKey[key] = nowMs

        val alert = ThresholdAlert(
            id = UUID.randomUUID().toString(),
            metricType = metricType,
            title = title,
            message = message,
            currentPercent = currentPercent,
            thresholdPercent = thresholdPercent,
            unit = unit,
            timestampMs = nowMs
        )
        HostTelemetryRepository.emitAlert(alert)
        postThresholdAlertNotification(alert)
    }

    private fun postThresholdAlertNotification(alert: ThresholdAlert) {
        val notif = NotificationCompat.Builder(this, CHANNEL_ALERTS_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(alert.title)
            .setContentText(alert.message)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .setContentIntent(openActivityPendingIntent)
            .build()

        val notifId = ALERT_NOTIFICATION_BASE_ID + alert.metricType.ordinal
        runCatching { notificationManager.notify(notifId, notif) }
    }

    private fun updateOngoingNotificationIfChanged(
        telemetry: SystemTelemetry,
        mode: TelemetryTransportMode,
        pcName: String
    ) {
        val (title, body) = formatOngoingNotificationSummary(telemetry, mode, pcName)
        val signature = "$title|$body"
        if (signature == lastNotificationSignature) return
        lastNotificationSignature = signature
        val notif = buildOngoingNotification(title = title, body = body)
        runCatching { notificationManager.notify(ONGOING_NOTIFICATION_ID, notif) }
    }

    private fun buildOngoingNotification(
        telemetry: SystemTelemetry,
        mode: TelemetryTransportMode,
        pcName: String
    ): Notification {
        val (title, body) = formatOngoingNotificationSummary(telemetry, mode, pcName)
        lastNotificationSignature = "$title|$body"
        return buildOngoingNotification(title = title, body = body)
    }

    private fun buildOngoingNotification(
        title: String,
        body: String
    ): Notification {
        val ctx = localizedContext()
        return NotificationCompat.Builder(ctx, CHANNEL_MONITOR_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(title)
            .setContentText(body)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setContentIntent(openActivityPendingIntent)
            .addAction(0, ctx.getString(R.string.notif_action_stop), stopServicePendingIntent)
            .build()
    }

    private fun createNotificationChannels() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val ctx = localizedContext()
            val monitorChannel = NotificationChannel(
                CHANNEL_MONITOR_ID,
                ctx.getString(R.string.notif_channel_monitor_name),
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = ctx.getString(R.string.notif_channel_monitor_desc)
                setShowBadge(false)
            }

            val alertsChannel = NotificationChannel(
                CHANNEL_ALERTS_ID,
                ctx.getString(R.string.notif_channel_alerts_name),
                NotificationManager.IMPORTANCE_DEFAULT
            ).apply {
                description = ctx.getString(R.string.notif_channel_alerts_desc)
            }

            notificationManager.createNotificationChannel(monitorChannel)
            notificationManager.createNotificationChannel(alertsChannel)
        }
    }

    private fun stopMonitoringAndSelf() {
        monitorLoopJob?.cancel()
        monitorLoopJob = null
        closeWebSocket()
        HostTelemetryRepository.updateStatus(
            isRunning = false,
            transportMode = TelemetryTransportMode.STOPPED,
            latencyMs = null,
            detail = "Background monitor stopped"
        )
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        monitorLoopJob?.cancel()
        closeWebSocket()
        val wsToClose: HttpClient?
        val httpToClose: HttpClient?
        synchronized(wsClientLock) {
            wsToClose = _wsClient
            httpToClose = _httpClient
            _wsClient = null
            _httpClient = null
        }
        HostTelemetryRepository.updateStatus(
            isRunning = false,
            transportMode = TelemetryTransportMode.STOPPED,
            latencyMs = null,
            detail = "Background monitor stopped"
        )
        serviceScope.cancel()
        if (wsToClose != null || httpToClose != null) {
            CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
                runCatching { wsToClose?.close() }
                runCatching { httpToClose?.close() }
            }
        }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
