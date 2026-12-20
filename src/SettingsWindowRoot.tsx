import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { SettingsPanel } from './components/SettingsPanel';
import type { SettingsTabId } from './components/settings/types';
import { toggleMcpPermissionWithDependencies } from './engine/connections';
import {
  listenNativeEvent,
  nativeCloseSettingsWindow,
  nativeControlSettingsWindow,
  nativeRelaySettingsEvent,
} from './engine/nativeIpc';
import {
  applyOptimisticSettingsAction,
  encodeFileToBridgePayload,
  normalizeSettingsTabId,
  parseSettingsWindowParams,
  type SettingsBridgeAction,
  type SettingsSnapshotPayload,
} from './engine/settingsBridge';
import type { CustomWallpaperData } from './engine/wallpaper';
import { resolveInitialLanguage, type AppLanguage } from './i18n';
import { I18nProvider, useI18n } from './i18n/I18nContext';

const CONTINUOUS_SLIDER_ACTIONS = new Set<SettingsBridgeAction['type']>([
  'changeSideVolume',
  'changeSideBrightness',
  'changeNotchSurfaceOpacity',
  'changeSettingsGlowLevel',
  'springChange',
  'changeDictationAudioTuning',
  'changeWallpaperDimming',
]);

function mergeThrottledAction(
  prev: SettingsBridgeAction | undefined,
  next: SettingsBridgeAction
): SettingsBridgeAction {
  if (!prev || prev.type !== next.type) return next;
  if (prev.type === 'springChange' && next.type === 'springChange') {
    return { type: 'springChange', patch: { ...prev.patch, ...next.patch } };
  }
  if (
    prev.type === 'changeDictationAudioTuning' &&
    next.type === 'changeDictationAudioTuning'
  ) {
    return {
      type: 'changeDictationAudioTuning',
      patch: { ...prev.patch, ...next.patch },
    };
  }
  return next;
}

