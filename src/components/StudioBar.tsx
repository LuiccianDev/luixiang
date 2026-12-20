import { memo, useRef, useState, useSyncExternalStore } from 'react';
import {
  ChevronDown,
  ChevronUp,
  ClipboardList,
  Coffee,
  Eye,
  ImagePlus,
  Mic,
  MicOff,
  Pause,
  Play,
  RotateCcw,
  Settings,
  Zap,
} from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import type {
  AudioSimMode,
  AuroraPresetId,
  BackdropMode,
  DictationPlacement,
  GlowEngineMode,
  MiniNotchMode,
  NotchEyeConfig,
  NotchEyeGestureId,
  ShellStyle,
  SideDictationPhase,
  SideNotchEdge,
  SideNotchMode,
  SpringParams,
  ViewId,
} from '../config/types';
import { TRACKS, VIEW_CONFIG } from '../config/data';
import { NOTCH_EYE_GESTURE_DEFINITIONS } from '../engine/eyes';
import {
  getGlowReadoutSnapshot,
  getTimerStatusSnapshot,
  subscribeGlowReadout,
  subscribeTimerStatus,
} from '../engine/telemetry';

function LiveTimerStatusReadout() {
  const timerStatus = useSyncExternalStore(
    subscribeTimerStatus,
    getTimerStatusSnapshot,
    getTimerStatusSnapshot
  );
  return (
    <span
      className={`font-mono-tech text-[11px] ${
        timerStatus.closed ? 'text-emerald-300' : 'text-zinc-400'
      }`}
    >
      {timerStatus.text}
    </span>
  );
}

function LiveWebglFpsReadout({ onRunCycle }: { onRunCycle?: () => void }) {
  const readout = useSyncExternalStore(
    subscribeGlowReadout,
    getGlowReadoutSnapshot,
    getGlowReadoutSnapshot
  );

  const activeFps = readout.webglFps;
  const isNominal = activeFps >= 55;
  const phaseLabel =
    readout.phase === 'opening'
      ? 'Abriendo'
      : readout.phase === 'closing'
        ? 'Cerrando'
        : isNominal
          ? 'Estable 60 FPS'
          : `Ajustando (${activeFps} FPS)`;

  const phaseColor =
    readout.phase !== 'idle'
      ? 'text-sky-300'
      : isNominal
        ? 'text-emerald-300'
        : 'text-amber-300';

  const expandCert = readout.lastExpandSummary;
  const expandTextColor = expandCert?.certified60Fps
    ? 'text-emerald-300'
    : 'text-amber-300';

  return (
    <div
      data-testid="physics-webgl-fps"
      className="transform-gpu flex items-center justify-between gap-3 border-t border-white/[0.06] pt-2 text-[11px] text-zinc-400"
      style={{ contain: 'layout style paint' }}
    >
      <div className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-0.5">
        <span className="font-medium text-zinc-300">{readout.backendLabel} 1/4</span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className="font-mono-tech tabular text-zinc-200">{readout.webglFps} FPS draw</span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className="font-mono-tech tabular text-zinc-200">{readout.fps} FPS rAF</span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className="font-mono-tech tabular text-zinc-300">
          {readout.frameMs.toFixed(1)} ms
        </span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className="font-mono-tech tabular text-zinc-400">{readout.offscreenRes}</span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className="font-mono-tech tabular text-zinc-400">
          {readout.texReallocs} reallocs
        </span>
        <span aria-hidden="true" className="text-zinc-600">
          ·
        </span>
        <span className={`font-medium ${phaseColor}`}>{phaseLabel}</span>
        {expandCert && (
          <>
            <span aria-hidden="true" className="text-zinc-600">
              ·
            </span>
            <span
              data-testid="physics-expand-cert"
              className={`font-mono-tech tabular ${expandTextColor}`}
            >
              {expandCert.certified60Fps
                ? 'Expansión certificada 60 FPS'
                : 'Expansión bajo 60 FPS'}{' '}
              ({expandCert.scenario}): {expandCert.avgFps} avg / {expandCert.minFps} min ·{' '}
              {expandCert.worstFrameMs.toFixed(1)} ms
            </span>
          </>
        )}
      </div>

      {onRunCycle && (
        <button
          type="button"
          onClick={onRunCycle}
          className="inline-flex h-[24px] shrink-0 items-center gap-1 rounded-[7px] bg-white/[0.06] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
        >
          Probar ciclo
        </button>
      )}
    </div>
  );
}

