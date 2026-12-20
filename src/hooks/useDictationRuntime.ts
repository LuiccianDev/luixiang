import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type Dispatch,
  type MutableRefObject,
  type SetStateAction,
} from 'react';
import type {
  AudioInputDspConfig,
  AudioSimMode,
  ClipboardItem,
  DictAgentMode,
  DictationAudioTuning,
  DictationPlacement,
  DictationSessionResult,
  DictationSource,
  LocalSpeechPreviewState,
  MediaInputDeviceOption,
  NotchEyeGestureId,
  RichClipboardCard,
  SideDictationPhase,
  ViewId,
} from '../config/types';
import {
  buildAudioConstraints,
  DEFAULT_DEVICE_ID,
  INITIAL_AUDIO_INPUT_DSP,
  normalizeMediaDevices,
  resolveSelectedDeviceId,
} from '../engine/devices';
import {
  countTranscriptWords,
  createSilenceGateState,
  dbToLinearGain,
  DEFAULT_DICTATION_AUDIO_TUNING,
  DEFAULT_DICTATION_PLACEMENT,
  normalizeAudioMimeType,
  normalizeDictationAudioTuning,
  resolveTopDictationView,
  shouldSkipSilentRecording,
  stepSilenceGateState,
  validateAudioUploadCandidate,
  type SilenceGateTrackerState,
} from '../engine/dictation';
import {
  applySmartPasteToElement,
  blobToBase64,
  isEditableElement,
  pickPreferredRecorderMimeType,
  startLocalSpeechPreview,
  transcribeAudioViaApi,
  undoSmartPaste,
  type LocalSpeechPreviewHandle,
  type SmartPasteUndoSnapshot,
} from '../engine/dictationClient';
import { isNativeDesktop, nativeDictationInjectText } from '../engine/nativeIpc';
import {
  formatCameraVoiceShortcutLabel,
  matchCameraVoiceCommand,
} from '../engine/shortcuts';
import { getIntlLocale, translate, type AppLanguage } from '../i18n';

export interface UseDictationRuntimeParams {
  language?: AppLanguage;
  view: ViewId;
  lastModule: ViewId;
  setView: Dispatch<SetStateAction<ViewId>>;
  selectViewRef: MutableRefObject<(v: ViewId) => void>;
  audioMode: AudioSimMode;
  setAudioMode: Dispatch<SetStateAction<AudioSimMode>>;
  dictationPlacement: DictationPlacement;
  setDictationPlacement: Dispatch<SetStateAction<DictationPlacement>>;
  sideDictPhase: SideDictationPhase;
  setSideDictPhase: Dispatch<SetStateAction<SideDictationPhase>>;
  setClipboard: Dispatch<SetStateAction<ClipboardItem[]>>;
  setRichClipboard: Dispatch<SetStateAction<RichClipboardCard[]>>;
  settingsModalOpen: boolean;
  closeSettingsSurface: () => void;
  cameraVoiceShortcutKey: string;
  showToast: (msg: string) => void;
  triggerEyeContextReaction: (mood: NotchEyeGestureId) => void;
  onAskAiTranscript?: (text: string) => void;
  onPulse: () => void;
}

