import { useState, type DragEvent, type FormEvent, type PointerEvent as ReactPointerEvent, type WheelEvent as ReactWheelEvent } from 'react';
import { Check, Pause, Pin, Play, Plus, RotateCcw, Upload, Volume2, VolumeX, X } from 'lucide-react';
import type {
  ClipboardItem,
  ShelfFileItem,
  SyncedNoteItem,
  TodoItem,
  WaterHourBucket,
} from '../../config/types';
import { formatMmSs } from '../../config/data';
import { formatByteSize } from '../../engine/plugins';
import { useI18n } from '../../i18n/I18nContext';

/* ---------------------------------------------------------------------------
   POMODORO MODULE (Tactile Amber Horizontal Ruler Dial)
   --------------------------------------------------------------------------- */
interface PomodoroModuleProps {
  pomoSec: number;
  pomoDurationMin: number;
  pomoPhase: 'focus' | 'break';
  pomoRunning: boolean;
  pomoSoundOn: boolean;
  onToggleRun: () => void;
  onReset: () => void;
  onSetPhase: (phase: 'focus' | 'break') => void;
  onSetDurationMin: (minutes: number) => void;
  onToggleSound: () => void;
}

const RULER_MIN = 5;
const RULER_MAX = 45;
const RULER_TICKS = Array.from({ length: RULER_MAX - RULER_MIN + 1 }, (_, i) => RULER_MIN + i);

