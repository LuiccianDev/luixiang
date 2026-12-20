import { useCallback, useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import {
  AlertCircle,
  Mic,
  MicOff,
  RefreshCw,
  RotateCcw,
  SlidersHorizontal,
  Volume2,
  VolumeX,
  X,
} from 'lucide-react';
import type {
  AudioInputDspConfig,
  DictationAudioTuning,
  DictationAutoStopDelayMs,
  MediaInputDeviceOption,
  NotchSfxConfig,
  SfxCategoryId,
  SfxEventId,
} from '../../config/types';
import {
  AMBIENT_CALIBRATION_DURATION_MS,
  computeCalibratedSilenceThreshold,
  DICTATION_SILENCE_PRESET_DB,
  MAX_MANUAL_GAIN_DB,
  MAX_SILENCE_THRESHOLD_DB,
  MIN_MANUAL_GAIN_DB,
  MIN_SILENCE_THRESHOLD_DB,
  resolveSilencePresetForDb,
  rmsToDbfs,
} from '../../engine/dictation';
import { SFX_CATEGORY_DEFINITIONS } from '../../engine/sfx';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { AudioDeviceSelector } from '../DevicePicker';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, SliderRow, ToggleSwitch } from './ui';

interface CalibrationUndoSnapshot {
  silenceThresholdDb: number;
  autoStopSilenceMs: DictationAutoStopDelayMs;
  blockSilentClips: boolean;
  echoCancellation: boolean;
  noiseSuppression: boolean;
}

interface CalibrationState {
  status: 'idle' | 'calibrating' | 'done' | 'error';
  remainingMs: number;
  noiseFloorDb: number | null;
  peakDb: number | null;
  environmentLabel: string | null;
  appliedThresholdDb: number | null;
  appliedEchoCancellation: boolean | null;
  appliedNoiseSuppression: boolean | null;
  previousSnapshot: CalibrationUndoSnapshot | null;
  errorMessage: string | null;
}

const INITIAL_CALIBRATION_STATE: CalibrationState = {
  status: 'idle',
  remainingMs: AMBIENT_CALIBRATION_DURATION_MS,
  noiseFloorDb: null,
  peakDb: null,
  environmentLabel: null,
  appliedThresholdDb: null,
  appliedEchoCancellation: null,
  appliedNoiseSuppression: null,
  previousSnapshot: null,
  errorMessage: null,
};

type MicPermissionHint = 'checking' | 'granted' | 'prompt' | 'denied';

interface AudioSfxTabProps {
  micDevices: MediaInputDeviceOption[];
  selectedMicDeviceId: string;
  refreshingDevices: boolean;
  micActive: boolean;
  isPlaybackActive?: boolean;
  audioInputDsp: AudioInputDspConfig;
  dictationAudioTuning: DictationAudioTuning;
  readMicRmsRef: MutableRefObject<() => number>;
  sfxConfig: NotchSfxConfig;
  silentFocusActive: boolean;
  onSelectMicDevice: (deviceId: string) => void;
  onRefreshMediaDevices: () => void;
  onToggleMic: () => void;
  onEnsureMicActive: () => Promise<boolean>;
  onChangeAudioInputDsp: (patch: Partial<AudioInputDspConfig>) => void;
  onChangeDictationAudioTuning: (patch: Partial<DictationAudioTuning>) => void;
  onResetDictationAudioTuning: () => void;
  onChangeSfxConfig: (patch: Partial<NotchSfxConfig>) => void;
  onToggleSfxCategory: (category: SfxCategoryId) => void;
  onPreviewSfx: (eventId: SfxEventId) => void;
  onResetSfxConfig: () => void;
}

