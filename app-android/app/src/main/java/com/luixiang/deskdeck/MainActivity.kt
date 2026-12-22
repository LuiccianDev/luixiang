package com.luixiang.deskdeck

import android.content.Intent
import android.content.pm.ActivityInfo
import android.os.Bundle
import android.provider.Settings
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.ui.DeskDeckApp
import com.luixiang.deskdeck.ui.components.EditorialSplashOverlay
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.DeskViewModel
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel

class MainActivity : ComponentActivity() {

    private val deskViewModel: DeskViewModel by viewModels()
    private val hostTelemetryViewModel: HostTelemetryViewModel by viewModels()
    private var pendingShareIntent: Intent? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val initialSplashStyle = DeskPreferencesRepository.readCachedSplashStyle(this)
        val isMinimalDarkHint = initialSplashStyle == AppSplashStyle.MINIMAL_TYPOGRAPHY &&
            (resources.configuration.uiMode and android.content.res.Configuration.UI_MODE_NIGHT_MASK) ==
            android.content.res.Configuration.UI_MODE_NIGHT_YES
        pendingShareIntent = if (intent?.action == Intent.ACTION_SEND && intent.type == "text/plain") {
            intent
        } else {
            null
        }

        enableEdgeToEdge(
            statusBarStyle = if (isMinimalDarkHint) {
                SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
            } else {
                SystemBarStyle.light(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT
                )
            },
            navigationBarStyle = if (isMinimalDarkHint) {
                SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
            } else {
                SystemBarStyle.light(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT
                )
            }
        )

        setContent {
            val context = LocalContext.current
            val systemDark = isSystemInDarkTheme()
            val systemAnimationsEnabled = remember(context) {
                runCatching {
                    Settings.Global.getFloat(
                        context.contentResolver,
                        Settings.Global.ANIMATOR_DURATION_SCALE,
                        1f
                    ) > 0f
                }.getOrDefault(true)
            }

            var showInitialSplash by rememberSaveable {
                mutableStateOf(initialSplashStyle != AppSplashStyle.INSTANT)
            }
            // Frame 1 paints ONLY the editorial splash cover (zero ViewModel / DataStore / Pager cost).
            // App content mounts behind the cover on Frame 2 once the cover is already visible.
            var mountAppContent by remember {
                mutableStateOf(initialSplashStyle == AppSplashStyle.INSTANT)
            }

            LaunchedEffect(Unit) {
                if (!mountAppContent) {
                    withFrameNanos { }
                    withFrameNanos { }
                    mountAppContent = true
                }
            }

            Box(modifier = Modifier.fillMaxSize()) {
                if (mountAppContent) {
                    LaunchedEffect(Unit) {
                        pendingShareIntent?.let { share ->
                            handleShareIntent(share)
                            pendingShareIntent = null
                        }
                    }

                    val appearance by deskViewModel.appearanceState.collectAsStateWithLifecycle()
                    val resolvedDarkTheme = when (appearance.themeMode) {
                        AppThemeMode.SYSTEM -> systemDark
                        AppThemeMode.LIGHT -> false
                        AppThemeMode.DARK -> true
                    }
                    val useDarkBars = if (showInitialSplash) {
                        initialSplashStyle == AppSplashStyle.MINIMAL_TYPOGRAPHY && resolvedDarkTheme
                    } else {
                        resolvedDarkTheme
                    }

                    LaunchedEffect(useDarkBars) {
                        if (useDarkBars) {
                            enableEdgeToEdge(
                                statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
                                navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
                            )
                        } else {
                            enableEdgeToEdge(
                                statusBarStyle = SystemBarStyle.light(
                                    android.graphics.Color.TRANSPARENT,
                                    android.graphics.Color.TRANSPARENT
                                ),
                                navigationBarStyle = SystemBarStyle.light(
                                    android.graphics.Color.TRANSPARENT,
                                    android.graphics.Color.TRANSPARENT
                                )
                            )
                        }
                    }

                    LaunchedEffect(appearance.keepScreenOn) {
                        if (appearance.keepScreenOn) {
                            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                        } else {
                            window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                        }
                    }

                    LaunchedEffect(appearance.landscapeLock) {
                        requestedOrientation = if (appearance.landscapeLock) {
                            ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                        } else {
                            ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
                        }
                    }

                    com.luixiang.deskdeck.ui.theme.ProvideAppLocale(language = appearance.language) {
                        DeskDeckTheme(darkTheme = resolvedDarkTheme) {
                            DeskDeckApp(
                                viewModel = deskViewModel,
                                hostTelemetryViewModel = hostTelemetryViewModel
                            )
                        }
                    }
                }

                if (showInitialSplash) {
                    EditorialSplashOverlay(
                        style = initialSplashStyle,
                        isDarkTheme = systemDark,
                        isPreview = false,
                        animationsEnabled = systemAnimationsEnabled,
                        onFinished = { showInitialSplash = false }
                    )
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleShareIntent(intent)
    }

    private fun handleShareIntent(intent: Intent?) {
        if (intent?.action == Intent.ACTION_SEND && intent.type == "text/plain") {
            val sharedText = intent.getStringExtra(Intent.EXTRA_TEXT)
            val sharedSubject = intent.getStringExtra(Intent.EXTRA_SUBJECT)
            deskViewModel.handleSharedText(sharedSubject, sharedText)
            intent.removeExtra(Intent.EXTRA_TEXT)
            intent.removeExtra(Intent.EXTRA_SUBJECT)
        }
    }
}