type StudioTabId = 'views' | 'popups' | 'side' | 'physics';

interface ControlStudioDeckProps {
  view: ViewId;
  shellStyle: ShellStyle;
  backdrop: BackdropMode;
  showGrid: boolean;
  forceHover: boolean;
  forceDock: boolean;
  isPlaying: boolean;
  stayAwake: boolean;
  pomoRunning: boolean;
  clipboardOpen: boolean;
  collapsedMiniMode: MiniNotchMode | null;
  engineMode: GlowEngineMode;
  audioMode: AudioSimMode;
  micActive: boolean;
  auroraPreset: AuroraPresetId;
  customAuroraHex: string;
  trackIdx: number;
  spring: SpringParams;
  sideEnabled: boolean;
  sideEdge: SideNotchEdge;
  sideMode: SideNotchMode;
  dictationPlacement: DictationPlacement;
  sideDictPhase: SideDictationPhase;
  onSelectView: (v: ViewId) => void;
  onSelectShellStyle: (style: ShellStyle) => void;
  onSelectBackdrop: (b: BackdropMode) => void;
  wallpaperLabel?: string;
  onUploadWallpaperFile?: (file: File) => void;
  onOpenWallpaperSettings?: () => void;
  onToggleGrid: () => void;
  onToggleHover: () => void;
  onToggleDock: () => void;
  onTogglePlay: () => void;
  onToggleStayAwake: () => void;
  onPreviewTwoAtOnce: () => void;
  onToggleClipboard: () => void;
  onOpenSettings: () => void;
  onSelectEngine: (m: GlowEngineMode) => void;
  onSelectAudioMode: (m: AudioSimMode) => void;
  onTriggerPulse: () => void;
  onToggleMic: () => void;
  onRunDictFlow: () => void;
  onSelectAuroraPreset: (p: AuroraPresetId) => void;
  onCustomHexChange: (hex: string) => void;
  onSelectTrack: (idx: number) => void;
  onSpringChange: (patch: Partial<SpringParams>) => void;
  onRunTransitionCycle?: () => void;
  onReplayTimer: () => void;
  onToggleSideEnabled: () => void;
  onSelectSideEdge: (edge: SideNotchEdge) => void;
  onSelectSideMode: (mode: SideNotchMode) => void;
  eyeConfig: NotchEyeConfig;
  activeEyePreview: NotchEyeGestureId | 'auto';
  onPreviewEyeGesture: (gesture: NotchEyeGestureId | 'auto') => void;
  onOpenEyeSettings: () => void;
}

const STUDIO_TABS: Array<{ id: StudioTabId; label: string }> = [
  { id: 'views', label: 'Vistas' },
  { id: 'popups', label: 'Popups' },
  { id: 'side', label: 'Lateral' },
  { id: 'physics', label: 'Física' },
];

const MODULE_BUTTONS: Array<{ id: ViewId; label: string }> = [
  { id: 'home', label: 'Home' },
  { id: 'music', label: 'Music' },
  { id: 'lyrics', label: 'Lyrics' },
  { id: 'audio', label: 'Audio' },
  { id: 'pomodoro', label: 'Pomodoro' },
  { id: 'camera', label: 'Face Cam' },
  { id: 'shelf', label: 'Tray' },
  { id: 'telemetry', label: 'Stats' },
  { id: 'todo', label: 'Todo' },
  { id: 'water', label: 'Water' },
  { id: 'ai', label: 'Ask AI' },
];