export function PomodoroModule({
  pomoSec,
  pomoDurationMin,
  pomoPhase,
  pomoRunning,
  pomoSoundOn,
  onToggleRun,
  onReset,
  onSetPhase,
  onSetDurationMin,
  onToggleSound,
}: PomodoroModuleProps) {
  const { t } = useI18n();
  const updateFromPointer = (e: ReactPointerEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const nextMin = Math.round(RULER_MIN + ratio * (RULER_MAX - RULER_MIN));
    onSetDurationMin(nextMin);
  };

  const handleRulerWheel = (e: ReactWheelEvent<HTMLDivElement>) => {
    e.preventDefault();
    const delta = e.deltaY < 0 ? 1 : -1;
    onSetDurationMin(Math.max(RULER_MIN, Math.min(RULER_MAX, pomoDurationMin + delta)));
  };

  const pointerPct = ((pomoDurationMin - RULER_MIN) / (RULER_MAX - RULER_MIN)) * 100;

  return (
    <div className="flex h-full w-full flex-col justify-between py-0.5">
      {/* Top Focus / Break Segmented Switcher */}
      <div className="flex items-center justify-between gap-2">
        <div
          role="tablist"
          aria-label={t('pomodoro.modeAria')}
          className="inline-flex items-center gap-0.5 rounded-full border border-white/[0.07] bg-white/[0.045] p-0.5"
        >
          <button
            type="button"
            role="tab"
            aria-selected={pomoPhase === 'focus'}
            onClick={() => onSetPhase('focus')}
            className={`h-[22px] rounded-full px-3 text-[10.5px] font-medium transition-all ${
              pomoPhase === 'focus'
                ? 'bg-indigo-500/[0.18] text-indigo-100 shadow-[inset_0_1px_0_rgba(255,255,255,0.14)]'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            {t('pomodoro.focus')}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={pomoPhase === 'break'}
            onClick={() => onSetPhase('break')}
            className={`h-[22px] rounded-full px-3 text-[10.5px] font-medium transition-all ${
              pomoPhase === 'break'
                ? 'bg-emerald-500/[0.16] text-emerald-100 shadow-[inset_0_1px_0_rgba(255,255,255,0.14)]'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            {t('pomodoro.break')}
          </button>
        </div>

        <span className="tabular text-[10.5px] font-medium text-zinc-400">
          {pomoRunning ? t('pomodoro.runningBubble') : `${pomoDurationMin} min`}
        </span>
      </div>

      {/* Center Tactile Horizontal Ruler Dial (Soft Architectural Slate & Indigo) */}
      <div
        role="slider"
        tabIndex={0}
        aria-label={t('pomodoro.durationAria')}
        aria-valuemin={RULER_MIN}
        aria-valuemax={RULER_MAX}
        aria-valuenow={pomoDurationMin}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          updateFromPointer(e);
        }}
        onPointerMove={(e) => {
          if (e.buttons !== 1) return;
          updateFromPointer(e);
        }}
        onWheel={handleRulerWheel}
        onKeyDown={(e) => {
          if (e.key === 'ArrowRight') onSetDurationMin(Math.min(RULER_MAX, pomoDurationMin + 1));
          if (e.key === 'ArrowLeft') onSetDurationMin(Math.max(RULER_MIN, pomoDurationMin - 1));
        }}
        className="relative flex cursor-ew-resize flex-col justify-center py-1 select-none focus-visible:outline-2 focus-visible:outline-indigo-400/60"
      >
        {/* Minute Labels Row */}
        <div className="tabular relative mb-1 h-[13px] w-full text-[9.5px] font-medium">
          {[10, 15, 20, 25, 30, 35, 40].map((mark) => {
            const leftPct = ((mark - RULER_MIN) / (RULER_MAX - RULER_MIN)) * 100;
            const isNear = Math.abs(pomoDurationMin - mark) <= 1;
            return (
              <span
                key={mark}
                className={`absolute -translate-x-1/2 transition-colors ${
                  isNear ? 'font-semibold text-zinc-100' : 'text-zinc-500'
                }`}
                style={{ left: `${leftPct}%` }}
              >
                {mark}
              </span>
            );
          })}
        </div>

        {/* Vertical Tick Marks */}
        <div className="relative flex h-[20px] w-full items-center justify-between">
          {RULER_TICKS.map((m) => {
            const isMajor = m % 5 === 0;
            const isSelected = m === pomoDurationMin;
            const dist = Math.abs(m - pomoDurationMin);
            const isNearActive = dist <= 3;
            const accentHex = pomoPhase === 'break' ? '#6EE7B7' : '#A5B4FC';
            const tickColor = isSelected
              ? '#F4F4F5'
              : isNearActive
                ? accentHex
                : isMajor
                  ? 'rgba(255, 255, 255, 0.26)'
                  : 'rgba(255, 255, 255, 0.12)';
            const tickOpacity = isSelected
              ? 0.95
              : isNearActive
                ? Math.max(0.38, 0.72 - dist * 0.12)
                : 1;

            return (
              <span
                key={m}
                className="block w-[1.5px] rounded-full transition-all duration-100"
                style={{
                  height: isSelected ? 20 : isMajor ? 14 : 9,
                  backgroundColor: tickColor,
                  opacity: tickOpacity,
                }}
              />
            );
          })}
        </div>

        {/* Soft Harmonic Caret */}
        <div className="relative mt-0.5 h-[6px] w-full">
          <span
            aria-hidden="true"
            className="absolute -translate-x-1/2 border-x-[4px] border-b-[5px] border-x-transparent"
            style={{
              left: `${pointerPct}%`,
              borderBottomColor: pomoPhase === 'break' ? '#6EE7B7' : '#A5B4FC',
              opacity: 0.85,
            }}
          />
        </div>
      </div>

      {/* Bottom Action Bar + Calm Chronograph Countdown Readout */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={onToggleRun}
            aria-label={pomoRunning ? t('pomodoro.pauseAria') : t('pomodoro.startAria')}
            className={`inline-flex h-[28px] items-center gap-1.5 rounded-full border px-3.5 text-[11px] font-medium whitespace-nowrap transition-all active:scale-95 ${
              pomoPhase === 'break'
                ? 'border-emerald-400/25 bg-emerald-500/[0.14] text-emerald-100 hover:bg-emerald-500/[0.22]'
                : 'border-indigo-400/25 bg-indigo-500/[0.15] text-indigo-100 hover:bg-indigo-500/[0.23]'
            }`}
          >
            {pomoRunning ? (
              <Pause className="h-3 w-3 fill-current opacity-90" />
            ) : (
              <Play className="h-3 w-3 fill-current opacity-90" />
            )}
            <span>{pomoRunning ? t('pomodoro.pause') : t('pomodoro.start')}</span>
          </button>

          <button
            type="button"
            onClick={onToggleSound}
            aria-label={pomoSoundOn ? t('pomodoro.muteAlertAria') : t('pomodoro.unmuteAlertAria')}
            title={pomoSoundOn ? t('pomodoro.soundOnTitle') : t('pomodoro.soundOffTitle')}
            className={`flex h-[28px] w-[28px] items-center justify-center rounded-full transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              pomoSoundOn
                ? 'bg-white/[0.06] text-indigo-200/90 hover:bg-white/[0.12] hover:text-white'
                : 'text-zinc-500 hover:bg-white/[0.07] hover:text-zinc-300'
            }`}
          >
            {pomoSoundOn ? <Volume2 className="h-3.5 w-3.5" /> : <VolumeX className="h-3.5 w-3.5" />}
          </button>

          <button
            type="button"
            onClick={onReset}
            aria-label={t('pomodoro.resetAria')}
            title={t('common.reset')}
            className="flex h-[28px] w-[28px] items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-zinc-100 focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <RotateCcw className="h-3 w-3" />
          </button>
        </div>

        <div
          className={`tabular text-[25px] leading-none font-semibold tracking-tight transition-colors ${
            pomoPhase === 'break'
              ? 'text-emerald-200/90'
              : pomoRunning
                ? 'text-indigo-100'
                : 'text-zinc-100'
          }`}
        >
          {formatMmSs(pomoSec)}
        </div>
      </div>
    </div>
  );
}

/* ---------------------------------------------------------------------------
   WATER REMINDER MODULE
   --------------------------------------------------------------------------- */
interface WaterModuleProps {
  waterMl: number;
  waterGoal: number;
  waterChart: 'ring' | 'hourly';
  waterHourly: WaterHourBucket[];
  onDrink: (amount?: number) => void;
  onReset: () => void;
  onSwitchChart: (chart: 'ring' | 'hourly') => void;
}

export function WaterModule({
  waterMl,
  waterGoal,
  waterChart,
  waterHourly,
  onDrink,
  onReset,
  onSwitchChart,
}: WaterModuleProps) {
  const { t } = useI18n();
  const pct = Math.min(100, Math.round((waterMl / waterGoal) * 100));
  const liters = (waterMl / 1000).toFixed(1);
  const remainingMl = Math.max(0, waterGoal - waterMl);
  const circ = 2 * Math.PI * 30;
  const offset = circ * (1 - pct / 100);

  return (
    <div className="grid h-full w-full grid-cols-[1.15fr_0.85fr] items-stretch gap-6">
      <div className="flex flex-col justify-between py-0.5">
        <div className="flex items-baseline justify-between gap-2">
          <div className="flex items-baseline gap-1">
            <span className="tabular text-[26px] leading-none font-bold tracking-tight" style={{ color: 'var(--text-1)' }}>
              {liters}
            </span>
            <span className="text-[11px] font-medium" style={{ color: 'var(--text-3)' }}>
              / {(waterGoal / 1000).toFixed(1)} L
            </span>
          </div>
          <span
            className="tabular text-[10.5px] font-medium whitespace-nowrap"
            style={{ color: pct >= 100 ? 'var(--accent-water)' : 'var(--text-3)' }}
          >
            {pct >= 100
              ? t('water.goalMet')
              : waterMl === 0
                ? t('water.noLogsToday')
                : `${waterMl} ml · ${pct}%`}
          </span>
        </div>

        <div className="flex flex-col gap-1.5">
          <div
            className="h-[3.5px] w-full overflow-hidden rounded-full"
            style={{ background: 'var(--track-bg)' }}
          >
            <div
              className="h-full rounded-full transition-[width] duration-300"
              style={{ width: `${pct}%`, background: 'var(--accent-water)' }}
            />
          </div>
          <div className="tabular text-[10.5px]" style={{ color: 'var(--text-2)' }}>
            {remainingMl > 0
              ? t('water.remainingToday', { ml: remainingMl })
              : t('water.dailyComplete')}
          </div>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => onDrink(250)}
            className="flex h-[26px] items-center justify-center rounded-full bg-sky-400/[0.16] px-3 text-[10.5px] font-semibold whitespace-nowrap text-sky-200 transition-all hover:bg-sky-400/[0.24] active:scale-95"
          >
            +250 ml
          </button>
          <button
            type="button"
            onClick={() => onDrink(150)}
            className="flex h-[26px] items-center justify-center rounded-full bg-white/[0.07] px-3 text-[10.5px] font-medium whitespace-nowrap text-white/85 transition-colors hover:bg-white/[0.13] hover:text-white"
          >
            +150 ml
          </button>
          <button
            type="button"
            onClick={onReset}
            aria-label={t('water.resetAria')}
            title={t('common.reset')}
            className="flex h-[26px] w-[26px] shrink-0 items-center justify-center rounded-full text-white/45 transition-colors hover:bg-white/[0.08] hover:text-white/85"
          >
            <RotateCcw className="h-3 w-3" />
          </button>
        </div>
      </div>

      <div className="flex flex-col justify-between border-l border-white/[0.08] py-0.5 pl-6">
        <div className="flex justify-center">
          <div
            className="inline-flex items-center gap-0.5 rounded-full p-0.5"
            style={{ background: 'var(--pill-bg)' }}
          >
            {(['ring', 'hourly'] as const).map((tab) => (
              <button
                key={tab}
                type="button"
                onClick={() => onSwitchChart(tab)}
                className="rounded-full px-2.5 py-0.5 text-[9.5px] font-semibold transition-colors"
                style={
                  waterChart === tab
                    ? { background: 'var(--pill-hover)', color: 'var(--text-1)' }
                    : { color: 'var(--text-3)' }
                }
              >
                {tab === 'ring' ? t('water.chart.ring') : t('water.chart.hourly')}
              </button>
            ))}
          </div>
        </div>

        {waterChart === 'ring' ? (
          <div className="flex flex-1 items-center justify-center pt-1">
            <div className="relative flex h-[70px] w-[70px] items-center justify-center">
              <svg width="70" height="70" viewBox="0 0 74 74" className="-rotate-90" aria-hidden="true">
                <circle cx="37" cy="37" r="30" stroke="var(--track-bg)" strokeWidth="4.5" fill="none" />
                <circle
                  cx="37"
                  cy="37"
                  r="30"
                  stroke="var(--accent-water)"
                  strokeWidth="4.5"
                  fill="none"
                  strokeLinecap="round"
                  strokeDasharray={circ}
                  strokeDashoffset={offset}
                  style={{ transition: 'stroke-dashoffset 0.45s var(--spring)' }}
                />
              </svg>
              <div className="absolute flex flex-col items-center leading-none">
                <span className="tabular text-[14.5px] font-semibold" style={{ color: 'var(--text-1)' }}>
                  {pct}%
                </span>
                <span className="mt-0.5 text-[9px] font-medium" style={{ color: 'var(--text-3)' }}>
                  {t('water.today')}
                </span>
              </div>
            </div>
          </div>
        ) : (
          <div className="flex flex-1 items-end gap-1.5 pt-2">
            {waterHourly.map((b) => {
              const h = Math.min(100, Math.round((b.ml / 350) * 100));
              return (
                <div
                  key={b.h}
                  title={`${b.h}:00 · ${b.ml} ml`}
                  className="flex h-[70px] flex-1 flex-col items-center justify-end gap-1"
                >
                  <div
                    className="flex w-[6px] flex-1 items-end overflow-hidden rounded-full"
                    style={{ background: 'var(--pill-bg)' }}
                  >
                    <div
                      className="w-full rounded-full transition-[height] duration-300"
                      style={{ height: `${h}%`, background: 'var(--accent-grad)' }}
                    />
                  </div>
                  <span className="tabular text-[8.5px]" style={{ color: 'var(--text-3)' }}>
                    {['09', '12', '15'].includes(b.h) ? b.h : '\u00A0'}
                  </span>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}

/* ---------------------------------------------------------------------------
   SHELF MODULE (Drag & Drop Files + Clipboard History)
   --------------------------------------------------------------------------- */
interface ShelfModuleProps {
  isNativeDesktopHost?: boolean;
  shelfTab: 'files' | 'clipboard';
  files: ShelfFileItem[];
  clipboard: ClipboardItem[];
  copiedKey: string | null;
  onSwitchTab: (tab: 'files' | 'clipboard') => void;
  onAddFiles: (newFiles: Array<{ name: string; ext: string; size?: string; rawFile?: File }>) => void;
  onRequestPickFiles?: () => void;
  onRemoveFile: (id: string) => void;
  onCopy: (text: string, key: string, toastMsg: string) => void;
  onToast: (msg: string) => void;
}

export function ShelfModule({
  isNativeDesktopHost = false,
  shelfTab,
  files,
  clipboard,
  copiedKey,
  onSwitchTab,
  onAddFiles,
  onRequestPickFiles,
  onRemoveFile,
  onCopy,
  onToast,
}: ShelfModuleProps) {
  const { t } = useI18n();
  const [dragging, setDragging] = useState(false);

  const handleDrop = (e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setDragging(false);
    const dropped = Array.from(e.dataTransfer.files);
    if (dropped.length > 0) {
      onAddFiles(
        dropped.map((f) => {
          const parts = f.name.split('.');
          const ext = parts.length > 1 ? parts[parts.length - 1].toUpperCase().slice(0, 4) : 'FILE';
          return {
            name: f.name,
            ext,
            size: formatByteSize(f.size),
            rawFile: f,
          };
        })
      );
    }
  };

  return (
    <div
      onDragOver={(e) => {
        e.preventDefault();
        setDragging(true);
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={handleDrop}
      className={`flex h-full w-full flex-col rounded-xl transition-colors ${
        dragging ? 'bg-white/[0.06] ring-1 ring-white/20' : ''
      }`}
    >
      <div className="flex items-center justify-between border-b border-white/[0.06] pb-1">
        <div className="flex gap-3.5">
          {(['files', 'clipboard'] as const).map((tab) => (
            <button
              key={tab}
              type="button"
              onClick={() => onSwitchTab(tab)}
              className="border-b-[1.5px] pb-1 -mb-[5px] text-[11px] font-medium transition-colors"
              style={{
                color: shelfTab === tab ? 'var(--text-1)' : 'var(--text-3)',
                borderColor: shelfTab === tab ? 'var(--accent-solid)' : 'transparent',
              }}
            >
              {tab === 'files' ? t('shelf.tab.files') : t('shelf.tab.clipboard')}
            </button>
          ))}
        </div>

        {shelfTab === 'files' && (
          isNativeDesktopHost ? (
            onRequestPickFiles && (
              <button
                type="button"
                onClick={onRequestPickFiles}
                className="flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-medium transition-colors hover:bg-white/10"
                style={{ color: 'var(--text-2)' }}
              >
                <Plus className="h-3 w-3" /> {t('shelf.addFile')}
              </button>
            )
          ) : (
            <button
              type="button"
              onClick={() =>
                onAddFiles([{ name: `notch_spec_${files.length + 1}.rs`, ext: 'RS' }])
              }
              className="flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-medium transition-colors hover:bg-white/10"
              style={{ color: 'var(--text-2)' }}
            >
              <Plus className="h-3 w-3" /> {t('shelf.dropFile')}
            </button>
          )
        )}
      </div>

      {shelfTab === 'files' ? (
        <div className="clean-scroll mt-1.5 flex flex-1 flex-col divide-y divide-white/[0.05]">
          {files.length === 0 ? (
            <div className="m-auto flex flex-col items-center gap-1 text-center" style={{ color: 'var(--text-3)' }}>
              <Upload className="h-4 w-4" />
              <span className="text-[11px]">
                {isNativeDesktopHost
                  ? t('shelf.emptyNative')
                  : t('shelf.emptyWeb')}
              </span>
            </div>
          ) : (
            files.map((f) => (
              <div
                key={f.id}
                className="row-hover-item flex items-center justify-between gap-2.5 rounded-lg px-2 py-1.5 transition-colors hover:bg-white/[0.05]"
              >
                <div className="flex min-w-0 items-center gap-2">
                  <span
                    className="font-mono-tech shrink-0 text-[9.5px] font-semibold"
                    style={{ color: 'var(--accent-water)' }}
                  >
                    {f.ext}
                  </span>
                  <span className="truncate text-[12px]" style={{ color: 'var(--text-1)' }}>
                    {f.name}
                  </span>
                </div>
                <div className="row-actions flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    onClick={() => {
                      if (f.content) {
                        onCopy(f.content, `shelf-${f.id}`, t('shelf.copiedToast', { name: f.name }));
                      } else if (isNativeDesktopHost && f.rawFile) {
                        const url = URL.createObjectURL(f.rawFile);
                        const a = document.createElement('a');
                        a.href = url;
                        a.download = f.name;
                        document.body.appendChild(a);
                        a.click();
                        document.body.removeChild(a);
                        window.setTimeout(() => URL.revokeObjectURL(url), 4000);
                        onToast(t('shelf.savingToast', { name: f.name }));
                      } else if (isNativeDesktopHost) {
                        onCopy(f.name, `shelf-${f.id}`, t('shelf.nameCopiedToast', { name: f.name }));
                      } else {
                        onToast(t('shelf.openingToast', { name: f.name }));
                      }
                    }}
                    className="rounded-full px-2 py-0.5 text-[10.5px] font-medium"
                    style={{ background: 'var(--pill-bg)', color: 'var(--text-1)' }}
                  >
                    {f.content
                      ? copiedKey === `shelf-${f.id}`
                        ? t('common.copied')
                        : t('common.copy')
                      : isNativeDesktopHost
                        ? f.rawFile
                          ? t('common.save')
                          : copiedKey === `shelf-${f.id}`
                            ? t('common.copied')
                            : t('common.copy')
                        : t('common.open')}
                  </button>
                  <button
                    type="button"
                    onClick={() => onRemoveFile(f.id)}
                    aria-label={t('shelf.removeAria', { name: f.name })}
                    className="flex h-5 w-5 items-center justify-center rounded-full hover:bg-white/10"
                    style={{ color: 'var(--text-2)' }}
                  >
                    <X className="h-3 w-3" />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      ) : (
        <div className="clean-scroll mt-1.5 flex flex-1 flex-col divide-y divide-white/[0.05]">
          {clipboard.map((c) => {
            const copied = copiedKey === `clip-${c.id}`;
            return (
              <div
                key={c.id}
                className="row-hover-item flex items-center justify-between gap-2.5 rounded-lg px-2 py-1.5 transition-colors hover:bg-white/[0.05]"
              >
                <span className="font-mono-tech truncate text-[11px]" style={{ color: 'var(--text-1)' }}>
                  {c.text}
                </span>
                <div className="relative flex min-w-[66px] shrink-0 items-center justify-end">
                  <span className="row-meta text-[10.5px]" style={{ color: 'var(--text-3)' }}>
                    {c.time}
                  </span>
                  <div className="row-actions absolute right-0">
                    <button
                      type="button"
                      onClick={() => onCopy(c.text, `clip-${c.id}`, t('shelf.copiedClipToast'))}
                      className="rounded-full px-2 py-0.5 text-[10.5px] font-medium whitespace-nowrap"
                      style={
                        copied
                          ? { background: 'rgba(52,211,153,0.18)', color: '#34D399' }
                          : { background: 'var(--pill-bg)', color: 'var(--text-1)' }
                      }
                    >
                      {copied ? t('common.copied') : t('common.copy')}
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

/* ---------------------------------------------------------------------------
   TODO & SYNCED NOTES MODULE
   --------------------------------------------------------------------------- */
interface TodoModuleProps {
  isNativeDesktopHost?: boolean;
  todos: TodoItem[];
  todoEmptyPreview: boolean;
  onToggleEmptyPreview: () => void;
  onAddTodo: (text: string) => void;
  onToggleTodo: (id: string) => void;
  onDeleteTodo: (id: string) => void;
  notes?: SyncedNoteItem[];
  onAddNote?: (title: string, body: string) => void;
  onToggleNotePin?: (noteId: string) => void;
  onDeleteNote?: (noteId: string) => void;
}

export function TodoModule({
  isNativeDesktopHost = false,
  todos,
  todoEmptyPreview,
  onToggleEmptyPreview,
  onAddTodo,
  onToggleTodo,
  onDeleteTodo,
  notes = [],
  onAddNote,
  onToggleNotePin,
  onDeleteNote,
}: TodoModuleProps) {
  const { t } = useI18n();
  const [subTab, setSubTab] = useState<'todos' | 'notes'>('todos');
  const [draft, setDraft] = useState('');
  const [noteTitle, setNoteTitle] = useState('');
  const list = isNativeDesktopHost ? todos : todoEmptyPreview ? [] : todos;
  const doneCount = list.filter((t) => t.done).length;
  const pct = list.length > 0 ? Math.round((doneCount / list.length) * 100) : 0;

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    const trimmed = draft.trim();
    if (!trimmed) return;
    onAddTodo(trimmed);
    setDraft('');
  };

  const handleNoteSubmit = (e: FormEvent) => {
    e.preventDefault();
    const trimmed = noteTitle.trim();
    if (!trimmed || !onAddNote) return;
    const [titlePart, ...bodyParts] = trimmed.split(':');
    const title = (bodyParts.length > 0 ? titlePart : trimmed).trim() || t('todo.quickNoteFallback');
    const body = bodyParts.length > 0 ? bodyParts.join(':').trim() : trimmed;
    onAddNote(title, body);
    setNoteTitle('');
  };

  return (
    <div className="grid h-full w-full grid-cols-[41%_1fr] items-stretch gap-6">
      <div className="flex flex-col justify-between py-0.5">
        <div className="flex items-center justify-between gap-2">
          <div className="inline-flex items-center gap-0.5 rounded-full bg-white/[0.05] p-0.5">
            <button
              type="button"
              onClick={() => setSubTab('todos')}
              className={`rounded-full px-2 py-0.5 text-[9.5px] font-medium transition-colors ${
                subTab === 'todos' ? 'bg-white/[0.15] text-white' : 'text-zinc-400 hover:text-zinc-200'
              }`}
            >
              {t('todo.tab.todos')}
            </button>
            <button
              type="button"
              onClick={() => setSubTab('notes')}
              className={`rounded-full px-2 py-0.5 text-[9.5px] font-medium transition-colors ${
                subTab === 'notes' ? 'bg-white/[0.15] text-white' : 'text-zinc-400 hover:text-zinc-200'
              }`}
            >
              {t('todo.tab.notes', { count: notes.length })}
            </button>
          </div>
          {!isNativeDesktopHost && subTab === 'todos' && (
            <button
              type="button"
              onClick={onToggleEmptyPreview}
              className="text-[10px] font-medium text-white/45 transition-colors hover:text-white/85"
            >
              {todoEmptyPreview ? t('todo.previewPopulated') : t('todo.previewEmpty')}
            </button>
          )}
        </div>

        {subTab === 'todos' ? (
          <>
            <div className="flex flex-col gap-1.5">
              <div className="flex items-baseline justify-between gap-2">
                <div className="flex items-baseline gap-1.5">
                  <span
                    className="tabular text-[25px] leading-none font-bold tracking-tight"
                    style={{ color: 'var(--text-1)' }}
                  >
                    {doneCount}/{list.length}
                  </span>
                  <span className="text-[10.5px]" style={{ color: 'var(--text-2)' }}>
                    {t('todo.doneCountLabel')}
                  </span>
                </div>
                {list.length > 0 && (
                  <span className="tabular text-[10.5px] font-medium" style={{ color: 'var(--accent-pos)' }}>
                    {pct}%
                  </span>
                )}
              </div>
              <div
                className="h-[3.5px] w-full overflow-hidden rounded-full"
                style={{ background: 'var(--track-bg)' }}
              >
                <div
                  className="h-full rounded-full transition-[width] duration-300"
                  style={{ width: `${pct}%`, background: 'var(--accent-pos)' }}
                />
              </div>
            </div>

            <form
              onSubmit={handleSubmit}
              className="flex h-[28px] items-center gap-1.5 rounded-full bg-white/[0.06] px-2.5 transition-colors focus-within:bg-white/[0.10]"
            >
              <Plus className="h-3 w-3 shrink-0" style={{ color: 'var(--text-3)' }} />
              <input
                type="text"
                aria-label={t('todo.addTaskAria')}
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                placeholder={t('todo.addTaskPlaceholder')}
                className="w-full bg-transparent text-[11px] outline-none placeholder:text-[var(--text-3)]"
                style={{ color: 'var(--text-1)' }}
              />
            </form>
          </>
        ) : (
          <>
            <div className="flex flex-col gap-1">
              <div className="flex items-baseline gap-1.5">
                <span
                  className="tabular text-[24px] leading-none font-bold tracking-tight"
                  style={{ color: 'var(--text-1)' }}
                >
                  {notes.length}
                </span>
                <span className="text-[10.5px]" style={{ color: 'var(--text-2)' }}>
                  {t('todo.notesSyncLabel')}
                </span>
              </div>
              <span className="text-[9.5px]" style={{ color: 'var(--text-3)' }}>
                {t('todo.notesSyncHint')}
              </span>
            </div>

            <form
              onSubmit={handleNoteSubmit}
              className="flex h-[28px] items-center gap-1.5 rounded-full bg-white/[0.06] px-2.5 transition-colors focus-within:bg-white/[0.10]"
            >
              <Plus className="h-3 w-3 shrink-0" style={{ color: 'var(--text-3)' }} />
              <input
                type="text"
                aria-label={t('todo.addNoteAria')}
                value={noteTitle}
                onChange={(e) => setNoteTitle(e.target.value)}
                placeholder={t('todo.addNotePlaceholder')}
                className="w-full bg-transparent text-[11px] outline-none placeholder:text-[var(--text-3)]"
                style={{ color: 'var(--text-1)' }}
              />
            </form>
          </>
        )}
      </div>

      {subTab === 'todos' ? (
        <div
          className={`clean-scroll flex h-full max-h-[124px] flex-col divide-y divide-white/[0.05] border-l border-white/[0.08] pl-6 ${
            list.length === 0 ? 'items-center justify-center divide-y-0' : 'justify-start'
          }`}
        >
          {list.length === 0 ? (
            <div className="flex flex-col items-center gap-2 text-center">
              <div className="flex flex-col items-center gap-0.5">
                <span className="text-[11.5px] font-medium text-white/70">
                  {t('todo.emptyTitle')}
                </span>
                <span className="text-[9.5px]" style={{ color: 'var(--text-3)' }}>
                  {t('todo.emptyHint')}
                </span>
              </div>
              <div className="flex items-center gap-1.5">
                {[t('todo.quickReview'), t('todo.quickShip')].map((quick) => (
                  <button
                    key={quick}
                    type="button"
                    onClick={() => onAddTodo(quick)}
                    className="inline-flex items-center gap-1 rounded-full border border-white/[0.08] bg-white/[0.04] px-2.5 py-0.5 text-[10px] font-medium text-white/65 transition-colors hover:bg-white/[0.10] hover:text-white"
                  >
                    <Plus className="h-2.5 w-2.5 opacity-70" />
                    <span>{quick}</span>
                  </button>
                ))}
              </div>
            </div>
          ) : (
            list.map((todo) => (
              <div
                key={todo.id}
                className="row-hover-item flex items-center justify-between gap-2 rounded-lg px-2 py-1 transition-colors hover:bg-white/[0.05]"
              >
                <button
                  type="button"
                  onClick={() => onToggleTodo(todo.id)}
                  className="flex min-w-0 flex-1 items-center gap-2 text-left"
                >
                  <span
                    className="flex h-[15px] w-[15px] shrink-0 items-center justify-center rounded-full"
                    style={
                      todo.done
                        ? { background: 'var(--accent-pos)', color: 'var(--notch-bg)' }
                        : { border: '1.5px solid var(--text-3)' }
                    }
                  >
                    {todo.done && <Check className="h-2.5 w-2.5 stroke-[3]" />}
                  </span>
                  <span
                    className="truncate text-[11.5px]"
                    style={
                      todo.done
                        ? { color: 'var(--text-3)', textDecoration: 'line-through' }
                        : { color: 'var(--text-1)' }
                    }
                  >
                    {todo.text}
                  </span>
                </button>

                <div className="row-actions shrink-0">
                  <button
                    type="button"
                    onClick={() => onDeleteTodo(todo.id)}
                    aria-label={t('todo.deleteTaskAria', { text: todo.text })}
                    className="flex h-5 w-5 items-center justify-center rounded-full hover:bg-white/10"
                    style={{ color: 'var(--text-2)' }}
                  >
                    <X className="h-3 w-3" />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      ) : (
        <div
          className={`clean-scroll flex h-full max-h-[124px] flex-col divide-y divide-white/[0.05] border-l border-white/[0.08] pl-6 ${
            notes.length === 0 ? 'items-center justify-center divide-y-0' : 'justify-start'
          }`}
        >
          {notes.length === 0 ? (
            <div className="flex flex-col items-center gap-1 text-center">
              <span className="text-[11.5px] font-medium text-white/70">{t('todo.notesEmptyTitle')}</span>
              <span className="text-[9.5px]" style={{ color: 'var(--text-3)' }}>
                {t('todo.notesEmptyHint')}
              </span>
            </div>
          ) : (
            notes.map((n) => (
              <div
                key={n.noteId}
                className="row-hover-item flex items-center justify-between gap-2 rounded-lg px-2 py-1 transition-colors hover:bg-white/[0.05]"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1.5">
                    {n.pinned && <Pin className="h-2.5 w-2.5 shrink-0 text-amber-300" />}
                    <span className="truncate text-[11.5px] font-medium" style={{ color: 'var(--text-1)' }}>
                      {n.title || t('todo.quickNoteFallback')}
                    </span>
                  </div>
                  {n.body && n.body !== n.title && (
                    <div className="truncate text-[10px]" style={{ color: 'var(--text-3)' }}>
                      {n.body}
                    </div>
                  )}
                </div>

                <div className="row-actions flex shrink-0 items-center gap-1">
                  {onToggleNotePin && (
                    <button
                      type="button"
                      onClick={() => onToggleNotePin(n.noteId)}
                      aria-label={t('todo.pinNoteAria', { title: n.title })}
                      className={`flex h-5 w-5 items-center justify-center rounded-full hover:bg-white/10 ${
                        n.pinned ? 'text-amber-300' : 'text-zinc-400'
                      }`}
                    >
                      <Pin className="h-2.5 w-2.5" />
                    </button>
                  )}
                  {onDeleteNote && (
                    <button
                      type="button"
                      onClick={() => onDeleteNote(n.noteId)}
                      aria-label={t('todo.deleteNoteAria', { title: n.title })}
                      className="flex h-5 w-5 items-center justify-center rounded-full hover:bg-white/10"
                      style={{ color: 'var(--text-2)' }}
                    >
                      <X className="h-3 w-3" />
                    </button>
                  )}
                </div>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