export function AudioSfxTab({
  micDevices,
  selectedMicDeviceId,
  refreshingDevices,
  micActive,
  isPlaybackActive = false,
  audioInputDsp,
  dictationAudioTuning,
  readMicRmsRef,
  sfxConfig,
  silentFocusActive,
  onSelectMicDevice,
  onRefreshMediaDevices,
  onToggleMic,
  onEnsureMicActive,
  onChangeAudioInputDsp,
  onChangeDictationAudioTuning,
  onResetDictationAudioTuning,
  onChangeSfxConfig,
  onToggleSfxCategory,
  onPreviewSfx,
  onResetSfxConfig,
}: AudioSfxTabProps) {
  const { t } = useI18n();
  const [activeSubTab, setActiveSubTab] = useState<'mic' | 'sfx'>('mic');
  const [liveInputDb, setLiveInputDb] = useState<number | null>(null);
  const [calibration, setCalibration] = useState<CalibrationState>(INITIAL_CALIBRATION_STATE);
  const [micPermissionHint, setMicPermissionHint] = useState<MicPermissionHint>(
    micActive ? 'granted' : 'checking'
  );
  const calibrationIntervalRef = useRef<number | null>(null);
  const calibrationSamplesRef = useRef<number[]>([]);
  const mountedRef = useRef(true);
  const latestAudioConfigRef = useRef({
    dictationAudioTuning,
    audioInputDsp,
    isPlaybackActive,
  });
  latestAudioConfigRef.current = {
    dictationAudioTuning,
    audioInputDsp,
    isPlaybackActive,
  };

  const stopCalibrationTimer = useCallback(() => {
    if (calibrationIntervalRef.current !== null) {
      window.clearInterval(calibrationIntervalRef.current);
      calibrationIntervalRef.current = null;
    }
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      stopCalibrationTimer();
    };
  }, [stopCalibrationTimer]);

  useEffect(() => {
    if (!micActive) {
      setLiveInputDb(null);
      return;
    }
    setMicPermissionHint('granted');
    const id = window.setInterval(() => {
      const rawRms = readMicRmsRef.current() / 4.5;
      setLiveInputDb(Math.round(rmsToDbfs(rawRms)));
    }, 80);
    return () => window.clearInterval(id);
  }, [micActive, readMicRmsRef]);

  const handleCancelCalibration = useCallback(() => {
    stopCalibrationTimer();
    calibrationSamplesRef.current = [];
    setCalibration(INITIAL_CALIBRATION_STATE);
  }, [stopCalibrationTimer]);

  const handleStartAmbientCalibration = useCallback(async () => {
    stopCalibrationTimer();
    const {
      dictationAudioTuning: prevTuning,
      audioInputDsp: prevDsp,
    } = latestAudioConfigRef.current;

    const prevSnapshot: CalibrationUndoSnapshot = {
      silenceThresholdDb: prevTuning.silenceThresholdDb,
      autoStopSilenceMs: prevTuning.autoStopSilenceMs,
      blockSilentClips: prevTuning.blockSilentClips,
      echoCancellation: prevDsp.echoCancellation,
      noiseSuppression: prevDsp.noiseSuppression,
    };

    const ready = await onEnsureMicActive();
    if (!mountedRef.current) return;

    if (!ready) {
      setMicPermissionHint('denied');
      setCalibration({
        status: 'error',
        remainingMs: AMBIENT_CALIBRATION_DURATION_MS,
        noiseFloorDb: null,
        peakDb: null,
        environmentLabel: null,
        appliedThresholdDb: null,
        appliedEchoCancellation: null,
        appliedNoiseSuppression: null,
        previousSnapshot: prevSnapshot,
        errorMessage: t('settings.audio.cal.permError'),
      });
      return;
    }

    setMicPermissionHint('granted');
    calibrationSamplesRef.current = [];
    const startedAt = performance.now();

    setCalibration({
      status: 'calibrating',
      remainingMs: AMBIENT_CALIBRATION_DURATION_MS,
      noiseFloorDb: null,
      peakDb: null,
      environmentLabel: null,
      appliedThresholdDb: null,
      appliedEchoCancellation: null,
      appliedNoiseSuppression: null,
      previousSnapshot: prevSnapshot,
      errorMessage: null,
    });

    calibrationIntervalRef.current = window.setInterval(() => {
      if (!mountedRef.current) {
        stopCalibrationTimer();
        return;
      }

      const elapsed = performance.now() - startedAt;
      const rawRms = readMicRmsRef.current() / 4.5;
      const sampleDb = rmsToDbfs(rawRms);
      if (elapsed >= 150) {
        calibrationSamplesRef.current.push(sampleDb);
      }
      setLiveInputDb(Math.round(sampleDb));

      const remaining = Math.max(0, AMBIENT_CALIBRATION_DURATION_MS - elapsed);

      if (elapsed >= AMBIENT_CALIBRATION_DURATION_MS) {
        stopCalibrationTimer();
        const result = computeCalibratedSilenceThreshold(calibrationSamplesRef.current, {
          isPlaybackActive: latestAudioConfigRef.current.isPlaybackActive,
        });
        calibrationSamplesRef.current = [];

        if (!result) {
          setCalibration({
            status: 'error',
            remainingMs: 0,
            noiseFloorDb: null,
            peakDb: null,
            environmentLabel: null,
            appliedThresholdDb: null,
            appliedEchoCancellation: null,
            appliedNoiseSuppression: null,
            previousSnapshot: prevSnapshot,
            errorMessage: t('settings.audio.cal.noSamplesError'),
          });
          return;
        }

        onChangeDictationAudioTuning({
          silenceThresholdDb: result.recommendedThresholdDb,
          silencePreset: result.recommendedPreset,
          blockSilentClips: true,
          autoStopSilenceMs: result.recommendedAutoStopMs,
        });

        onChangeAudioInputDsp({
          echoCancellation: result.recommendedEchoCancellation,
          noiseSuppression: result.recommendedNoiseSuppression,
        });

        setCalibration({
          status: 'done',
          remainingMs: 0,
          noiseFloorDb: result.noiseFloorDb,
          peakDb: result.peakDb,
          environmentLabel: t(
            `settings.audio.cal.env.${result.environmentProfile}` as TranslationKey
          ),
          appliedThresholdDb: result.recommendedThresholdDb,
          appliedEchoCancellation: result.recommendedEchoCancellation,
          appliedNoiseSuppression: result.recommendedNoiseSuppression,
          previousSnapshot: prevSnapshot,
          errorMessage: null,
        });
        return;
      }

      setCalibration((prev) => ({
        ...prev,
        remainingMs: remaining,
      }));
    }, 65);
  }, [
    onChangeAudioInputDsp,
    onChangeDictationAudioTuning,
    onEnsureMicActive,
    readMicRmsRef,
    stopCalibrationTimer,
    t,
  ]);

  useEffect(() => {
    if (micActive) {
      setMicPermissionHint('granted');
      return;
    }

    let cancelled = false;
    const checkPermissionPassive = async () => {
      try {
        if (!navigator.permissions?.query) {
          if (!cancelled) setMicPermissionHint('prompt');
          return;
        }
        const status = await navigator.permissions.query({
          name: 'microphone' as PermissionName,
        });
        if (cancelled || !mountedRef.current) return;

        if (status.state === 'granted') {
          setMicPermissionHint('granted');
        } else if (status.state === 'denied') {
          setMicPermissionHint('denied');
        } else {
          setMicPermissionHint('prompt');
        }
      } catch {
        if (!cancelled) setMicPermissionHint('prompt');
      }
    };

    void checkPermissionPassive();
    return () => {
      cancelled = true;
    };
  }, [micActive]);

  const prevMicDeviceIdRef = useRef(selectedMicDeviceId);
  useEffect(() => {
    if (prevMicDeviceIdRef.current !== selectedMicDeviceId) {
      prevMicDeviceIdRef.current = selectedMicDeviceId;
      stopCalibrationTimer();
      calibrationSamplesRef.current = [];
      setCalibration(INITIAL_CALIBRATION_STATE);
    }
  }, [selectedMicDeviceId, stopCalibrationTimer]);

  const handleUndoCalibration = useCallback(() => {
    const snap = calibration.previousSnapshot;
    if (!snap) return;
    onChangeDictationAudioTuning({
      silenceThresholdDb: snap.silenceThresholdDb,
      silencePreset: resolveSilencePresetForDb(snap.silenceThresholdDb),
      autoStopSilenceMs: snap.autoStopSilenceMs,
      blockSilentClips: snap.blockSilentClips,
    });
    onChangeAudioInputDsp({
      echoCancellation: snap.echoCancellation,
      noiseSuppression: snap.noiseSuppression,
    });
    setCalibration(INITIAL_CALIBRATION_STATE);
  }, [calibration.previousSnapshot, onChangeAudioInputDsp, onChangeDictationAudioTuning]);

  const thresholdPct = Math.max(
    0,
    Math.min(100, ((dictationAudioTuning.silenceThresholdDb + 60) / 60) * 100)
  );
  const liveLevelPct =
    liveInputDb === null ? 0 : Math.max(0, Math.min(100, ((liveInputDb + 60) / 60) * 100));
  const isAboveThreshold =
    liveInputDb !== null && liveInputDb >= dictationAudioTuning.silenceThresholdDb;
  const calibrationProgress =
    calibration.status === 'calibrating'
      ? Math.max(
          0,
          Math.min(1, 1 - calibration.remainingMs / AMBIENT_CALIBRATION_DURATION_MS)
        )
      : 0;

  const activeDspSummary = useMemo(() => {
    const parts: string[] = [];
    parts.push(
      audioInputDsp.autoGainControl
        ? t('settings.audio.dspSummary.agcActive')
        : t('settings.audio.dspSummary.manualGain', { db: dictationAudioTuning.manualGainDb })
    );
    if (audioInputDsp.noiseSuppression) parts.push(t('settings.audio.dspSummary.ns'));
    if (audioInputDsp.echoCancellation) parts.push(t('settings.audio.dspSummary.aec'));
    parts.push(
      t('settings.audio.dspSummary.threshold', { db: dictationAudioTuning.silenceThresholdDb })
    );
    return parts.join(' · ');
  }, [
    audioInputDsp.autoGainControl,
    audioInputDsp.echoCancellation,
    audioInputDsp.noiseSuppression,
    dictationAudioTuning.manualGainDb,
    dictationAudioTuning.silenceThresholdDb,
    t,
  ]);

  const canPlayPreview = sfxConfig.enabled && sfxConfig.volume > 0;

  return (
    <>
      <div
        data-testid="audio-subtabs"
        className="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] pb-3.5"
      >
        <SegmentedControl<'mic' | 'sfx'>
          value={activeSubTab}
          ariaLabel={t('settings.audio.subtabsAria')}
          options={[
            { id: 'mic', label: t('settings.audio.subtab.mic') },
            { id: 'sfx', label: t('settings.audio.subtab.sfx') },
          ]}
          onChange={setActiveSubTab}
        />
      </div>

      {activeSubTab === 'mic' && (
        <>
      {/* 1. Micrófono y DSP */}
      <SectionGroup
        title={t('settings.audio.micSection.title')}
        subtitle={t('settings.audio.micSection.subtitle')}
        action={
          <button
            type="button"
            disabled={refreshingDevices}
            onClick={onRefreshMediaDevices}
            data-testid="settings-refresh-devices"
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white disabled:opacity-50"
          >
            <RefreshCw className={`h-3 w-3 ${refreshingDevices ? 'animate-spin' : ''}`} />
            <span>
              {refreshingDevices
                ? t('settings.audio.detecting')
                : t('settings.audio.detectMics')}
            </span>
          </button>
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <div className="px-4 py-1">
              <AudioDeviceSelector
                devices={micDevices}
                selectedDeviceId={selectedMicDeviceId}
                micActive={micActive}
                refreshing={refreshingDevices}
                dsp={audioInputDsp}
                readMicRmsRef={readMicRmsRef}
                onSelectDevice={onSelectMicDevice}
                onToggleMic={onToggleMic}
                onRefreshDevices={onRefreshMediaDevices}
                onChangeDsp={onChangeAudioInputDsp}
              />
            </div>

            {!audioInputDsp.autoGainControl && (
              <SliderRow
                compact
                label={t('settings.audio.manualGain.title')}
                description={t('settings.audio.manualGain.desc')}
                valueText={`+${dictationAudioTuning.manualGainDb} dB`}
                min={MIN_MANUAL_GAIN_DB}
                max={MAX_MANUAL_GAIN_DB}
                value={dictationAudioTuning.manualGainDb}
                onChange={(nextGain) => onChangeDictationAudioTuning({ manualGainDb: nextGain })}
              />
            )}
          </SettingsCard>
        </div>
      </SectionGroup>

      {/* 2. Calibración de silencio (dBFS) */}
      <SectionGroup
        title={t('settings.audio.calSection.title')}
        subtitle={t('settings.audio.calSection.subtitle')}
        action={
          <button
            type="button"
            data-testid="dictation-reset-audio-btn"
            onClick={() => {
              handleCancelCalibration();
              onResetDictationAudioTuning();
            }}
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white"
          >
            <RotateCcw className="h-3 w-3" />
            {t('settings.audio.resetCalibration')}
          </button>
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <div className="flex flex-wrap items-center justify-between gap-2 bg-white/[0.02] px-4 py-2.5 text-[11px] text-zinc-400">
              <span className="font-mono-tech tabular-nums text-zinc-300">{activeDspSummary}</span>
            </div>

            <SettingRow
              compact
              title={t('settings.audio.sensitivity.title')}
              description={
                dictationAudioTuning.silencePreset === 'custom'
                  ? t('settings.audio.sensitivity.descCustom', {
                      db: dictationAudioTuning.silenceThresholdDb,
                    })
                  : t('settings.audio.sensitivity.descPresets')
              }
            >
              <div
                role="radiogroup"
                aria-label={t('settings.audio.sensitivity.aria')}
                className="inline-flex h-[30px] items-center gap-0.5 rounded-[9px] bg-white/[0.06] p-0.5"
              >
                {(
                  [
                    { id: 'soft', label: t('settings.audio.sensitivity.soft') },
                    { id: 'balanced', label: t('settings.audio.sensitivity.balanced') },
                    { id: 'strict', label: t('settings.audio.sensitivity.strict') },
                  ] as const
                ).map((preset) => {
                  const active = dictationAudioTuning.silencePreset === preset.id;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      role="radio"
                      aria-checked={active}
                      data-testid={`silence-preset-${preset.id}`}
                      onClick={() =>
                        onChangeDictationAudioTuning({
                          silencePreset: preset.id,
                          silenceThresholdDb: DICTATION_SILENCE_PRESET_DB[preset.id],
                        })
                      }
                      className={`inline-flex h-full items-center rounded-[7px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                        active
                          ? 'bg-white font-semibold text-black'
                          : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                      }`}
                    >
                      {preset.label}
                    </button>
                  );
                })}
              </div>
            </SettingRow>

            <div className="flex flex-col pb-4">
              <SliderRow
                compact
                label={t('settings.audio.slider.title')}
                description={t('settings.audio.slider.desc')}
                valueText={`${dictationAudioTuning.silenceThresholdDb} dB`}
                min={MIN_SILENCE_THRESHOLD_DB}
                max={MAX_SILENCE_THRESHOLD_DB}
                value={dictationAudioTuning.silenceThresholdDb}
                onChange={(nextDb) =>
                  onChangeDictationAudioTuning({
                    silenceThresholdDb: nextDb,
                    silencePreset: resolveSilencePresetForDb(nextDb),
                  })
                }
              />

              <div className="mx-4 flex flex-col gap-2.5 rounded-xl border border-white/[0.07] bg-black/30 p-3.5">
            <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-zinc-400">
              <span role="status" aria-live="polite">
                {calibration.status === 'calibrating'
                  ? t('settings.audio.meter.calibrating', {
                      sec: (calibration.remainingMs / 1000).toFixed(1),
                    })
                  : micActive
                    ? isAboveThreshold
                      ? t('settings.audio.meter.voiceAbove')
                      : t('settings.audio.meter.belowThreshold')
                    : micPermissionHint === 'denied'
                      ? t('settings.audio.meter.permDenied')
                      : t('settings.audio.meter.promptCalibrate')}
              </span>
              <span className="font-mono-tech tabular-nums text-zinc-300">
                {t('settings.audio.meter.readout', {
                  live: liveInputDb !== null ? `${liveInputDb} dB` : '— dB',
                  threshold: dictationAudioTuning.silenceThresholdDb,
                })}
              </span>
            </div>

            <div
              aria-hidden="true"
              className="relative h-2 w-full overflow-hidden rounded-full bg-white/[0.07]"
            >
              <div
                className={`h-full rounded-full transition-[width,background-color] duration-75 ${
                  isAboveThreshold ? 'bg-white' : 'bg-zinc-500/75'
                }`}
                style={{ width: `${liveLevelPct}%` }}
              />
              <span
                className="absolute top-0 bottom-0 w-[2px] bg-amber-300/90"
                style={{ left: `${thresholdPct}%` }}
              />
            </div>

            {calibration.status === 'calibrating' && (
              <div
                aria-hidden="true"
                className="h-[2px] w-full overflow-hidden rounded-full bg-white/[0.08]"
              >
                <div
                  className="h-full w-full origin-left bg-amber-300/85 transition-transform duration-75"
                  style={{ transform: `scaleX(${calibrationProgress})` }}
                />
              </div>
            )}

            <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
              <div className="flex flex-wrap items-center gap-2">
                {calibration.status === 'calibrating' ? (
                  <button
                    type="button"
                    data-testid="dictation-cancel-calibrate-btn"
                    onClick={handleCancelCalibration}
                    className="inline-flex h-[30px] items-center gap-1.5 rounded-[8px] border border-white/[0.14] bg-white/[0.06] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.12] focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <X className="h-3.5 w-3.5" />
                    {t('settings.audio.cal.cancel')}
                  </button>
                ) : (
                  <button
                    type="button"
                    data-testid="dictation-auto-calibrate-btn"
                    onClick={() => void handleStartAmbientCalibration()}
                    className="inline-flex h-[30px] items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <SlidersHorizontal className="h-3.5 w-3.5" />
                    {calibration.status === 'done'
                      ? t('settings.audio.cal.recalibrate')
                      : t('settings.audio.cal.start')}
                  </button>
                )}

                <button
                  type="button"
                  data-testid="dictation-live-mic-toggle-btn"
                  onClick={onToggleMic}
                  className={`inline-flex h-[30px] items-center gap-1.5 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                    micActive
                      ? 'bg-rose-500/22 text-rose-200 hover:bg-rose-500/30'
                      : 'border border-white/[0.11] bg-white/[0.04] text-zinc-200 hover:bg-white/[0.10] hover:text-white'
                  }`}
                >
                  {micActive ? <MicOff className="h-3.5 w-3.5" /> : <Mic className="h-3.5 w-3.5" />}
                  {micActive ? t('settings.audio.cal.stopMic') : t('settings.audio.cal.testMic')}
                </button>
              </div>

              {calibration.status === 'done' &&
                calibration.noiseFloorDb !== null &&
                calibration.appliedThresholdDb !== null && (
                  <div
                    role="status"
                    data-testid="dictation-calibration-result"
                    className="flex flex-wrap items-center gap-x-2 gap-y-1 text-[11px] text-zinc-300"
                  >
                    <span className="font-mono-tech tabular-nums">
                      {t('settings.audio.cal.resultSummary', {
                        env: calibration.environmentLabel ?? '',
                        floor: calibration.noiseFloorDb,
                        peakPart:
                          calibration.peakDb !== null
                            ? t('settings.audio.cal.peakPart', { peak: calibration.peakDb })
                            : '',
                        threshold: calibration.appliedThresholdDb,
                        aec: calibration.appliedEchoCancellation
                          ? t('settings.audio.cal.on')
                          : t('settings.audio.cal.off'),
                        ns: calibration.appliedNoiseSuppression
                          ? t('settings.audio.cal.on')
                          : t('settings.audio.cal.off'),
                      })}
                    </span>
                    {calibration.previousSnapshot !== null && (
                      <button
                        type="button"
                        data-testid="dictation-undo-calibrate-btn"
                        onClick={handleUndoCalibration}
                        className="font-medium whitespace-nowrap text-zinc-400 underline-offset-2 transition-colors hover:text-white hover:underline"
                      >
                        {t('common.undo')}
                      </button>
                    )}
                  </div>
                )}
            </div>

            {calibration.status === 'error' && calibration.errorMessage && (
              <div
                role="alert"
                data-testid="dictation-calibration-error"
                className="flex items-center gap-2 pt-0.5 text-[11.5px] text-rose-300"
              >
                <AlertCircle className="h-3.5 w-3.5 shrink-0 text-rose-400" />
                <span>{calibration.errorMessage}</span>
              </div>
            )}
          </div>
        </div>

            <SettingRow
              compact
              title={t('settings.audio.blockSilent.title')}
              description={t('settings.audio.blockSilent.desc')}
            >
              <ToggleSwitch
                checked={dictationAudioTuning.blockSilentClips}
                label={t('settings.audio.blockSilent.title')}
                onToggle={() =>
                  onChangeDictationAudioTuning({
                    blockSilentClips: !dictationAudioTuning.blockSilentClips,
                  })
                }
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.audio.autoStop.title')}
              description={t('settings.audio.autoStop.desc')}
            >
              <div className="flex items-center gap-3">
                {dictationAudioTuning.autoStopOnSilence && (
                  <SegmentedControl<`${DictationAutoStopDelayMs}`>
                    ariaLabel={t('settings.audio.autoStop.aria')}
                    value={`${dictationAudioTuning.autoStopSilenceMs}`}
                    onChange={(val) =>
                      onChangeDictationAudioTuning({
                        autoStopSilenceMs: Number(val) as DictationAutoStopDelayMs,
                      })
                    }
                    options={[
                      { id: '1500', label: '1.5 s' },
                      { id: '2500', label: '2.5 s' },
                      { id: '4000', label: '4.0 s' },
                    ]}
                  />
                )}
                <ToggleSwitch
                  checked={dictationAudioTuning.autoStopOnSilence}
                  label={t('settings.audio.autoStop.title')}
                  onToggle={() =>
                    onChangeDictationAudioTuning({
                      autoStopOnSilence: !dictationAudioTuning.autoStopOnSilence,
                    })
                  }
                />
              </div>
            </SettingRow>
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}

      {activeSubTab === 'sfx' && (
        /* 3. Efectos de sonido (Glass Marimba SFX) */
        <SectionGroup
        title={t('settings.audio.sfxSection.title')}
        subtitle={t('settings.audio.sfxSection.subtitle')}
        action={
          <button
            type="button"
            onClick={onResetSfxConfig}
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white"
          >
            <RotateCcw className="h-3 w-3" />
            <span>{t('settings.audio.sfxSection.reset')}</span>
          </button>
        }
      >
        <div className="flex flex-col gap-3 pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.audio.sfx.enabledTitle')}
              description={
                sfxConfig.enabled
                  ? t('settings.audio.sfx.enabledDescOn')
                  : t('settings.audio.sfx.enabledDescOff')
              }
            >
              <div className="flex items-center gap-3">
                <span
                  className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${
                    sfxConfig.enabled
                      ? 'border-emerald-400/25 bg-emerald-500/[0.12] text-emerald-300'
                      : 'border-white/[0.08] bg-white/[0.03] text-zinc-400'
                  }`}
                >
                  {sfxConfig.enabled ? (
                    <Volume2 className="h-3 w-3" />
                  ) : (
                    <VolumeX className="h-3 w-3" />
                  )}
                  <span>
                    {sfxConfig.enabled
                      ? t('settings.audio.sfx.active')
                      : t('settings.audio.sfx.muted')}
                  </span>
                </span>
                <ToggleSwitch
                  checked={sfxConfig.enabled}
                  label={t('settings.audio.sfx.enabledTitle')}
                  onToggle={() => onChangeSfxConfig({ enabled: !sfxConfig.enabled })}
                />
              </div>
            </SettingRow>

            <SliderRow
              compact
              label={t('settings.audio.sfx.volumeTitle')}
              description={t('settings.audio.sfx.volumeDesc')}
              valueText={`${sfxConfig.volume}%`}
              min={0}
              max={100}
              value={sfxConfig.volume}
              onChange={(volume) => onChangeSfxConfig({ volume })}
            />

            <SettingRow
              compact
              title={t('settings.audio.sfx.respectDndTitle')}
              description={
                silentFocusActive
                  ? t('settings.audio.sfx.respectDndDescActive')
                  : t('settings.audio.sfx.respectDndDescIdle')
              }
            >
              <ToggleSwitch
                checked={sfxConfig.respectSilentFocus}
                label={t('settings.audio.sfx.respectDndTitle')}
                onToggle={() =>
                  onChangeSfxConfig({ respectSilentFocus: !sfxConfig.respectSilentFocus })
                }
              />
            </SettingRow>
          </SettingsCard>

          <div
            className={`grid grid-cols-1 gap-2.5 transition-opacity sm:grid-cols-2 ${
              sfxConfig.enabled ? '' : 'opacity-50'
            }`}
          >
            {SFX_CATEGORY_DEFINITIONS.map((cat) => {
              const enabled = sfxConfig.categories[cat.id];
              const title = t(`settings.audio.sfx.cat.${cat.id}.title` as TranslationKey);
              const desc = t(`settings.audio.sfx.cat.${cat.id}.desc` as TranslationKey);
              return (
                <div
                  key={cat.id}
                  className={`flex flex-col justify-between gap-3 rounded-xl border p-3.5 transition-colors ${
                    enabled && sfxConfig.enabled
                      ? 'border-white/[0.11] bg-white/[0.03]'
                      : 'border-white/[0.06] bg-white/[0.01]'
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex min-w-0 flex-col gap-0.5">
                      <span className="text-[13px] font-medium text-white">{title}</span>
                      <span className="text-[11.5px] leading-snug text-zinc-400">{desc}</span>
                    </div>
                    <ToggleSwitch
                      checked={enabled}
                      disabled={!sfxConfig.enabled}
                      label={title}
                      onToggle={() => onToggleSfxCategory(cat.id)}
                    />
                  </div>
                  <div className="flex justify-end">
                    <button
                      type="button"
                      disabled={!canPlayPreview || !enabled}
                      onClick={() => onPreviewSfx(cat.previewEvent)}
                      data-testid={`sfx-preview-${cat.id}`}
                      className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.11] bg-white/[0.04] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white disabled:pointer-events-none disabled:opacity-40"
                    >
                      <Volume2 className="h-3 w-3" />
                      <span>{t('settings.audio.sfx.testBtn')}</span>
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </SectionGroup>
      )}
    </>
  );
}