export function useDictationRuntime({
  language = 'es',
  view,
  lastModule,
  setView,
  selectViewRef,
  audioMode,
  setAudioMode,
  dictationPlacement,
  setDictationPlacement,
  sideDictPhase,
  setSideDictPhase,
  setClipboard,
  setRichClipboard,
  settingsModalOpen,
  closeSettingsSurface,
  cameraVoiceShortcutKey,
  showToast,
  triggerEyeContextReaction,
  onAskAiTranscript,
  onPulse,
}: UseDictationRuntimeParams) {
  const languageRef = useRef<AppLanguage>(language);
  languageRef.current = language;
  const [micActive, setMicActive] = useState(false);
  const [micDevices, setMicDevices] = useState<MediaInputDeviceOption[]>(() =>
    normalizeMediaDevices([], 'audioinput')
  );
  const [cameraDevices, setCameraDevices] = useState<MediaInputDeviceOption[]>(() =>
    normalizeMediaDevices([], 'videoinput')
  );
  const [selectedMicDeviceId, setSelectedMicDeviceId] = useState<string>(() => {
    try {
      return localStorage.getItem('luixiang_selected_mic_id') || DEFAULT_DEVICE_ID;
    } catch {
      return DEFAULT_DEVICE_ID;
    }
  });
  const [selectedCameraDeviceId, setSelectedCameraDeviceId] = useState<string>(() => {
    try {
      return localStorage.getItem('luixiang_selected_camera_id') || DEFAULT_DEVICE_ID;
    } catch {
      return DEFAULT_DEVICE_ID;
    }
  });
  const [refreshingDevices, setRefreshingDevices] = useState(false);
  const [audioInputDsp, setAudioInputDsp] = useState<AudioInputDspConfig>(() => {
    try {
      const raw = localStorage.getItem('luixiang_audio_input_dsp_v1');
      if (raw) {
        const parsed = JSON.parse(raw);
        return {
          echoCancellation:
            typeof parsed.echoCancellation === 'boolean'
              ? parsed.echoCancellation
              : INITIAL_AUDIO_INPUT_DSP.echoCancellation,
          noiseSuppression:
            typeof parsed.noiseSuppression === 'boolean'
              ? parsed.noiseSuppression
              : INITIAL_AUDIO_INPUT_DSP.noiseSuppression,
          autoGainControl:
            typeof parsed.autoGainControl === 'boolean'
              ? parsed.autoGainControl
              : INITIAL_AUDIO_INPUT_DSP.autoGainControl,
        };
      }
    } catch {
      // ignore storage errors
    }
    return INITIAL_AUDIO_INPUT_DSP;
  });

  const micNodesRef = useRef<{
    stream: MediaStream | null;
    ctx: AudioContext | null;
    analyser: AnalyserNode | null;
    gainNode?: GainNode | null;
    data: Uint8Array<ArrayBuffer> | null;
    floatData?: Float32Array<ArrayBuffer> | null;
  }>({ stream: null, ctx: null, analyser: null, gainNode: null, data: null, floatData: null });

  const pttRecorderRef = useRef<MediaRecorder | null>(null);
  const pttChunksRef = useRef<Blob[]>([]);
  const pttStreamRef = useRef<MediaStream | null>(null);
  const pttAudioCtxRef = useRef<AudioContext | null>(null);
  const pttAnalyserRef = useRef<AnalyserNode | null>(null);
  const pttAnalyserDataRef = useRef<Uint8Array<ArrayBuffer> | null>(null);
  const pttOwnedMicRef = useRef(false);
  const pttStartedAtRef = useRef(0);
  const pttAbortRef = useRef<AbortController | null>(null);
  const pttCancelledRef = useRef(false);
  const pttTargetPlacementRef = useRef<DictationPlacement>(DEFAULT_DICTATION_PLACEMENT);
  const pttInlineTargetRef = useRef<'ask_ai' | null>(null);
  const pttMutedRef = useRef(false);
  const viewRef = useRef(view);
  viewRef.current = view;
  const onAskAiTranscriptRef = useRef(onAskAiTranscript);
  onAskAiTranscriptRef.current = onAskAiTranscript;
  const localSpeechHandleRef = useRef<LocalSpeechPreviewHandle | null>(null);
  const pttSilenceTimerRef = useRef<number | null>(null);
  const pttSilenceStateRef = useRef<SilenceGateTrackerState>(createSilenceGateState());
  const lastEditableTargetRef = useRef<HTMLElement | null>(null);
  const smartPasteUndoRef = useRef<SmartPasteUndoSnapshot | null>(null);

  const [dictationAudioTuning, setDictationAudioTuning] = useState<DictationAudioTuning>(() => {
    try {
      const raw = localStorage.getItem('luixiang_dictation_audio_tuning_v1');
      if (raw) {
        return normalizeDictationAudioTuning(JSON.parse(raw));
      }
    } catch {
      // ignore storage errors
    }
    return { ...DEFAULT_DICTATION_AUDIO_TUNING };
  });
  const dictationAudioTuningRef = useRef<DictationAudioTuning>(dictationAudioTuning);
  dictationAudioTuningRef.current = dictationAudioTuning;

  const readMicRmsRef = useRef<() => number>(() => 0);
  readMicRmsRef.current = () => {
    const pttAnalyser = pttAnalyserRef.current;
    const pttData = pttAnalyserDataRef.current;
    if (!pttAnalyser && micNodesRef.current.analyser && micNodesRef.current.floatData) {
      const analyser = micNodesRef.current.analyser;
      const floatData = micNodesRef.current.floatData;
      if (typeof analyser.getFloatTimeDomainData === 'function') {
        analyser.getFloatTimeDomainData(floatData);
        let sum = 0;
        for (let i = 0; i < floatData.length; i++) {
          const v = floatData[i];
          sum += v * v;
        }
        return Math.min(1, Math.sqrt(sum / floatData.length) * 4.5);
      }
    }
    const analyser = pttAnalyser ?? micNodesRef.current.analyser;
    const data = pttData ?? micNodesRef.current.data;
    if (!analyser || !data) return 0;
    analyser.getByteTimeDomainData(data);
    let sum = 0;
    for (let i = 0; i < data.length; i++) {
      const v = (data[i] - 128) / 128;
      sum += v * v;
    }
    return Math.min(1, Math.sqrt(sum / data.length) * 4.5);
  };

  /* Real Push-to-Talk & Gemini 3.5 Transcribe SMART Dictation State */
  const [dictElapsedSec, setDictElapsedSec] = useState(0);
  const [dictAgentMode, setDictAgentMode] = useState<DictAgentMode>('Agent (auto)');
  const dictAgentModeRef = useRef<DictAgentMode>(dictAgentMode);
  dictAgentModeRef.current = dictAgentMode;
  const [dictationAutoInject, setDictationAutoInjectState] = useState<boolean>(() => {
    try {
      const saved = localStorage.getItem('luixiang_dictation_auto_inject');
      return saved === null ? true : saved === 'true';
    } catch {
      return true;
    }
  });
  const dictationAutoInjectRef = useRef<boolean>(dictationAutoInject);
  dictationAutoInjectRef.current = dictationAutoInject;
  const setDictationAutoInject = useCallback((next: boolean) => {
    setDictationAutoInjectState(next);
    try {
      localStorage.setItem('luixiang_dictation_auto_inject', String(next));
    } catch {
      /* ignore */
    }
  }, []);
  const [dictationKeepClipboardBackup, setDictationKeepClipboardBackupState] = useState<boolean>(() => {
    try {
      return localStorage.getItem('luixiang_dictation_keep_clipboard_backup') === 'true';
    } catch {
      return false;
    }
  });
  const dictationKeepClipboardBackupRef = useRef<boolean>(dictationKeepClipboardBackup);
  dictationKeepClipboardBackupRef.current = dictationKeepClipboardBackup;
  const setDictationKeepClipboardBackup = useCallback((next: boolean) => {
    setDictationKeepClipboardBackupState(next);
    try {
      localStorage.setItem('luixiang_dictation_keep_clipboard_backup', String(next));
    } catch {
      /* ignore */
    }
  }, []);
  const [dictationRecording, setDictationRecording] = useState(false);
  const [dictationBusy, setDictationBusy] = useState(false);
  const [pttMuted, setPttMuted] = useState(false);
  const [askAiDictationPhase, setAskAiDictationPhase] = useState<
    'idle' | 'listening' | 'transcribing'
  >('idle');
  const [dictationSource, setDictationSource] = useState<DictationSource>('microphone');
  const [dictationFileName, setDictationFileName] = useState<string | null>(null);
  const [dictationResult, setDictationResult] = useState<DictationSessionResult | null>(null);
  const [dictationError, setDictationError] = useState<string | null>(null);
  const [localSpeechPreview, setLocalSpeechPreview] = useState<LocalSpeechPreviewState>({
    status: 'idle',
    finalText: '',
    interimText: '',
  });
  const flowTimersRef = useRef<number[]>([]);
  const [cameraVoiceListening, setCameraVoiceListening] = useState<boolean>(false);
  const speechRecognitionRef = useRef<{ stop: () => void } | null>(null);

  /* Track last focused editable target for Smart Paste */
  useEffect(() => {
    const onFocusIn = (e: FocusEvent) => {
      const target = e.target as Element | null;
      if (isEditableElement(target)) {
        lastEditableTargetRef.current = target;
      }
    };
    document.addEventListener('focusin', onFocusIn, true);
    return () => {
      document.removeEventListener('focusin', onFocusIn, true);
    };
  }, []);

  /* Real Push-to-Talk elapsed recording timer */
  useEffect(() => {
    const isTopListening = view === 'dict_listening' || view === 'dict_compact';
    const isSideListening = sideDictPhase === 'listening';
    const isAskAiListening = askAiDictationPhase === 'listening';
    if (!dictationRecording && !isTopListening && !isSideListening && !isAskAiListening) return;
    if (pttMuted) return;
    if (!dictationRecording && audioMode === 'silent' && !micActive) return;

    const secTimer = window.setInterval(() => {
      setDictElapsedSec((prev) => prev + 1);
    }, 1000);

    return () => {
      window.clearInterval(secTimer);
    };
  }, [dictationRecording, view, sideDictPhase, askAiDictationPhase, pttMuted, audioMode, micActive]);

  const stopRealMic = useCallback(() => {
    const n = micNodesRef.current;
    if (n.stream) n.stream.getTracks().forEach((t) => t.stop());
    if (n.ctx) n.ctx.close().catch(() => {});
    micNodesRef.current = {
      stream: null,
      ctx: null,
      analyser: null,
      gainNode: null,
      data: null,
      floatData: null,
    };
    setMicActive(false);
  }, []);

  /* Clean up microphone, active PTT recorder & dictation flow timers on unmount */
  useEffect(() => {
    return () => {
      stopRealMic();
      pttCancelledRef.current = true;
      pttAbortRef.current?.abort();
      if (pttRecorderRef.current && pttRecorderRef.current.state !== 'inactive') {
        try {
          pttRecorderRef.current.stop();
        } catch {
          // ignore
        }
      }
      if (pttOwnedMicRef.current && pttStreamRef.current) {
        pttStreamRef.current.getTracks().forEach((t) => t.stop());
      }
      if (pttSilenceTimerRef.current) {
        window.clearInterval(pttSilenceTimerRef.current);
        pttSilenceTimerRef.current = null;
      }
      localSpeechHandleRef.current?.stop();
      localSpeechHandleRef.current = null;
      if (pttAudioCtxRef.current) {
        pttAudioCtxRef.current.close().catch(() => {});
      }
      flowTimersRef.current.forEach((t) => window.clearTimeout(t));
    };
  }, [stopRealMic]);

  const enumerateHardwareInputs = useCallback(
    async (requestPermissionForLabels = false) => {
      if (typeof navigator === 'undefined' || !navigator.mediaDevices?.enumerateDevices) {
        return;
      }
      setRefreshingDevices(true);
      try {
        if (requestPermissionForLabels && navigator.mediaDevices.getUserMedia) {
          // Request momentary media access to unlock real laptop/USB hardware labels, then immediately release tracks
          try {
            const tempStream = await navigator.mediaDevices.getUserMedia({
              audio: true,
              video: true,
            });
            tempStream.getTracks().forEach((t) => t.stop());
          } catch {
            try {
              const audioOnly = await navigator.mediaDevices.getUserMedia({ audio: true });
              audioOnly.getTracks().forEach((t) => t.stop());
            } catch {
              // Audio permission not granted
            }
            try {
              const videoOnly = await navigator.mediaDevices.getUserMedia({ video: true });
              videoOnly.getTracks().forEach((t) => t.stop());
            } catch {
              // Video permission not granted; still enumerate available device IDs gracefully
            }
          }
        }

        const rawDevices = await navigator.mediaDevices.enumerateDevices();
        const nextMics = normalizeMediaDevices(rawDevices, 'audioinput');
        const nextCams = normalizeMediaDevices(rawDevices, 'videoinput');
        setMicDevices(nextMics);
        setCameraDevices(nextCams);
        setSelectedMicDeviceId((prev) => resolveSelectedDeviceId(prev, nextMics));
        setSelectedCameraDeviceId((prev) => resolveSelectedDeviceId(prev, nextCams));
        if (requestPermissionForLabels) {
          showToast(
            translate(languageRef.current, 'toast.devicesDetected', {
              mics: Math.max(0, nextMics.length - 1),
              cams: Math.max(0, nextCams.length - 1),
            })
          );
        }
      } catch {
        if (requestPermissionForLabels) {
          showToast(translate(languageRef.current, 'toast.dictDevicesError'));
        }
      } finally {
        setRefreshingDevices(false);
      }
    },
    [showToast]
  );

  useEffect(() => {
    enumerateHardwareInputs(false);
    const md = typeof navigator !== 'undefined' ? navigator.mediaDevices : undefined;
    if (!md?.addEventListener) return;
    const onDeviceChange = () => {
      enumerateHardwareInputs(false);
    };
    md.addEventListener('devicechange', onDeviceChange);
    return () => md.removeEventListener('devicechange', onDeviceChange);
  }, [enumerateHardwareInputs]);

  useEffect(() => {
    try {
      localStorage.setItem('luixiang_selected_mic_id', selectedMicDeviceId);
    } catch {
      // ignore quota errors
    }
  }, [selectedMicDeviceId]);

  useEffect(() => {
    try {
      localStorage.setItem('luixiang_selected_camera_id', selectedCameraDeviceId);
    } catch {
      // ignore quota errors
    }
  }, [selectedCameraDeviceId]);

  useEffect(() => {
    try {
      localStorage.setItem('luixiang_audio_input_dsp_v1', JSON.stringify(audioInputDsp));
    } catch {
      // ignore quota errors
    }
  }, [audioInputDsp]);

  useEffect(() => {
    try {
      localStorage.setItem(
        'luixiang_dictation_audio_tuning_v1',
        JSON.stringify(dictationAudioTuning)
      );
    } catch {
      // ignore quota errors
    }
  }, [dictationAudioTuning]);

  const handleChangeDictationAudioTuning = useCallback((patch: Partial<DictationAudioTuning>) => {
    setDictationAudioTuning((prev) => normalizeDictationAudioTuning({ ...prev, ...patch }));
  }, []);

  useEffect(() => {
    const gainNode = micNodesRef.current.gainNode;
    if (!gainNode) return;
    gainNode.gain.value = !audioInputDsp.autoGainControl
      ? dbToLinearGain(dictationAudioTuning.manualGainDb)
      : 1;
  }, [audioInputDsp.autoGainControl, dictationAudioTuning.manualGainDb]);

  const startRealMicWithDevice = useCallback(
    async (deviceId: string, dspOverride?: AudioInputDspConfig): Promise<boolean> => {
      stopRealMic();
      try {
        const effectiveDsp = dspOverride ?? audioInputDsp;
        const stream = await navigator.mediaDevices.getUserMedia({
          audio: buildAudioConstraints(deviceId, effectiveDsp),
        });
        const AudioCtx =
          window.AudioContext ||
          (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
        const ctx = new AudioCtx();
        if (ctx.state === 'suspended') {
          await ctx.resume().catch(() => {});
        }
        const src = ctx.createMediaStreamSource(stream);
        const gainNode = ctx.createGain();
        gainNode.gain.value = !effectiveDsp.autoGainControl
          ? dbToLinearGain(dictationAudioTuningRef.current.manualGainDb)
          : 1;
        const analyser = ctx.createAnalyser();
        analyser.fftSize = 512;
        analyser.smoothingTimeConstant = 0.72;
        src.connect(gainNode);
        gainNode.connect(analyser);
        const data = new Uint8Array(new ArrayBuffer(analyser.fftSize));
        const floatData = new Float32Array(new ArrayBuffer(analyser.fftSize * 4));
        micNodesRef.current = { stream, ctx, analyser, gainNode, data, floatData };
        setMicActive(true);
        // Refresh labels now that audio permission is active
        enumerateHardwareInputs(false);
        const devLabel =
          micDevices.find((d) => d.deviceId === deviceId)?.label ??
          translate(languageRef.current, 'toast.dictDefaultMicName');
        showToast(
          deviceId === DEFAULT_DEVICE_ID
            ? translate(languageRef.current, 'toast.micActiveDefault')
            : translate(languageRef.current, 'toast.micActiveNamed', { label: devLabel })
        );
        return true;
      } catch {
        showToast(translate(languageRef.current, 'toast.dictMicUnavailable'));
        return false;
      }
    },
    [audioInputDsp, enumerateHardwareInputs, micDevices, showToast, stopRealMic]
  );

  const handleChangeAudioInputDsp = useCallback(
    (patch: Partial<AudioInputDspConfig>) => {
      setAudioInputDsp((prev) => {
        const next = { ...prev, ...patch };
        const changed =
          prev.autoGainControl !== next.autoGainControl ||
          prev.noiseSuppression !== next.noiseSuppression ||
          prev.echoCancellation !== next.echoCancellation;
        if (!changed) {
          return prev;
        }
        if (micActive) {
          void startRealMicWithDevice(selectedMicDeviceId, next);
        }
        return next;
      });
    },
    [micActive, selectedMicDeviceId, startRealMicWithDevice]
  );

  const handleResetDictationAudioTuning = useCallback(() => {
    const defaultDsp: AudioInputDspConfig = { ...INITIAL_AUDIO_INPUT_DSP };
    setAudioInputDsp(defaultDsp);
    setDictationAudioTuning({ ...DEFAULT_DICTATION_AUDIO_TUNING });
    if (micActive) {
      void startRealMicWithDevice(selectedMicDeviceId, defaultDsp);
    }
    showToast(translate(languageRef.current, 'toast.dictAudioReset'));
  }, [micActive, selectedMicDeviceId, showToast, startRealMicWithDevice]);

  const ensureRealMicActive = useCallback(async (): Promise<boolean> => {
    if (micActive) return true;
    return startRealMicWithDevice(selectedMicDeviceId);
  }, [micActive, selectedMicDeviceId, startRealMicWithDevice]);

  const toggleRealMic = useCallback(async () => {
    if (micActive) {
      stopRealMic();
      return;
    }
    await startRealMicWithDevice(selectedMicDeviceId);
  }, [micActive, selectedMicDeviceId, startRealMicWithDevice, stopRealMic]);

  const handleSelectMicDevice = useCallback(
    (deviceId: string) => {
      setSelectedMicDeviceId(deviceId);
      const devLabel =
        micDevices.find((d) => d.deviceId === deviceId)?.label ??
        translate(languageRef.current, 'device.formFactor.system');
      if (micActive) {
        startRealMicWithDevice(deviceId);
      } else {
        showToast(translate(languageRef.current, 'toast.dictMicSelected', { label: devLabel }));
      }
    },
    [micActive, micDevices, showToast, startRealMicWithDevice]
  );

  const resetSelectedCameraToDefault = useCallback(() => {
    setSelectedCameraDeviceId(DEFAULT_DEVICE_ID);
  }, []);

  const handleSelectCameraDevice = useCallback(
    (deviceId: string) => {
      setSelectedCameraDeviceId(deviceId);
      const devLabel =
        cameraDevices.find((d) => d.deviceId === deviceId)?.label ??
        translate(languageRef.current, 'toast.dictDefaultCamName');
      showToast(translate(languageRef.current, 'toast.dictCameraSelected', { label: devLabel }));
    },
    [cameraDevices, showToast]
  );

  const clearDictFlow = useCallback(() => {
    flowTimersRef.current.forEach((t) => window.clearTimeout(t));
    flowTimersRef.current = [];
  }, []);

  const releasePttAudioResources = useCallback(() => {
    if (pttOwnedMicRef.current && pttStreamRef.current) {
      pttStreamRef.current.getTracks().forEach((t) => t.stop());
    }
    pttStreamRef.current = null;
    pttOwnedMicRef.current = false;
    if (pttAudioCtxRef.current) {
      pttAudioCtxRef.current.close().catch(() => {});
      pttAudioCtxRef.current = null;
    }
    if (pttSilenceTimerRef.current) {
      window.clearInterval(pttSilenceTimerRef.current);
      pttSilenceTimerRef.current = null;
    }
    pttAnalyserRef.current = null;
    pttAnalyserDataRef.current = null;
    localSpeechHandleRef.current?.stop();
    localSpeechHandleRef.current = null;
    setLocalSpeechPreview({ status: 'idle', finalText: '', interimText: '' });
    pttRecorderRef.current = null;
    pttChunksRef.current = [];
    pttMutedRef.current = false;
    setPttMuted(false);
    setDictationRecording(false);
  }, []);

  const deliverDictationTranscript = useCallback(
    async (
      rawText: string,
      meta: {
        agentMode: DictAgentMode;
        durationSec: number;
        source: DictationSource;
        fileName?: string;
        model: string;
      }
    ) => {
      const text = rawText.trim();
      const undoSnapshot = applySmartPasteToElement(lastEditableTargetRef.current, text);
      smartPasteUndoRef.current = undoSnapshot;

      let copiedToClipboard = false;
      let nativeInjected = false;
      let nativeTargetLabel: string | undefined;
      let nativeNoEditableFocus = false;

      if (!undoSnapshot && isNativeDesktop() && dictationAutoInjectRef.current) {
        const res = await nativeDictationInjectText(
          text,
          dictationKeepClipboardBackupRef.current
        );
        if (res.ok && res.data) {
          nativeInjected = res.data.injected;
          copiedToClipboard = res.data.copiedToClipboard;
          nativeTargetLabel = res.data.targetLabel ?? undefined;
          nativeNoEditableFocus =
            !res.data.injected &&
            (res.data.reason === 'no_editable_focus' ||
              res.data.reason === 'focused_control_readonly' ||
              res.data.reason === 'own_window_focused');
        }
      }

      if (!nativeInjected && !copiedToClipboard && navigator.clipboard?.writeText) {
        try {
          await navigator.clipboard.writeText(text);
          copiedToClipboard = true;
        } catch {
          copiedToClipboard = false;
        }
      }

      setClipboard((prev) => {
        if (prev[0]?.text === text) return prev;
        return [{ id: Date.now(), text, time: 'now' }, ...prev.slice(0, 7)];
      });
      setRichClipboard((prev) => {
        if (prev[0]?.content === text) return prev;
        const card: RichClipboardCard = {
          id: Date.now(),
          kind: 'text',
          title:
            meta.source === 'file' && meta.fileName
              ? `Dictado · ${meta.fileName}`
              : `Dictado SMART · ${meta.agentMode}`,
          content: text,
          sourceApp: 'Gemini Transcribe',
          time: 'ahora',
        };
        return [card, ...prev.slice(0, 11)];
      });

      const insertedIntoField = Boolean(undoSnapshot) || nativeInjected;
      const wordCount = countTranscriptWords(text);
      const result: DictationSessionResult = {
        text,
        wordCount,
        agentMode: meta.agentMode,
        durationSec: meta.durationSec,
        source: meta.source,
        fileName: meta.fileName,
        model: meta.model,
        delivery: {
          copiedToClipboard,
          savedToHistory: true,
          insertedIntoField,
          targetFieldLabel: undoSnapshot?.targetLabel ?? nativeTargetLabel,
        },
        canUndoPaste: Boolean(undoSnapshot),
      };

      setDictationResult(result);
      setDictationError(null);
      triggerEyeContextReaction('starry');

      if (insertedIntoField && copiedToClipboard) {
        showToast(translate(languageRef.current, 'toast.dictResultInsertedBoth'));
      } else if (insertedIntoField) {
        showToast(translate(languageRef.current, 'toast.dictResultInserted'));
      } else if (copiedToClipboard && nativeNoEditableFocus) {
        showToast(
          translate(languageRef.current, 'toast.dictResultCopiedNoField', { words: wordCount })
        );
      } else if (copiedToClipboard) {
        showToast(
          translate(languageRef.current, 'toast.dictResultCopied', { words: wordCount })
        );
      } else {
        showToast(
          translate(languageRef.current, 'toast.dictResultSaved', { words: wordCount })
        );
      }
    },
    [setClipboard, setRichClipboard, showToast, triggerEyeContextReaction]
  );

  const transcribePreparedBlob = useCallback(
    async (params: {
      blob: Blob;
      mimeType: string;
      durationSec: number;
      source: DictationSource;
      fileName?: string;
      placement: DictationPlacement;
      showInTopNotch: boolean;
      inlineTarget?: 'ask_ai' | null;
    }) => {
      pttAbortRef.current?.abort();
      const controller = new AbortController();
      pttAbortRef.current = controller;

      clearDictFlow();
      setDictationBusy(true);
      setDictationError(null);
      setDictationSource(params.source);
      setDictationFileName(params.fileName ?? null);

      const isAskAiInline = params.inlineTarget === 'ask_ai';
      if (isAskAiInline) {
        setAskAiDictationPhase('transcribing');
      } else if (params.placement === 'side' && !params.showInTopNotch) {
        setSideDictPhase('cleanup');
      } else if (params.showInTopNotch) {
        setView('dict_cleanup');
      }

      try {
        const base64Audio = await blobToBase64(params.blob);
        if (controller.signal.aborted) return;

        const apiRes = await transcribeAudioViaApi({
          base64Audio,
          mimeType: params.mimeType,
          fileName: params.fileName,
          agentMode: dictAgentModeRef.current,
          durationSec: params.durationSec,
          language: languageRef.current,
          signal: controller.signal,
        });

        if (controller.signal.aborted) return;

        if (isAskAiInline) {
          const cleaned = apiRes.text.trim();
          onAskAiTranscriptRef.current?.(cleaned);
          triggerEyeContextReaction('starry');
          showToast(translate(languageRef.current, 'toast.dictInsertedAskAi'));
          setAskAiDictationPhase('idle');
          pttInlineTargetRef.current = null;
        } else {
          await deliverDictationTranscript(apiRes.text, {
            agentMode: apiRes.agentMode,
            durationSec: apiRes.durationSec,
            source: params.source,
            fileName: params.fileName,
            model: apiRes.model,
          });

          if (params.placement === 'side' && !params.showInTopNotch) {
            setSideDictPhase('pasted');
            flowTimersRef.current.push(
              window.setTimeout(() => {
                setSideDictPhase('idle');
              }, 3000)
            );
          } else if (params.showInTopNotch) {
            setView('dict_pasted');
          }
        }
      } catch (err) {
        if (controller.signal.aborted || (err instanceof Error && err.name === 'AbortError')) {
          return;
        }
        const message =
          err instanceof Error && err.message
            ? err.message
            : translate(languageRef.current, 'err.dictation.transcribeGeneric');
        setDictationError(message);
        if (!isAskAiInline) {
          setDictationResult(null);
        }
        showToast(message);
        if (isAskAiInline) {
          setAskAiDictationPhase('idle');
          pttInlineTargetRef.current = null;
        } else if (params.placement === 'side' && !params.showInTopNotch) {
          setSideDictPhase('error');
        } else if (params.showInTopNotch) {
          setView('dict_pasted');
        }
      } finally {
        if (pttAbortRef.current === controller) {
          pttAbortRef.current = null;
        }
        setDictationBusy(false);
      }
    },
    [clearDictFlow, deliverDictationTranscript, setSideDictPhase, setView, showToast, triggerEyeContextReaction]
  );

  const stopAndTranscribeDictation = useCallback(() => {
    const recorder = pttRecorderRef.current;
    if (!recorder || recorder.state === 'inactive') {
      if (pttInlineTargetRef.current === 'ask_ai') {
        pttInlineTargetRef.current = null;
        setAskAiDictationPhase('idle');
      }
      return;
    }
    pttCancelledRef.current = false;
    try {
      recorder.stop();
    } catch {
      const wasAskAiInline = pttInlineTargetRef.current === 'ask_ai';
      pttInlineTargetRef.current = null;
      releasePttAudioResources();
      setDictationError('No se pudo detener la grabación de audio.');
      if (wasAskAiInline) {
        setAskAiDictationPhase('idle');
      } else if (pttTargetPlacementRef.current === 'side') {
        setSideDictPhase('error');
      } else {
        setView('dict_pasted');
      }
    }
  }, [releasePttAudioResources, setSideDictPhase, setView]);

  const stopRecorderAndAbortFlow = useCallback(() => {
    clearDictFlow();
    pttCancelledRef.current = true;
    pttAbortRef.current?.abort();
    pttAbortRef.current = null;

    const recorder = pttRecorderRef.current;
    if (recorder && recorder.state !== 'inactive') {
      try {
        recorder.stop();
      } catch {
        releasePttAudioResources();
      }
    } else {
      releasePttAudioResources();
    }
    setDictationBusy(false);
    setDictationError(null);
  }, [clearDictFlow, releasePttAudioResources]);

  const abortTopDictationIfActive = useCallback(() => {
    if (pttInlineTargetRef.current === 'ask_ai') return;
    if (pttTargetPlacementRef.current === 'side') return;
    if (
      !pttRecorderRef.current &&
      !pttAbortRef.current &&
      !dictationRecording &&
      !dictationBusy &&
      !viewRef.current.startsWith('dict_')
    ) {
      return;
    }
    stopRecorderAndAbortFlow();
  }, [dictationBusy, dictationRecording, stopRecorderAndAbortFlow]);

  const cancelSideDictation = useCallback(() => {
    setSideDictPhase('idle');
    if (pttTargetPlacementRef.current === 'side' && pttInlineTargetRef.current !== 'ask_ai') {
      stopRecorderAndAbortFlow();
    }
  }, [setSideDictPhase, stopRecorderAndAbortFlow]);

  const cancelAskAiDictation = useCallback(() => {
    setAskAiDictationPhase('idle');
    if (pttInlineTargetRef.current === 'ask_ai') {
      pttInlineTargetRef.current = null;
      stopRecorderAndAbortFlow();
    }
  }, [stopRecorderAndAbortFlow]);

  const cancelActiveDictation = useCallback(() => {
    pttInlineTargetRef.current = null;
    stopRecorderAndAbortFlow();
    setAskAiDictationPhase('idle');
    setSideDictPhase('idle');
    setView((cur) => (cur.startsWith('dict_') ? lastModule : cur));
  }, [lastModule, setSideDictPhase, setView, stopRecorderAndAbortFlow]);

  const togglePttMute = useCallback(() => {
    const stream = pttStreamRef.current;
    if (stream) {
      const nextMuted = !pttMutedRef.current;
      pttMutedRef.current = nextMuted;
      setPttMuted(nextMuted);
      stream.getAudioTracks().forEach((track) => {
        track.enabled = !nextMuted;
      });
      const recorder = pttRecorderRef.current;
      if (recorder) {
        try {
          if (nextMuted && recorder.state === 'recording') {
            recorder.pause();
          } else if (!nextMuted && recorder.state === 'paused') {
            recorder.resume();
          }
        } catch {
          // MediaRecorder pause/resume may not be supported across all WebViews
        }
      }
      setAudioMode(nextMuted ? 'silent' : 'auto');
      return;
    }
    if (micActive) {
      stopRealMic();
      setAudioMode('silent');
    } else {
      setAudioMode((m) => (m === 'silent' ? 'auto' : 'silent'));
    }
  }, [micActive, setAudioMode, stopRealMic]);

  const ensureLocalSpeechPreviewForCard = useCallback(() => {
    if (!dictationRecording || localSpeechHandleRef.current) return;
    localSpeechHandleRef.current = startLocalSpeechPreview({
      onStatus: (status) => {
        setLocalSpeechPreview((prev) => ({ ...prev, status }));
      },
      onUpdate: (finalText, interimText) => {
        setLocalSpeechPreview((prev) => ({
          ...prev,
          status: 'listening',
          finalText,
          interimText,
        }));
      },
    });
  }, [dictationRecording]);

  const startPushToTalkDictation = useCallback(
    async (opts?: { targetPlacement?: DictationPlacement; inlineTarget?: 'ask_ai' }) => {
      const inlineTarget = opts?.inlineTarget ?? null;
      if (dictationBusy) {
        showToast(translate(languageRef.current, 'toast.dictSmartInProgress'));
        return;
      }
      if (dictationRecording) {
        if (inlineTarget && pttInlineTargetRef.current !== inlineTarget) {
          showToast(translate(languageRef.current, 'toast.dictAlreadyRecording'));
          return;
        }
        stopAndTranscribeDictation();
        return;
      }

      clearDictFlow();
      pttAbortRef.current?.abort();
      pttCancelledRef.current = false;
      pttMutedRef.current = false;
      setPttMuted(false);

      const targetPlacement = inlineTarget ? 'top_card' : (opts?.targetPlacement ?? dictationPlacement);
      pttTargetPlacementRef.current = targetPlacement;
      pttInlineTargetRef.current = inlineTarget;

      localSpeechHandleRef.current?.stop();
      localSpeechHandleRef.current = null;
      setLocalSpeechPreview({ status: 'idle', finalText: '', interimText: '' });

      setDictationError(null);
      setDictationSource('microphone');
      setDictationFileName(null);
      setDictElapsedSec(0);
      setAudioMode('auto');

      if (inlineTarget === 'ask_ai') {
        setAskAiDictationPhase('listening');
      } else if (targetPlacement === 'side') {
        setSideDictPhase('listening');
      } else {
        setView(resolveTopDictationView(targetPlacement));
      }

      if (
        typeof navigator === 'undefined' ||
        !navigator.mediaDevices?.getUserMedia ||
        typeof MediaRecorder === 'undefined'
      ) {
        const msg = translate(languageRef.current, 'toast.mediaRecorderUnsupported');
        setDictationError(msg);
        showToast(msg);
        if (inlineTarget === 'ask_ai') {
          pttInlineTargetRef.current = null;
          setAskAiDictationPhase('idle');
        } else if (targetPlacement === 'side') {
          setSideDictPhase('error');
        } else {
          setView('dict_pasted');
        }
        return;
      }

      try {
        const stream = await navigator.mediaDevices.getUserMedia({
          audio: buildAudioConstraints(selectedMicDeviceId, audioInputDsp),
        });

        if (pttCancelledRef.current) {
          stream.getTracks().forEach((t) => t.stop());
          return;
        }

        pttStreamRef.current = stream;
        pttOwnedMicRef.current = true;

        let recordingStream: MediaStream = stream;
        const activeTuning = dictationAudioTuningRef.current;

        try {
          const AudioCtx =
            window.AudioContext ||
            (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
          const ctx = new AudioCtx();
          const src = ctx.createMediaStreamSource(stream);
          const analyser = ctx.createAnalyser();
          analyser.fftSize = 256;
          analyser.smoothingTimeConstant = 0.7;

          if (!audioInputDsp.autoGainControl && activeTuning.manualGainDb > 0) {
            const gainNode = ctx.createGain();
            gainNode.gain.value = dbToLinearGain(activeTuning.manualGainDb);
            const limiter = ctx.createDynamicsCompressor();
            limiter.threshold.value = -2;
            limiter.knee.value = 6;
            limiter.ratio.value = 12;
            limiter.attack.value = 0.003;
            limiter.release.value = 0.12;
            const dest = ctx.createMediaStreamDestination();
            src.connect(gainNode);
            gainNode.connect(limiter);
            limiter.connect(analyser);
            limiter.connect(dest);
            recordingStream = dest.stream;
          } else {
            src.connect(analyser);
          }

          pttAudioCtxRef.current = ctx;
          pttAnalyserRef.current = analyser;
          pttAnalyserDataRef.current = new Uint8Array(new ArrayBuffer(analyser.fftSize));
        } catch {
          // AudioContext meter/DSP is optional; raw recording proceeds if unavailable
        }

        const preferredMime = pickPreferredRecorderMimeType();
        const recorder = preferredMime
          ? new MediaRecorder(recordingStream, { mimeType: preferredMime })
          : new MediaRecorder(recordingStream);

        pttChunksRef.current = [];
        pttStartedAtRef.current = Date.now();
        pttSilenceStateRef.current = createSilenceGateState();
        pttRecorderRef.current = recorder;

        recorder.ondataavailable = (ev) => {
          if (ev.data && ev.data.size > 0) {
            pttChunksRef.current.push(ev.data);
          }
        };

        recorder.onstop = () => {
          const wasCancelled = pttCancelledRef.current;
          const chunks = pttChunksRef.current.slice();
          const recordedMime = recorder.mimeType || preferredMime || 'audio/webm';
          const durationSec = Math.max(
            1,
            Math.round((Date.now() - pttStartedAtRef.current) / 1000)
          );
          const placement = pttTargetPlacementRef.current;
          const stopInlineTarget = pttInlineTargetRef.current;
          const hadAnalyser = Boolean(pttAnalyserRef.current);
          const silenceSnapshot = pttSilenceStateRef.current;
          const tuningAtStop = dictationAudioTuningRef.current;

          // Release microphone hardware immediately after Push-to-Talk stop
          releasePttAudioResources();

          if (wasCancelled) {
            pttInlineTargetRef.current = null;
            return;
          }

          const blob = new Blob(chunks, { type: recordedMime });
          const cleanMime = normalizeAudioMimeType(recordedMime, 'grabacion.webm') ?? 'audio/webm';

          if (blob.size === 0) {
            const emptyMsg = translate(languageRef.current, 'toast.emptyPttAudio');
            setDictationError(emptyMsg);
            showToast(emptyMsg);
            if (stopInlineTarget === 'ask_ai') {
              pttInlineTargetRef.current = null;
              setAskAiDictationPhase('idle');
            } else if (placement === 'side') {
              setSideDictPhase('error');
            } else {
              setView('dict_pasted');
            }
            return;
          }

          if (hadAnalyser && shouldSkipSilentRecording(silenceSnapshot, tuningAtStop)) {
            showToast(
              translate(languageRef.current, 'toast.silenceSkipped', {
                db: tuningAtStop.silenceThresholdDb,
              })
            );
            if (stopInlineTarget === 'ask_ai') {
              pttInlineTargetRef.current = null;
              setAskAiDictationPhase('idle');
            } else if (placement === 'side') {
              setSideDictPhase('idle');
            } else {
              setView(lastModule);
            }
            return;
          }

          void transcribePreparedBlob({
            blob,
            mimeType: cleanMime,
            durationSec,
            source: 'microphone',
            placement,
            showInTopNotch: !stopInlineTarget && placement !== 'side',
            inlineTarget: stopInlineTarget,
          });
        };

        recorder.start(200);
        setDictationRecording(true);

        if (pttAnalyserRef.current && pttAnalyserDataRef.current) {
          let lastSampleAt = performance.now();
          pttSilenceTimerRef.current = window.setInterval(() => {
            if (pttMutedRef.current) {
              lastSampleAt = performance.now();
              return;
            }
            const analyser = pttAnalyserRef.current;
            const data = pttAnalyserDataRef.current;
            if (!analyser || !data) return;
            const now = performance.now();
            const dtMs = Math.max(16, now - lastSampleAt);
            lastSampleAt = now;

            analyser.getByteTimeDomainData(data);
            let sum = 0;
            for (let i = 0; i < data.length; i++) {
              const v = (data[i] - 128) / 128;
              sum += v * v;
            }
            const rawRms = Math.sqrt(sum / data.length);
            const { nextState, shouldAutoStop } = stepSilenceGateState(
              pttSilenceStateRef.current,
              {
                rms: rawRms,
                dtMs,
                tuning: dictationAudioTuningRef.current,
              }
            );
            pttSilenceStateRef.current = nextState;

            if (shouldAutoStop && pttRecorderRef.current?.state === 'recording') {
              showToast(translate(languageRef.current, 'toast.dictPauseDetected'));
              stopAndTranscribeDictation();
            }
          }, 80);
        }

        if (targetPlacement === 'top_card' && !inlineTarget) {
          localSpeechHandleRef.current = startLocalSpeechPreview({
            lang: getIntlLocale(languageRef.current),
            onStatus: (status) => {
              setLocalSpeechPreview((prev) => ({ ...prev, status }));
            },
            onUpdate: (finalText, interimText) => {
              setLocalSpeechPreview((prev) => ({
                ...prev,
                status: 'listening',
                finalText,
                interimText,
              }));
            },
          });
        }
        enumerateHardwareInputs(false);
      } catch {
        releasePttAudioResources();
        const msg = translate(languageRef.current, 'toast.micDeniedPtt');
        setDictationError(msg);
        showToast(msg);
        if (inlineTarget === 'ask_ai') {
          pttInlineTargetRef.current = null;
          setAskAiDictationPhase('idle');
        } else if (targetPlacement === 'side') {
          setSideDictPhase('error');
        } else {
          setView('dict_pasted');
        }
      }
    },
    [
      audioInputDsp,
      clearDictFlow,
      dictationBusy,
      dictationPlacement,
      dictationRecording,
      enumerateHardwareInputs,
      lastModule,
      releasePttAudioResources,
      selectedMicDeviceId,
      setAudioMode,
      setSideDictPhase,
      setView,
      showToast,
      stopAndTranscribeDictation,
      transcribePreparedBlob,
    ]
  );

  const handleTogglePushToTalkDictation = useCallback(() => {
    if (dictationRecording) {
      stopAndTranscribeDictation();
      return;
    }
    if (dictationBusy) {
      showToast(translate(languageRef.current, 'toast.dictSmartInProgress'));
      return;
    }
    void startPushToTalkDictation();
  }, [
    dictationBusy,
    dictationRecording,
    showToast,
    startPushToTalkDictation,
    stopAndTranscribeDictation,
  ]);

  const handleUploadDictationAudio = useCallback(
    async (file: File) => {
      const check = validateAudioUploadCandidate(file, languageRef.current);
      if (!check.valid || !check.mimeType) {
        const msg = check.error ?? translate(languageRef.current, 'err.dictation.uploadFormat');
        setDictationError(msg);
        showToast(msg);
        if (!settingsModalOpen) {
          setView('dict_pasted');
        }
        return;
      }

      if (dictationRecording && pttRecorderRef.current?.state !== 'inactive') {
        pttCancelledRef.current = true;
        try {
          pttRecorderRef.current?.stop();
        } catch {
          releasePttAudioResources();
        }
      } else {
        releasePttAudioResources();
      }

      await transcribePreparedBlob({
        blob: file,
        mimeType: check.mimeType,
        durationSec: Math.max(1, Math.round(file.size / 16000)),
        source: 'file',
        fileName: file.name,
        placement: dictationPlacement,
        showInTopNotch: !settingsModalOpen && dictationPlacement !== 'side',
      });
    },
    [
      dictationPlacement,
      dictationRecording,
      releasePttAudioResources,
      settingsModalOpen,
      setView,
      showToast,
      transcribePreparedBlob,
    ]
  );

  const handleUndoDictationPaste = useCallback(() => {
    const ok = undoSmartPaste(smartPasteUndoRef.current);
    smartPasteUndoRef.current = null;
    setDictationResult((prev) => (prev ? { ...prev, canUndoPaste: false } : prev));
    showToast(
      translate(
        languageRef.current,
        ok ? 'toast.dictUndoOk' : 'toast.dictUndoUnavailable'
      )
    );
  }, [showToast]);

  const handleCycleDictAgent = useCallback(() => {
    const order: DictAgentMode[] = ['Agent (auto)', 'Clean Notes', 'Parakeet ASR'];
    setDictAgentMode((m) => order[(order.indexOf(m) + 1) % order.length]);
    onPulse();
  }, [onPulse]);

  const handleSelectDictationPlacement = useCallback(
    (nextPlacement: DictationPlacement) => {
      clearDictFlow();
      setDictationPlacement(nextPlacement);
      if (nextPlacement === 'side') {
        if (view.startsWith('dict_')) {
          setView(lastModule);
        }
        showToast(translate(languageRef.current, 'toast.dictPlacementSide'));
      } else {
        setSideDictPhase('idle');
        showToast(
          translate(languageRef.current, 'toast.dictPlacementTop', {
            mode: nextPlacement === 'top_card' ? 'Dictation Card' : 'Dictation Pill',
          })
        );
      }
    },
    [clearDictFlow, view, lastModule, setDictationPlacement, setSideDictPhase, setView, showToast]
  );

  const executeCameraVoiceOpen = useCallback(() => {
    setCameraVoiceListening(false);
    closeSettingsSurface();
    selectViewRef.current('camera');
    showToast(translate(languageRef.current, 'toast.dictVoiceCamera'));
  }, [closeSettingsSurface, selectViewRef, showToast]);

  const triggerCameraVoiceCommand = useCallback(() => {
    // If already listening, a second press immediately opens the camera
    if (cameraVoiceListening) {
      try {
        speechRecognitionRef.current?.stop();
      } catch {
        // ignore
      }
      speechRecognitionRef.current = null;
      executeCameraVoiceOpen();
      return;
    }

    type SpeechRecCtor = new () => {
      lang: string;
      continuous: boolean;
      interimResults: boolean;
      onresult: ((ev: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
      onerror: (() => void) | null;
      onend: (() => void) | null;
      start: () => void;
      stop: () => void;
    };

    const win = window as unknown as {
      SpeechRecognition?: SpeechRecCtor;
      webkitSpeechRecognition?: SpeechRecCtor;
    };
    const SpeechRec = win.SpeechRecognition || win.webkitSpeechRecognition;

    if (!SpeechRec) {
      executeCameraVoiceOpen();
      return;
    }

    try {
      const rec = new SpeechRec();
      rec.lang = getIntlLocale(languageRef.current);
      rec.continuous = false;
      rec.interimResults = true;
      let resolved = false;

      rec.onresult = (ev) => {
        if (resolved) return;
        let combined = '';
        for (let i = 0; i < ev.results.length; i++) {
          const item = ev.results[i]?.[0];
          if (item?.transcript) combined += ` ${item.transcript}`;
        }
        const match = matchCameraVoiceCommand(combined);
        if (match.matched) {
          resolved = true;
          try {
            rec.stop();
          } catch {
            // ignore
          }
          speechRecognitionRef.current = null;
          executeCameraVoiceOpen();
        }
      };

      rec.onerror = () => {
        if (resolved) return;
        resolved = true;
        speechRecognitionRef.current = null;
        executeCameraVoiceOpen();
      };

      rec.onend = () => {
        speechRecognitionRef.current = null;
        if (!resolved) {
          setCameraVoiceListening(false);
        }
      };

      speechRecognitionRef.current = rec;
      setCameraVoiceListening(true);
      rec.start();
      showToast(
        translate(languageRef.current, 'toast.dictVoiceListening', {
          shortcut: formatCameraVoiceShortcutLabel(cameraVoiceShortcutKey),
        })
      );
    } catch {
      executeCameraVoiceOpen();
    }
  }, [cameraVoiceListening, cameraVoiceShortcutKey, executeCameraVoiceOpen, showToast]);

  const resetDictationPreferences = useCallback(() => {
    setDictationResult(null);
    setDictationError(null);
    setAskAiDictationPhase('idle');
    setDictAgentMode('Agent (auto)');
    setDictationAutoInject(true);
    setDictationKeepClipboardBackup(false);
    setSelectedMicDeviceId(DEFAULT_DEVICE_ID);
    setSelectedCameraDeviceId(DEFAULT_DEVICE_ID);
    setAudioInputDsp(INITIAL_AUDIO_INPUT_DSP);
    setDictationAudioTuning({ ...DEFAULT_DICTATION_AUDIO_TUNING });
  }, [setDictationAutoInject, setDictationKeepClipboardBackup]);

  return {
    micActive,
    micDevices,
    cameraDevices,
    selectedMicDeviceId,
    selectedCameraDeviceId,
    refreshingDevices,
    audioInputDsp,
    setAudioInputDsp,
    dictationAudioTuning,
    readMicRmsRef,
    dictElapsedSec,
    dictAgentMode,
    setDictAgentMode,
    dictationAutoInject,
    setDictationAutoInject,
    dictationKeepClipboardBackup,
    setDictationKeepClipboardBackup,
    dictationRecording,
    dictationBusy,
    pttMuted,
    askAiDictationPhase,
    dictationSource,
    dictationFileName,
    dictationResult,
    dictationError,
    localSpeechPreview,
    cameraVoiceListening,
    clearDictFlow,
    stopRealMic,
    enumerateHardwareInputs,
    handleChangeDictationAudioTuning,
    handleChangeAudioInputDsp,
    handleResetDictationAudioTuning,
    ensureRealMicActive,
    toggleRealMic,
    handleSelectMicDevice,
    handleSelectCameraDevice,
    resetSelectedCameraToDefault,
    stopAndTranscribeDictation,
    abortTopDictationIfActive,
    cancelSideDictation,
    cancelAskAiDictation,
    cancelActiveDictation,
    togglePttMute,
    ensureLocalSpeechPreviewForCard,
    startPushToTalkDictation,
    handleTogglePushToTalkDictation,
    handleUploadDictationAudio,
    handleUndoDictationPaste,
    handleCycleDictAgent,
    handleSelectDictationPlacement,
    triggerCameraVoiceCommand,
    resetDictationPreferences,
  };
}