const POPUP_BUTTONS: Array<{ id: ViewId; label: string }> = [
  { id: 'dict_listening', label: 'Dictation Card' },
  { id: 'dict_compact', label: 'Dictation Pill' },
  { id: 'notif', label: 'Notificación' },
  { id: 'queue', label: 'Cola' },
  { id: 'agents', label: 'Aprobación Agente' },
  { id: 'pill', label: 'Lyrics Pill' },
];

  export const ControlStudioDeck = memo(function ControlStudioDeck({
  view,
  shellStyle,
  backdrop,
  showGrid,
  forceHover,
  forceDock,
  isPlaying,
  stayAwake,
  pomoRunning,
  clipboardOpen,
  collapsedMiniMode,
  engineMode,
  audioMode,
  micActive,
  auroraPreset,
  customAuroraHex,
  trackIdx,
  spring,
  sideEnabled,
  sideEdge,
  sideMode,
  dictationPlacement,
  sideDictPhase,
  onSelectView,
  onSelectShellStyle,
  onSelectBackdrop,
  wallpaperLabel,
  onUploadWallpaperFile,
  onOpenWallpaperSettings,
  onToggleGrid,
  onToggleHover,
  onToggleDock,
  onTogglePlay,
  onToggleStayAwake,
  onPreviewTwoAtOnce,
  onToggleClipboard,
  onOpenSettings,
  onSelectEngine,
  onSelectAudioMode,
  onTriggerPulse,
  onToggleMic,
  onRunDictFlow,
  onSelectAuroraPreset,
  onCustomHexChange,
  onSelectTrack,
  onSpringChange,
  onRunTransitionCycle,
  onReplayTimer,
  onToggleSideEnabled,
  onSelectSideEdge,
  onSelectSideMode,
  eyeConfig,
  activeEyePreview,
  onPreviewEyeGesture,
  onOpenEyeSettings,
}: ControlStudioDeckProps) {
  const prefersReducedMotion = useReducedMotion();
  const [activeTab, setActiveTab] = useState<StudioTabId>('views');
  const [collapsed, setCollapsed] = useState(false);
  const wallpaperInputRef = useRef<HTMLInputElement | null>(null);

  const activeKey =
    dictationPlacement === 'side' && sideDictPhase !== 'idle'
      ? sideDictPhase === 'standby'
        ? 'dict_compact'
        : 'dict_listening'
      : view === 'dict_cleanup' || view === 'dict_pasted'
        ? 'dict_listening'
        : view;

  const isMusicLike =
    collapsedMiniMode === 'media_clock' ||
    view === 'music' ||
    view === 'lyrics' ||
    view === 'pill';

  const btnBase =
    'inline-flex h-[28px] items-center gap-1.5 rounded-[8px] px-2.5 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60';
  const btnIdle = 'bg-white/[0.045] text-zinc-400 hover:bg-white/[0.10] hover:text-white';
  const btnActive = 'bg-white text-black font-semibold';
  const btnSoft = 'bg-white/[0.15] text-white font-semibold';

  if (collapsed) {
    return (
      <footer className="z-40 flex w-full justify-center px-4 pt-2 pb-4">
        <motion.div
          layout
          initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 6 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.16, ease: [0.16, 1, 0.3, 1] }}
          className="inline-flex h-[40px] items-center gap-1.5 rounded-full border border-white/[0.09] bg-[#090A0F]/95 px-2.5 shadow-[0_14px_36px_rgba(0,0,0,0.48)]"
        >
          <span className="px-2 text-[11.5px] font-medium whitespace-nowrap text-zinc-300">
            Estudio
            <span aria-hidden="true" className="mx-1.5 text-zinc-600">
              ·
            </span>
            <span className="text-zinc-400">{VIEW_CONFIG[view].label}</span>
          </span>

          <span aria-hidden="true" className="h-3.5 w-px bg-white/[0.10]" />

          <button
            type="button"
            onClick={() => onSelectShellStyle(shellStyle === 'notch' ? 'island' : 'notch')}
            className="inline-flex h-[28px] items-center rounded-full px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-300 transition-colors hover:bg-white/[0.08] hover:text-white"
          >
            {shellStyle === 'island' ? 'Isla Flotante' : 'Notch'}
          </button>

          <button
            type="button"
            onClick={onOpenSettings}
            aria-label="Abrir configuración"
            className="flex h-[28px] w-[28px] items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white"
          >
            <Settings className="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            onClick={() => setCollapsed(false)}
            aria-label="Expandir barra del estudio"
            className="inline-flex h-[28px] items-center gap-1 rounded-full bg-white/[0.09] px-3 text-[11px] font-medium whitespace-nowrap text-white transition-colors hover:bg-white/[0.16]"
          >
            <span>Mostrar</span>
            <ChevronUp className="h-3.5 w-3.5" />
          </button>
        </motion.div>
      </footer>
    );
  }

  return (
    <footer className="z-40 flex w-full justify-center px-4 pt-2 pb-4">
      <motion.div
        initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 8 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.18, ease: [0.16, 1, 0.3, 1] }}
        className="relative flex w-full max-w-[980px] flex-col overflow-hidden rounded-[18px] border border-white/[0.09] bg-[#090A0F] shadow-[0_12px_28px_rgba(0,0,0,0.42)]"
      >
        <div className="relative z-10 flex w-full flex-col">
        {/* Top Clean Tab Bar + Essential Right Actions */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.06] px-3.5 py-2">
          <div
            role="tablist"
            aria-label="Secciones del estudio"
            className="inline-flex items-center gap-0.5 rounded-[10px] bg-white/[0.045] p-0.5"
          >
            {STUDIO_TABS.map((tab) => {
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => setActiveTab(tab.id)}
                  className={`h-[26px] rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                    active
                      ? 'bg-white text-black font-semibold'
                      : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                  }`}
                >
                  {tab.label}
                </button>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            <div
              role="group"
              aria-label="Forma de carcasa superior"
              className="inline-flex items-center gap-0.5 rounded-[9px] bg-white/[0.045] p-0.5"
            >
              {(
                [
                  { id: 'notch', label: 'Notch' },
                  { id: 'island', label: 'Isla' },
                ] as const
              ).map((s) => (
                <button
                  key={s.id}
                  type="button"
                  onClick={() => onSelectShellStyle(s.id)}
                  className={`h-[24px] rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors ${
                    shellStyle === s.id
                      ? 'bg-white/[0.16] text-white font-semibold'
                      : 'text-zinc-400 hover:text-white'
                  }`}
                >
                  {s.label}
                </button>
              ))}
            </div>

            <div
              role="group"
              aria-label="Fondo del escritorio"
              className="inline-flex items-center gap-0.5 rounded-[9px] bg-white/[0.045] p-0.5"
            >
              {(
                [
                  { id: 'dark', label: 'Oscuro' },
                  { id: 'light', label: 'Claro' },
                  { id: 'wallpaper', label: 'Wallpaper' },
                ] as const
              ).map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => onSelectBackdrop(opt.id)}
                  aria-pressed={backdrop === opt.id}
                  className={`h-[24px] rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                    backdrop === opt.id
                      ? 'bg-white/[0.16] text-white font-semibold'
                      : 'text-zinc-400 hover:text-white'
                  }`}
                >
                  {opt.label}
                </button>
              ))}
              {onUploadWallpaperFile && (
                <>
                  <input
                    ref={wallpaperInputRef}
                    type="file"
                    accept="image/png,image/jpeg,image/webp,image/avif,image/gif"
                    aria-label="Subir fondo de pantalla en alta resolución"
                    className="sr-only"
                    onChange={(e) => {
                      const file = e.target.files?.[0];
                      if (file) {
                        onUploadWallpaperFile(file);
                      }
                      e.target.value = '';
                    }}
                  />
                  <button
                    type="button"
                    onClick={() => wallpaperInputRef.current?.click()}
                    onContextMenu={(e) => {
                      if (onOpenWallpaperSettings) {
                        e.preventDefault();
                        onOpenWallpaperSettings();
                      }
                    }}
                    aria-label="Cargar fondo de pantalla HD"
                    title={
                      wallpaperLabel
                        ? `Fondo activo: ${wallpaperLabel} · Click para cargar imagen HD`
                        : 'Cargar fondo de pantalla HD'
                    }
                    className="flex h-[24px] w-[24px] items-center justify-center rounded-[7px] text-zinc-400 transition-colors hover:bg-white/[0.10] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <ImagePlus className="h-3.5 w-3.5" />
                  </button>
                </>
              )}
            </div>

            <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-white/[0.09]" />

            <button type="button" onClick={onOpenSettings} className={`${btnBase} ${btnIdle}`}>
              <Settings className="h-3.5 w-3.5" />
              <span>Configuración</span>
            </button>

            <button
              type="button"
              onClick={() => setCollapsed(true)}
              aria-label="Colapsar barra del estudio"
              title="Colapsar panel"
              className="flex h-[28px] w-[28px] items-center justify-center rounded-[8px] text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <ChevronDown className="h-4 w-4" />
            </button>
          </div>
        </div>

        {/* Focused Single-Tab Content Area */}
        <div className="px-4 py-3">
          <AnimatePresence mode="wait" initial={false}>
            <motion.div
              key={activeTab}
              initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: -3 }}
              transition={{ duration: 0.13, ease: [0.16, 1, 0.3, 1] }}
            >
              {activeTab === 'views' && (
                <div className="flex flex-col gap-2.5">
                  <div className="flex flex-wrap items-center gap-1.5">
                    {MODULE_BUTTONS.map((b) => (
                      <button
                        key={b.id}
                        type="button"
                        onClick={() => onSelectView(b.id)}
                        className={`${btnBase} ${activeKey === b.id ? btnActive : btnIdle}`}
                      >
                        {b.label}
                      </button>
                    ))}
                  </div>

                  <div className="flex flex-wrap items-center gap-1.5 border-t border-white/[0.06] pt-2.5">
                    <button
                      type="button"
                      onClick={onToggleHover}
                      className={`${btnBase} ${forceHover ? btnSoft : btnIdle}`}
                    >
                      Expandir
                    </button>
                    <button
                      type="button"
                      onClick={onToggleDock}
                      className={`${btnBase} ${forceDock ? btnSoft : btnIdle}`}
                    >
                      Dock Isla
                    </button>
                    <button
                      type="button"
                      onClick={onTogglePlay}
                      className={`${btnBase} ${isPlaying ? btnSoft : btnIdle}`}
                    >
                      {isPlaying ? (
                        <Pause className="h-3 w-3 fill-current" />
                      ) : (
                        <Play className="h-3 w-3 fill-current" />
                      )}
                      <span>{isPlaying ? 'Música' : 'Reposo'}</span>
                    </button>
                    <button
                      type="button"
                      onClick={onPreviewTwoAtOnce}
                      title="Alternar vista Burbujas x2 (Pomodoro + Stay Awake)"
                      className={`${btnBase} ${
                        !forceHover && (pomoRunning || stayAwake) ? btnSoft : btnIdle
                      }`}
                    >
                      Burbujas x2
                    </button>
                    <button
                      type="button"
                      onClick={onToggleStayAwake}
                      className={`${btnBase} ${stayAwake ? btnSoft : btnIdle}`}
                    >
                      <Coffee className="h-3 w-3" />
                      <span>Stay Awake</span>
                    </button>

                    <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-white/[0.09]" />

                    <button
                      type="button"
                      onClick={onToggleClipboard}
                      className={`${btnBase} ${clipboardOpen ? btnSoft : btnIdle}`}
                    >
                      <ClipboardList className="h-3 w-3" />
                      <span>Portapapeles</span>
                    </button>
                    <button
                      type="button"
                      onClick={onToggleGrid}
                      className={`${btnBase} ${showGrid ? btnSoft : btnIdle}`}
                    >
                      Grilla UI
                    </button>
                  </div>

                  {/* Quick Selector for Expressive Resting Eyes */}
                  <div className="flex flex-wrap items-center justify-between gap-2 border-t border-white/[0.06] pt-2.5">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <span className="inline-flex items-center gap-1.5 pr-1 text-[11px] font-medium whitespace-nowrap text-zinc-400">
                        <Eye className="h-3.5 w-3.5 text-zinc-400" />
                        <span>Ojos</span>
                      </span>

                      <div
                        role="group"
                        aria-label="Gestos de ojos en reposo"
                        className="inline-flex flex-wrap items-center gap-0.5 rounded-[9px] bg-white/[0.045] p-0.5"
                      >
                        <button
                          type="button"
                          data-testid="studio-eye-gesture-auto"
                          onClick={() => onPreviewEyeGesture('auto')}
                          className={`h-[24px] shrink-0 rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                            activeEyePreview === 'auto'
                              ? 'bg-white text-black font-semibold'
                              : 'text-zinc-400 hover:text-white'
                          }`}
                        >
                          Auto
                        </button>
                        {NOTCH_EYE_GESTURE_DEFINITIONS.map((def) => {
                          const enabled = eyeConfig.enabled && eyeConfig.gestures[def.id];
                          const isCurrent = activeEyePreview === def.id;
                          return (
                            <button
                              key={def.id}
                              type="button"
                              data-testid={`studio-eye-gesture-${def.id}`}
                              disabled={!enabled}
                              onClick={() => onPreviewEyeGesture(def.id)}
                              title={def.title}
                              className={`h-[24px] shrink-0 rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 disabled:pointer-events-none disabled:opacity-35 ${
                                isCurrent
                                  ? 'bg-white text-black font-semibold'
                                  : 'text-zinc-400 hover:text-white'
                              }`}
                            >
                              {def.shortLabel}
                            </button>
                          );
                        })}
                      </div>
                    </div>

                    <button
                      type="button"
                      data-testid="studio-eye-customize"
                      onClick={onOpenEyeSettings}
                      className={`${btnBase} ${btnIdle} h-[26px]`}
                    >
                      <Settings className="h-3 w-3" />
                      <span>Personalizar ojos</span>
                    </button>
                  </div>
                </div>
              )}

              {activeTab === 'popups' && (
                <div className="flex flex-col gap-2.5">
                  <div className="flex flex-wrap items-center gap-1.5">
                    {POPUP_BUTTONS.map((b) => (
                      <button
                        key={b.id}
                        type="button"
                        onClick={() => onSelectView(b.id)}
                        className={`${btnBase} ${activeKey === b.id ? btnActive : btnIdle}`}
                      >
                        {b.label}
                      </button>
                    ))}
                  </div>

                  <div className="flex flex-wrap items-center justify-between gap-2 border-t border-white/[0.06] pt-2.5">
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        onClick={onReplayTimer}
                        className={`${btnBase} ${btnIdle}`}
                        title="Reiniciar trazo perimetral"
                      >
                        <RotateCcw className="h-3 w-3" />
                        <span>Reiniciar Timer</span>
                      </button>
                      <LiveTimerStatusReadout />
                    </div>

                    <button
                      type="button"
                      onClick={onRunDictFlow}
                      className={`${btnBase} bg-emerald-500/18 text-emerald-300 hover:bg-emerald-500/28`}
                    >
                      <Play className="h-3 w-3 fill-current" />
                      <span>Flujo Dictado</span>
                    </button>
                  </div>
                </div>
              )}

              {activeTab === 'side' && (
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      onClick={onToggleSideEnabled}
                      className={`${btnBase} ${sideEnabled ? btnSoft : btnIdle}`}
                    >
                      {sideEnabled ? 'Lateral activo' : 'Lateral oculto'}
                    </button>

                    <div
                      role="group"
                      aria-label="Borde del notch lateral"
                      className="inline-flex items-center gap-0.5 rounded-[9px] bg-white/[0.045] p-0.5"
                    >
                      {(
                        [
                          { id: 'left', label: 'Izquierda' },
                          { id: 'right', label: 'Derecha' },
                        ] as const
                      ).map((e) => (
                        <button
                          key={e.id}
                          type="button"
                          onClick={() => onSelectSideEdge(e.id)}
                          className={`h-[24px] rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors ${
                            sideEdge === e.id
                              ? 'bg-white text-black font-semibold'
                              : 'text-zinc-400 hover:text-white'
                          }`}
                        >
                          {e.label}
                        </button>
                      ))}
                    </div>

                    <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-white/[0.09]" />

                    {(
                      [
                        { id: 'hud', label: 'HUD Vol/Brillo' },
                        { id: 'focus', label: 'Enfoque' },
                      ] as const
                    ).map((m) => (
                      <button
                        key={m.id}
                        type="button"
                        onClick={() => onSelectSideMode(m.id)}
                        className={`${btnBase} ${
                          sideEnabled && sideMode === m.id ? btnActive : btnIdle
                        }`}
                      >
                        {m.label}
                      </button>
                    ))}
                  </div>

                  <span className="text-[11px] text-zinc-500">
                    Desliza la rueda sobre el lateral para alternar módulos
                  </span>
                </div>
              )}

              {activeTab === 'physics' && (
                <div className="flex flex-col gap-3">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <div
                      role="group"
                      aria-label="Motor de renderizado de luz"
                      className="inline-flex items-center gap-0.5 rounded-[9px] bg-white/[0.045] p-0.5"
                    >
                      {(
                        [
                          { id: 'webgl', label: 'WebGL' },
                          { id: 'canvas', label: 'Canvas 2D' },
                          { id: 'css', label: 'CSS Blur' },
                        ] as const
                      ).map((eng) => (
                        <button
                          key={eng.id}
                          type="button"
                          onClick={() => onSelectEngine(eng.id)}
                          className={`h-[24px] rounded-[7px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors ${
                            engineMode === eng.id
                              ? 'bg-white text-black font-semibold'
                              : 'text-zinc-400 hover:text-white'
                          }`}
                        >
                          {eng.label}
                        </button>
                      ))}
                    </div>

                    <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-white/[0.09]" />

                    {(['auto', 'loud', 'silent'] as const).map((m) => (
                      <button
                        key={m}
                        type="button"
                        onClick={() => onSelectAudioMode(m)}
                        className={`${btnBase} ${!micActive && audioMode === m ? btnSoft : btnIdle}`}
                      >
                        {m === 'auto' ? 'Auto' : m === 'loud' ? 'Fuerte' : 'Silencio'}
                      </button>
                    ))}

                    <button
                      type="button"
                      onClick={onTriggerPulse}
                      className={`${btnBase} ${btnIdle}`}
                    >
                      <Zap className="h-3 w-3" />
                      <span>Pulso</span>
                    </button>

                    <button
                      type="button"
                      onClick={onToggleMic}
                      className={`${btnBase} ${
                        micActive
                          ? 'bg-rose-500/22 text-rose-200 hover:bg-rose-500/30'
                          : btnIdle
                      }`}
                    >
                      {micActive ? <MicOff className="h-3 w-3" /> : <Mic className="h-3 w-3" />}
                      <span>{micActive ? 'Detener Mic' : 'Micrófono'}</span>
                    </button>

                    <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-white/[0.09]" />

                    {isMusicLike ? (
                      TRACKS.map((tr, idx) => (
                        <button
                          key={tr.id}
                          type="button"
                          onClick={() => onSelectTrack(idx)}
                          className={`${btnBase} ${trackIdx === idx ? btnSoft : btnIdle}`}
                        >
                          {tr.title.split(' ')[0]}
                        </button>
                      ))
                    ) : (
                      <>
                        {(
                          [
                            { id: 'iridescent', label: 'Iridiscente' },
                            { id: 'theme', label: 'Acento' },
                            { id: 'ice', label: 'Cian' },
                            { id: 'mono', label: 'Mono' },
                          ] as const
                        ).map((p) => (
                          <button
                            key={p.id}
                            type="button"
                            onClick={() => onSelectAuroraPreset(p.id)}
                            className={`${btnBase} ${auroraPreset === p.id ? btnSoft : btnIdle}`}
                          >
                            {p.label}
                          </button>
                        ))}
                        <label className="inline-flex h-[28px] cursor-pointer items-center gap-1.5 rounded-[8px] bg-white/[0.05] px-2 text-[11px] text-zinc-300 hover:bg-white/[0.09]">
                          <input
                            type="color"
                            aria-label="Custom aurora color"
                            value={customAuroraHex}
                            onChange={(e) => onCustomHexChange(e.target.value)}
                            className="h-3.5 w-3.5 cursor-pointer rounded border-0 bg-transparent p-0"
                          />
                          <span>Custom</span>
                        </label>
                      </>
                    )}
                  </div>

                  {/* Clean Spring Sliders Row (Zero Telemetry Clutter) */}
                  <div className="flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-white/[0.06] pt-2.5 text-[11px] text-zinc-400">
                    <label className="inline-flex items-center gap-2">
                      <span>Stiffness</span>
                      <input
                        type="range"
                        aria-label="Spring stiffness"
                        min={40}
                        max={420}
                        value={spring.stiffness}
                        onChange={(e) => onSpringChange({ stiffness: Number(e.target.value) })}
                        className="studio-range w-[76px]"
                      />
                      <span className="font-mono-tech tabular w-7 text-right text-zinc-200">
                        {spring.stiffness}
                      </span>
                    </label>

                    <label className="inline-flex items-center gap-2">
                      <span>Damping</span>
                      <input
                        type="range"
                        aria-label="Spring damping"
                        min={4}
                        max={36}
                        value={spring.damping}
                        onChange={(e) => onSpringChange({ damping: Number(e.target.value) })}
                        className="studio-range w-[64px]"
                      />
                      <span className="font-mono-tech tabular w-5 text-right text-zinc-200">
                        {spring.damping}
                      </span>
                    </label>

                    <label className="inline-flex items-center gap-2">
                      <span>Altura</span>
                      <input
                        type="range"
                        aria-label="Glow height intensity"
                        min={40}
                        max={150}
                        value={Math.round(spring.intensity * 100)}
                        onChange={(e) =>
                          onSpringChange({ intensity: Number(e.target.value) / 100 })
                        }
                        className="studio-range w-[68px]"
                      />
                      <span className="font-mono-tech tabular w-9 text-right text-zinc-200">
                        {Math.round(spring.intensity * 100)}%
                      </span>
                    </label>

                    <label className="inline-flex items-center gap-2">
                      <span>Refracción</span>
                      <input
                        type="range"
                        aria-label="Optical refraction dispersion"
                        min={0}
                        max={100}
                        value={Math.round(spring.refraction * 100)}
                        onChange={(e) =>
                          onSpringChange({ refraction: Number(e.target.value) / 100 })
                        }
                        className="studio-range w-[68px]"
                      />
                      <span className="font-mono-tech tabular w-9 text-right text-zinc-200">
                        {Math.round(spring.refraction * 100)}%
                      </span>
                    </label>

                    <label className="inline-flex items-center gap-2">
                      <span>Cromática</span>
                      <input
                        type="range"
                        aria-label="Chromatic Intensity"
                        min={0}
                        max={100}
                        value={Math.round(spring.chromaticIntensity * 100)}
                        onChange={(e) =>
                          onSpringChange({ chromaticIntensity: Number(e.target.value) / 100 })
                        }
                        className="studio-range w-[68px]"
                      />
                      <span className="font-mono-tech tabular w-9 text-right text-zinc-200">
                        {Math.round(spring.chromaticIntensity * 100)}%
                      </span>
                    </label>
                  </div>

                  {/* Real-Time WebGL 1/4-Res FPS & Open/Close Stability Readout */}
                  <LiveWebglFpsReadout onRunCycle={onRunTransitionCycle} />
                </div>
              )}
            </motion.div>
          </AnimatePresence>
        </div>
        </div>
      </motion.div>
    </footer>
  );
});