export function SettingsWindowRoot() {
  const initialParams = useMemo(
    () =>
      parseSettingsWindowParams(
        typeof window !== 'undefined' ? window.location.search : ''
      ),
    []
  );

  const [snapshot, setSnapshot] = useState<SettingsSnapshotPayload | null>(null);
  const [customWallpaper, setCustomWallpaper] = useState<CustomWallpaperData | null>(null);
  const [activeInitialTab, setActiveInitialTab] = useState<SettingsTabId>(
    initialParams.initialTab
  );
  const [calibrationSeq, setCalibrationSeq] = useState<number>(
    initialParams.triggerCalibration ? 1 : 0
  );
  const [windowVisible, setWindowVisible] = useState<boolean>(!initialParams.startHidden);

  const latestMicRmsRef = useRef<number>(0);
  const readMicRmsRef = useRef<() => number>(() => latestMicRmsRef.current);
  const pendingEnsureMicResolversRef = useRef<Map<string, (ok: boolean) => void>>(new Map());
  const requestSeqRef = useRef(0);

  const pendingThrottledActionsRef = useRef<Map<string, SettingsBridgeAction>>(new Map());
  const throttleTimerRef = useRef<number | null>(null);
  const lastContinuousAtRef = useRef<number>(0);
  const deferredSnapshotRef = useRef<SettingsSnapshotPayload | null>(null);
  const snapshotSettleTimerRef = useRef<number | null>(null);

  const flushThrottledActions = useCallback(() => {
    if (throttleTimerRef.current !== null) {
      window.clearTimeout(throttleTimerRef.current);
      throttleTimerRef.current = null;
    }
    const queue = pendingThrottledActionsRef.current;
    if (queue.size === 0) return;
    const actions = Array.from(queue.values());
    queue.clear();
    for (const action of actions) {
      void nativeRelaySettingsEvent('main', 'settings:action', action);
    }
  }, []);

  const sendAction = useCallback(
    (action: SettingsBridgeAction) => {
      setSnapshot((prev) => (prev ? applyOptimisticSettingsAction(prev, action) : prev));

      if (CONTINUOUS_SLIDER_ACTIONS.has(action.type)) {
        lastContinuousAtRef.current = performance.now();
        const prevQueued = pendingThrottledActionsRef.current.get(action.type);
        pendingThrottledActionsRef.current.set(
          action.type,
          mergeThrottledAction(prevQueued, action)
        );
        if (throttleTimerRef.current === null) {
          throttleTimerRef.current = window.setTimeout(() => {
            throttleTimerRef.current = null;
            flushThrottledActions();
          }, 32);
        }
        return;
      }

      void nativeRelaySettingsEvent('main', 'settings:action', action);
    },
    [flushThrottledActions]
  );

  useEffect(() => {
    document.documentElement.dataset.nativeDesktop = 'true';
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    const applyIncomingSnapshot = (payload: SettingsSnapshotPayload) => {
      setSnapshot(payload);
      if (!payload.hasCustomWallpaper) {
        setCustomWallpaper(null);
      }
    };

    void Promise.all([
      listenNativeEvent<SettingsSnapshotPayload>('settings:snapshot', (payload) => {
        if (cancelled || !payload) return;
        const sinceContinuous = performance.now() - lastContinuousAtRef.current;
        if (pendingThrottledActionsRef.current.size > 0 || sinceContinuous < 160) {
          deferredSnapshotRef.current = payload;
          if (snapshotSettleTimerRef.current !== null) {
            window.clearTimeout(snapshotSettleTimerRef.current);
          }
          snapshotSettleTimerRef.current = window.setTimeout(() => {
            snapshotSettleTimerRef.current = null;
            if (!cancelled && deferredSnapshotRef.current) {
              const latest = deferredSnapshotRef.current;
              deferredSnapshotRef.current = null;
              applyIncomingSnapshot(latest);
            }
          }, 180);
          return;
        }
        deferredSnapshotRef.current = null;
        if (snapshotSettleTimerRef.current !== null) {
          window.clearTimeout(snapshotSettleTimerRef.current);
          snapshotSettleTimerRef.current = null;
        }
        applyIncomingSnapshot(payload);
      }),
      listenNativeEvent<{ customWallpaper: CustomWallpaperData | null }>(
        'settings:wallpaper_data',
        (payload) => {
          if (cancelled || !payload) return;
          setCustomWallpaper(payload.customWallpaper ?? null);
        }
      ),
      listenNativeEvent<{ rms: number }>('settings:mic_rms', (payload) => {
        if (cancelled || typeof payload?.rms !== 'number') return;
        latestMicRmsRef.current = payload.rms;
      }),
      listenNativeEvent<{ requestId: string; value: boolean }>(
        'settings:action_result',
        (payload) => {
          if (cancelled || !payload?.requestId) return;
          const resolver = pendingEnsureMicResolversRef.current.get(payload.requestId);
          if (resolver) {
            pendingEnsureMicResolversRef.current.delete(payload.requestId);
            resolver(Boolean(payload.value));
          }
        }
      ),
      listenNativeEvent<{ initialTab?: string; triggerCalibration?: boolean }>(
        'settings:focus_tab',
        (payload) => {
          if (cancelled || !payload) return;
          if (payload.initialTab) {
            setActiveInitialTab(normalizeSettingsTabId(payload.initialTab));
          }
          if (payload.triggerCalibration) {
            setCalibrationSeq((s) => s + 1);
          }
        }
      ),
      listenNativeEvent<{ visible: boolean }>('settings:visibility', (payload) => {
        if (cancelled || typeof payload?.visible !== 'boolean') return;
        if (payload.visible) {
          setWindowVisible(true);
          void nativeRelaySettingsEvent('main', 'settings:request_snapshot', {});
        } else {
          flushThrottledActions();
          setWindowVisible(false);
        }
      }),
    ]).then((fns) => {
      if (cancelled) {
        fns.forEach((fn) => fn());
      } else {
        unlisteners.push(...fns);
        void nativeRelaySettingsEvent('main', 'settings:request_snapshot', {});
      }
    });

    const pendingResolvers = pendingEnsureMicResolversRef.current;
    return () => {
      cancelled = true;
      flushThrottledActions();
      if (snapshotSettleTimerRef.current !== null) {
        window.clearTimeout(snapshotSettleTimerRef.current);
        snapshotSettleTimerRef.current = null;
      }
      unlisteners.forEach((fn) => fn());
      pendingResolvers.forEach((resolve) => resolve(false));
      pendingResolvers.clear();
    };
  }, [flushThrottledActions]);

  const handleEnsureMicActive = useCallback(() => {
    requestSeqRef.current += 1;
    const requestId = `mic-req-${Date.now()}-${requestSeqRef.current}`;
    return new Promise<boolean>((resolve) => {
      const timeout = window.setTimeout(() => {
        pendingEnsureMicResolversRef.current.delete(requestId);
        resolve(false);
      }, 8000);
      pendingEnsureMicResolversRef.current.set(requestId, (ok) => {
        window.clearTimeout(timeout);
        resolve(ok);
      });
      sendAction({ type: 'ensureMicActive', requestId });
    });
  }, [sendAction]);

  const handleClose = useCallback(() => {
    flushThrottledActions();
    setWindowVisible(false);
    void nativeCloseSettingsWindow();
  }, [flushThrottledActions]);

  const snapshotPermissionsRef = useRef(snapshot?.mcpConfig.permissions);
  snapshotPermissionsRef.current = snapshot?.mcpConfig.permissions;

  const panelHandlers = useMemo(
    () => ({
      onStartWindowDrag: () => {
        void nativeControlSettingsWindow('start_dragging');
      },
      onMinimizeWindow: () => {
        void nativeControlSettingsWindow('minimize');
      },
      onChangeEyeConfig: (patch: Parameters<typeof SettingsPanel>[0]['onChangeEyeConfig'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeEyeConfig', patch }),
      onToggleEyeGesture: (gesture: Parameters<typeof SettingsPanel>[0]['onToggleEyeGesture'] extends (g: infer G) => void ? G : never) =>
        sendAction({ type: 'toggleEyeGesture', gesture }),
      onPreviewEyeGesture: (gesture: Parameters<typeof SettingsPanel>[0]['onPreviewEyeGesture'] extends (g: infer G) => void ? G : never) =>
        sendAction({ type: 'previewEyeGesture', gesture }),
      onResetEyeConfig: () => sendAction({ type: 'resetEyeConfig' }),
      onChangeSfxConfig: (patch: Parameters<typeof SettingsPanel>[0]['onChangeSfxConfig'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeSfxConfig', patch }),
      onToggleSfxCategory: (category: Parameters<typeof SettingsPanel>[0]['onToggleSfxCategory'] extends (c: infer C) => void ? C : never) =>
        sendAction({ type: 'toggleSfxCategory', category }),
      onPreviewSfx: (eventId: Parameters<typeof SettingsPanel>[0]['onPreviewSfx'] extends (e: infer E) => void ? E : never) =>
        sendAction({ type: 'previewSfx', eventId }),
      onResetSfxConfig: () => sendAction({ type: 'resetSfxConfig' }),
      onSelectMicDevice: (deviceId: string) => sendAction({ type: 'selectMicDevice', deviceId }),
      onSelectCameraDevice: (deviceId: string) =>
        sendAction({ type: 'selectCameraDevice', deviceId }),
      onRefreshMediaDevices: () => sendAction({ type: 'refreshMediaDevices' }),
      onChangeAudioInputDsp: (patch: Parameters<typeof SettingsPanel>[0]['onChangeAudioInputDsp'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeAudioInputDsp', patch }),
      onToggleFaceIdHelloEnabled: () => sendAction({ type: 'toggleFaceIdHelloEnabled' }),
      onChangeFaceIdHelloConfig: (patch: Parameters<typeof SettingsPanel>[0]['onChangeFaceIdHelloConfig'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeFaceIdHelloConfig', patch }),
      onToggleVaultRequireWindowsHello: () =>
        sendAction({ type: 'toggleVaultRequireWindowsHello' }),
      onTestWindowsHello: () => sendAction({ type: 'testWindowsHello' }),
      onLockWindowsHello: () => sendAction({ type: 'lockWindowsHello' }),
      onSelectMonitor: (id: string) => sendAction({ type: 'selectMonitor', id }),
      onRefreshMonitors: () => sendAction({ type: 'refreshMonitors' }),
      onSelectNotchScale: (scale: Parameters<typeof SettingsPanel>[0]['onSelectNotchScale'] extends (s: infer S) => void ? S : never) =>
        sendAction({ type: 'selectNotchScale', scale }),
      onChangeMonitorCount: (count: Parameters<typeof SettingsPanel>[0]['onChangeMonitorCount'] extends (c: infer C) => void ? C : never) =>
        sendAction({ type: 'changeMonitorCount', count }),
      onSelectBackdrop: (backdrop: Parameters<typeof SettingsPanel>[0]['onSelectBackdrop'] extends (b: infer B) => void ? B : never) =>
        sendAction({ type: 'selectBackdrop', backdrop }),
      onSelectWallpaperPreset: (presetId: Parameters<typeof SettingsPanel>[0]['onSelectWallpaperPreset'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'selectWallpaperPreset', presetId }),
      onSelectWallpaperHarmonyMode: (mode: Parameters<typeof SettingsPanel>[0]['onSelectWallpaperHarmonyMode'] extends (m: infer M) => void ? M : never) =>
        sendAction({ type: 'selectWallpaperHarmonyMode', mode }),
      onUploadWallpaperFile: (file: File) => {
        void encodeFileToBridgePayload(file).then((encoded) =>
          sendAction({ type: 'uploadWallpaperFile', file: encoded })
        );
      },
      onClearCustomWallpaper: () => sendAction({ type: 'clearCustomWallpaper' }),
      onChangeWallpaperDimming: (value: number) =>
        sendAction({ type: 'changeWallpaperDimming', value }),
      onChangeNotchSurfaceOpacity: (value: number) =>
        sendAction({ type: 'changeNotchSurfaceOpacity', value }),
      onToggleGrid: () => sendAction({ type: 'toggleGrid' }),
      onToggleAutostart: () => sendAction({ type: 'toggleAutostart' }),
      onSyncFromWindowsWallpaper: () => sendAction({ type: 'syncFromWindowsWallpaper' }),
      onApplyWallpaperToWindows: () => sendAction({ type: 'applyWallpaperToWindows' }),
      onResetPreferences: () => sendAction({ type: 'resetPreferences' }),
      onSelectShellStyle: (style: Parameters<typeof SettingsPanel>[0]['onSelectShellStyle'] extends (s: infer S) => void ? S : never) =>
        sendAction({ type: 'selectShellStyle', style }),
      onSelectFloatingDockVisibility: (visibility: Parameters<typeof SettingsPanel>[0]['onSelectFloatingDockVisibility'] extends (v: infer V) => void ? V : never) =>
        sendAction({ type: 'selectFloatingDockVisibility', visibility }),
      onSelectMiniNotchIdleMode: (mode: Parameters<typeof SettingsPanel>[0]['onSelectMiniNotchIdleMode'] extends (m: infer M) => void ? M : never) =>
        sendAction({ type: 'selectMiniNotchIdleMode', mode }),
      onToggleStayAwake: () => sendAction({ type: 'toggleStayAwake' }),
      onToggleAutoOpenOnAlert: () => sendAction({ type: 'toggleAutoOpenOnAlert' }),
      onToggleHover: () => sendAction({ type: 'toggleHover' }),
      onToggleDock: () => sendAction({ type: 'toggleDock' }),
      onTogglePlay: () => sendAction({ type: 'togglePlay' }),
      onSelectView: (view: Parameters<typeof SettingsPanel>[0]['onSelectView'] extends (v: infer V) => void ? V : never) =>
        sendAction({ type: 'selectView', view }),
      onSelectLanguage: (language: AppLanguage) =>
        sendAction({ type: 'selectLanguage', language }),
      onTestCameraPreview: () => sendAction({ type: 'testCameraPreview' }),
      onToggleCarouselModule: (id: Parameters<typeof SettingsPanel>[0]['onToggleCarouselModule'] extends (i: infer I) => void ? I : never) =>
        sendAction({ type: 'toggleCarouselModule', id }),
      onToggleSideEnabled: () => sendAction({ type: 'toggleSideEnabled' }),
      onSelectSideEdge: (edge: Parameters<typeof SettingsPanel>[0]['onSelectSideEdge'] extends (e: infer E) => void ? E : never) =>
        sendAction({ type: 'selectSideEdge', edge }),
      onSelectSideMode: (mode: Parameters<typeof SettingsPanel>[0]['onSelectSideMode'] extends (m: infer M) => void ? M : never) =>
        sendAction({ type: 'selectSideMode', mode }),
      onSwitchSideHudChannel: (channel: 'volume' | 'brightness') =>
        sendAction({ type: 'switchSideHudChannel', channel }),
      onChangeSideVolume: (value: number) => sendAction({ type: 'changeSideVolume', value }),
      onChangeSideBrightness: (value: number) =>
        sendAction({ type: 'changeSideBrightness', value }),
      onSelectSideFocusMode: (focus: Parameters<typeof SettingsPanel>[0]['onSelectSideFocusMode'] extends (f: infer F) => void ? F : never) =>
        sendAction({ type: 'selectSideFocusMode', focus }),
      onRefreshBrightnessMonitors: () => sendAction({ type: 'refreshBrightnessMonitors' }),
      onSelectBrightnessTargetMode: (mode: 'all' | 'primary') =>
        sendAction({ type: 'selectBrightnessTargetMode', mode }),
      onToggleBrightnessMonitor: (monitorId: string) =>
        sendAction({ type: 'toggleBrightnessMonitor', monitorId }),
      onSelectDictationPlacement: (placement: Parameters<typeof SettingsPanel>[0]['onSelectDictationPlacement'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'selectDictationPlacement', placement }),
      onSelectSideDictationScale: (scale: Parameters<typeof SettingsPanel>[0]['onSelectSideDictationScale'] extends (s: infer S) => void ? S : never) =>
        sendAction({ type: 'selectSideDictationScale', scale }),
      onToggleMic: () => sendAction({ type: 'toggleMic' }),
      onEnsureMicActive: handleEnsureMicActive,
      onSelectDictAgentMode: (mode: Parameters<typeof SettingsPanel>[0]['onSelectDictAgentMode'] extends (m: infer M) => void ? M : never) =>
        sendAction({ type: 'selectDictAgentMode', mode }),
      onToggleDictationAutoInject: (enabled: boolean) =>
        sendAction({ type: 'toggleDictationAutoInject', enabled }),
      onToggleDictationKeepClipboardBackup: (enabled: boolean) =>
        sendAction({ type: 'toggleDictationKeepClipboardBackup', enabled }),
      onChangeDictationAudioTuning: (patch: Parameters<typeof SettingsPanel>[0]['onChangeDictationAudioTuning'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeDictationAudioTuning', patch }),
      onResetDictationAudioTuning: () => sendAction({ type: 'resetDictationAudioTuning' }),
      onTestDictation: () => sendAction({ type: 'testDictation' }),
      onUploadDictationAudio: (file: File) => {
        void encodeFileToBridgePayload(file).then((encoded) =>
          sendAction({ type: 'uploadDictationAudio', file: encoded })
        );
      },
      onCopyDictationText: (text: string) => sendAction({ type: 'copyDictationText', text }),
      onUndoDictationPaste: () => sendAction({ type: 'undoDictationPaste' }),
      onSelectEngine: (engine: Parameters<typeof SettingsPanel>[0]['onSelectEngine'] extends (e: infer E) => void ? E : never) =>
        sendAction({ type: 'selectEngine', engine }),
      onSelectAuroraPreset: (preset: Parameters<typeof SettingsPanel>[0]['onSelectAuroraPreset'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'selectAuroraPreset', preset }),
      onCustomHexChange: (hex: string) => sendAction({ type: 'customHexChange', hex }),
      onSpringChange: (patch: Parameters<typeof SettingsPanel>[0]['onSpringChange'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'springChange', patch }),
      onResetSpring: () => sendAction({ type: 'resetSpring' }),
      onChangeSettingsGlowLevel: (value: number) =>
        sendAction({ type: 'changeSettingsGlowLevel', value }),
      onToggleMusicBeatSync: () => sendAction({ type: 'toggleMusicBeatSync' }),
      onToggleHighFrequencyMode: () => sendAction({ type: 'toggleHighFrequencyMode' }),
      onChangeCameraVoiceShortcutKey: (letter: string) =>
        sendAction({ type: 'changeCameraVoiceShortcutKey', letter }),
      onTriggerCameraVoiceCommand: () => sendAction({ type: 'triggerCameraVoiceCommand' }),
      onChangeQuickActionShortcut: (
        actionId: Parameters<NonNullable<Parameters<typeof SettingsPanel>[0]['onChangeQuickActionShortcut']>>[0],
        shortcut: string
      ) => sendAction({ type: 'changeQuickActionShortcut', actionId, shortcut }),
      onResetQuickActionShortcuts: () => sendAction({ type: 'resetQuickActionShortcuts' }),
      onExecuteQuickAction: (
        actionId: Parameters<NonNullable<Parameters<typeof SettingsPanel>[0]['onExecuteQuickAction']>>[0]
      ) => sendAction({ type: 'executeQuickAction', actionId }),
      onChangeAndroidBridge: (patch: Parameters<typeof SettingsPanel>[0]['onChangeAndroidBridge'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeAndroidBridge', patch }),
      onToggleAndroidCapability: (id: Parameters<typeof SettingsPanel>[0]['onToggleAndroidCapability'] extends (i: infer I) => void ? I : never) =>
        sendAction({ type: 'toggleAndroidCapability', id }),
      onRevokeAndroidDevice: (deviceId: string) =>
        sendAction({ type: 'revokeAndroidDevice', deviceId }),
      onChangeMcpConfig: (patch: Parameters<typeof SettingsPanel>[0]['onChangeMcpConfig'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'changeMcpConfig', patch }),
      onToggleMcpPermission: (id: Parameters<typeof SettingsPanel>[0]['onToggleMcpPermission'] extends (i: infer I) => void ? I : never) => {
        const currentPerms = snapshotPermissionsRef.current;
        if (!currentPerms) {
          return { blockedReason: null, autoDisabled: [] };
        }
        const result = toggleMcpPermissionWithDependencies(currentPerms, id);
        if (result.changed) {
          sendAction({ type: 'toggleMcpPermission', id });
        }
        return {
          blockedReason: result.blockedReason,
          autoDisabled: result.autoDisabled,
        };
      },
      onApplyMcpPermissionPreset: (presetId: Parameters<typeof SettingsPanel>[0]['onApplyMcpPermissionPreset'] extends (p: infer P) => void ? P : never) =>
        sendAction({ type: 'applyMcpPermissionPreset', presetId }),
      onToggleMcpClientConnected: (clientId: Parameters<typeof SettingsPanel>[0]['onToggleMcpClientConnected'] extends (c: infer C) => void ? C : never) =>
        sendAction({ type: 'toggleMcpClientConnected', clientId }),
      onRecordAndroidAudit: (
        action: string,
        outcome: Parameters<typeof SettingsPanel>[0]['onRecordAndroidAudit'] extends (a: string, o: infer O, c: string) => void ? O : never,
        client: string
      ) => sendAction({ type: 'recordAndroidAudit', action, outcome, client }),
      onClearConnectionAudit: () => sendAction({ type: 'clearConnectionAudit' }),
      onSelectAskAiProfile: (profile: Parameters<typeof SettingsPanel>[0]['askAiProfile']) =>
        sendAction({ type: 'selectAskAiProfile', profile }),
      onTriggerPulse: () => sendAction({ type: 'triggerPulse' }),
      onClose: handleClose,
    }),
    [handleClose, handleEnsureMicActive, sendAction]
  );

  const activeLanguage = useMemo(
    () => snapshot?.language ?? resolveInitialLanguage(),
    [snapshot?.language]
  );

  return (
    <I18nProvider language={activeLanguage}>
      {!snapshot ? (
        <SettingsWindowLoadingFallback />
      ) : (
        <SettingsPanel
          {...snapshot}
          language={activeLanguage}
          isNativeDesktopHost={snapshot.isNativeDesktopHost ?? true}
          open={true}
          active={windowVisible}
          initialTab={activeInitialTab}
          customWallpaper={customWallpaper}
          readMicRmsRef={readMicRmsRef}
          calibrationTriggerSeq={Math.max(snapshot.calibrationTriggerSeq ?? 0, calibrationSeq)}
          windowMode="standalone"
          {...panelHandlers}
        />
      )}
    </I18nProvider>
  );
}

function SettingsWindowLoadingFallback() {
  const { t } = useI18n();
  return (
    <div className="flex h-screen w-screen items-center justify-center bg-[#06070A] text-[12.5px] text-zinc-400 select-none">
      {t('settingsWindow.loading')}
    </div>
  );
}
