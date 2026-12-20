import { memo } from 'react';
import {
  Activity,
  CheckSquare,
  FolderOpen,
  MessageSquareQuote,
  Mic,
  Pause,
  Play,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  Sparkles,
  Timer,
} from 'lucide-react';
import type { TodoItem, TrackItem, ViewId } from '../../config/types';
import { formatMmSs } from '../../config/data';
import { useI18n } from '../../i18n/I18nContext';
import { AudioBars, TrackThumb } from '../Thumb';

interface HomeSplitModuleProps {
  track: TrackItem;
  isPlaying: boolean;
  elapsed: number;
  pomoSec?: number;
  pomoRunning?: boolean;
  pendingTodos?: TodoItem[];
  trayCount?: number;
  onTogglePlay: () => void;
  onSwitchTrack: (dir: -1 | 1) => void;
  onSeek: (sec: number) => void;
  onSelectView: (v: ViewId) => void;
  onTriggerDictation?: () => void;
}

export const HomeSplitModule = memo(function HomeSplitModule({
  track,
  isPlaying,
  elapsed,
  pomoSec = 25 * 60,
  pomoRunning = false,
  pendingTodos = [],
  trayCount = 0,
  onTogglePlay,
  onSwitchTrack,
  onSeek,
  onSelectView,
  onTriggerDictation,
}: HomeSplitModuleProps) {
  const { t } = useI18n();
  const pct = Math.min(100, Math.max(0, (elapsed / Math.max(1, track.duration)) * 100));
  const remaining = Math.max(0, track.duration - elapsed);
  const nextTask = pendingTodos[0]?.text ?? t('home.noPendingTasks');
  const secondTask = pendingTodos[1]?.text ?? null;

  return (
    <div className="grid h-full w-full grid-cols-[1.03fr_0.97fr] items-stretch gap-6 py-0.5">
      {/* Left Column: Compact OLED Media Player */}
      <div className="flex h-full min-w-0 flex-col justify-between py-0.5">
        <div className="flex items-center justify-between gap-2.5">
          <button
            type="button"
            onClick={() => onSelectView('music')}
            aria-label={t('home.openPlayerAria', { title: track.title })}
            className="flex min-w-0 items-center gap-3 text-left transition-opacity hover:opacity-90"
          >
            <div className="shrink-0 overflow-hidden rounded-[11px]">
              <TrackThumb track={track} size={44} />
            </div>
            <div className="min-w-0">
              <div className="truncate text-[13.5px] leading-tight font-semibold tracking-[-0.012em] text-white">
                {track.title}
              </div>
              <div className="mt-0.5 truncate text-[11px] text-zinc-400">
                {track.artist}
              </div>
            </div>
          </button>

          <div className="shrink-0">
            <AudioBars paused={!isPlaying} />
          </div>
        </div>

        {/* Interactive Progress Scrubber */}
        <div className="group flex items-center gap-2">
          <span className="font-mono-tech tabular w-[31px] text-[9.5px] text-zinc-400">
            {formatMmSs(elapsed)}
          </span>
          <div
            role="slider"
            tabIndex={0}
            data-wheel-allow-carousel="true"
            aria-label={t('home.scrubberAria')}
            aria-valuemin={0}
            aria-valuemax={track.duration}
            aria-valuenow={elapsed}
            onClick={(e) => {
              const rect = e.currentTarget.getBoundingClientRect();
              const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
              onSeek(Math.round(ratio * track.duration));
            }}
            onKeyDown={(e) => {
              if (e.key === 'ArrowRight') {
                e.preventDefault();
                onSeek(Math.min(track.duration, elapsed + 10));
              }
              if (e.key === 'ArrowLeft') {
                e.preventDefault();
                onSeek(Math.max(0, elapsed - 10));
              }
            }}
            className="relative flex h-[16px] flex-1 cursor-pointer items-center focus-visible:outline-none"
          >
            <div className="relative h-[3.5px] w-full rounded-full bg-white/[0.14] transition-colors group-hover:bg-white/[0.20]">
              <div
                className="h-full rounded-full bg-white/90 transition-[width] duration-150"
                style={{ width: `${pct}%` }}
              />
            </div>
          </div>
          <span className="font-mono-tech tabular w-[35px] text-right text-[9.5px] text-zinc-400">
            -{formatMmSs(remaining)}
          </span>
        </div>

        {/* Transport & Quick Audio/Lyrics Controls */}
        <div className="flex items-center justify-between">
          <button
            type="button"
            onClick={() => onSelectView('audio')}
            aria-label={t('home.openAudioAria')}
            title={t('home.openAudioTitle')}
            className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/[0.10] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <SlidersHorizontal className="h-3.5 w-3.5" />
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onSwitchTrack(-1)}
              aria-label={t('home.prevTrackAria')}
              className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.10] hover:text-white active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <SkipBack className="h-3.5 w-3.5 fill-current" />
            </button>
            <button
              type="button"
              onClick={onTogglePlay}
              aria-label={isPlaying ? t('home.pauseMusicAria') : t('home.playMusicAria')}
              className="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.17] text-white transition-all hover:bg-white/[0.25] active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              {isPlaying ? (
                <Pause className="h-3.5 w-3.5 fill-current" />
              ) : (
                <Play className="h-3.5 w-3.5 translate-x-[0.5px] fill-current" />
              )}
            </button>
            <button
              type="button"
              onClick={() => onSwitchTrack(1)}
              aria-label={t('home.nextTrackAria')}
              className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.10] hover:text-white active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <SkipForward className="h-3.5 w-3.5 fill-current" />
            </button>
          </div>

          <button
            type="button"
            onClick={() => onSelectView('lyrics')}
            aria-label={t('home.openLyricsAria')}
            title={t('home.lyricsTitle')}
            className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/[0.10] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <MessageSquareQuote className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Right Column: Hairline-Separated Day Hub (Unboxed Rows + Subtle Dividers, All Real Controls) */}
      <div className="flex h-full min-w-0 flex-col justify-between border-l border-white/[0.08] py-0.5 pl-6">
        {/* Top Context Strip: Real System Stats Shortcut + Active Focus Timer */}
        <div className="flex items-center justify-between gap-2 pb-1">
          <button
            type="button"
            onClick={() => onSelectView('telemetry')}
            aria-label={t('home.openTelemetryAria')}
            className="-ml-1.5 inline-flex h-[22px] items-center gap-1.5 rounded-md px-1.5 text-[10.5px] font-medium text-zinc-300 transition-colors hover:bg-white/[0.07] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <Activity className="h-3 w-3 text-emerald-400" />
            <span>{t('home.system')}</span>
          </button>

          <button
            type="button"
            onClick={() => onSelectView('pomodoro')}
            aria-label={t('home.openPomodoroAria')}
            className={`-mr-1.5 inline-flex h-[22px] items-center gap-1.5 rounded-md px-1.5 text-[10.5px] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              pomoRunning
                ? 'bg-indigo-500/[0.18] text-indigo-100'
                : 'text-zinc-300 hover:bg-white/[0.07] hover:text-white'
            }`}
          >
            <Timer className="h-3 w-3 text-indigo-300/90" />
            <span className="tabular">{formatMmSs(pomoSec)}</span>
          </button>
        </div>

        {/* Middle Context Rows: Real SQLite Todos & Tray Summary */}
        <div className="flex flex-col gap-0.5 border-y border-white/[0.07] py-1.5">
          <button
            type="button"
            onClick={() => onSelectView('todo')}
            className="group -mx-1.5 flex h-[24px] items-center justify-between gap-2 rounded-md px-1.5 text-left transition-colors hover:bg-white/[0.06] focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <div className="flex min-w-0 items-center gap-2">
              <CheckSquare className="h-3 w-3 shrink-0 text-zinc-400 group-hover:text-white" />
              <span className="truncate text-[11px] font-medium text-zinc-100 group-hover:text-white">
                {nextTask}
              </span>
            </div>
            <span className="tabular shrink-0 text-[10px] text-zinc-400">
              {t('home.pendingShort', { count: pendingTodos.length })}
            </span>
          </button>

          <button
            type="button"
            onClick={() => onSelectView(secondTask ? 'todo' : 'shelf')}
            className="group -mx-1.5 flex h-[24px] items-center justify-between gap-2 rounded-md px-1.5 text-left transition-colors hover:bg-white/[0.06] focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <div className="flex min-w-0 items-center gap-2">
              <span
                className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                  secondTask ? 'bg-indigo-300' : 'bg-zinc-500'
                }`}
              />
              <span className="truncate text-[11px] font-medium text-zinc-300 group-hover:text-white">
                {secondTask ??
                  (trayCount > 0
                    ? t('home.trayFiles', { count: trayCount })
                    : t('home.trayEmpty'))}
              </span>
            </div>
            <span className="font-mono-tech tabular shrink-0 text-[10px] text-zinc-500">
              {secondTask ? t('home.todoShort') : t('home.trayShort')}
            </span>
          </button>
        </div>

        {/* Bottom Quick Launchers: Subtle Hairline-Divided Actions (Ask AI · Dictado · Tray) */}
        <div className="-mx-1 flex items-center pt-1">
          <button
            type="button"
            onClick={() => onSelectView('ai')}
            className="inline-flex h-[24px] flex-1 items-center justify-center gap-1.5 rounded-md px-1.5 text-[10px] font-medium text-zinc-300 transition-colors hover:bg-white/[0.07] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <Sparkles className="h-2.5 w-2.5 text-indigo-300" />
            <span>{t('dock.askAi')}</span>
          </button>

          <span aria-hidden="true" className="h-3 w-px shrink-0 bg-white/[0.09]" />

          <button
            type="button"
            onClick={() =>
              onTriggerDictation ? onTriggerDictation() : onSelectView('dict_listening')
            }
            className="inline-flex h-[24px] flex-1 items-center justify-center gap-1.5 rounded-md px-1.5 text-[10px] font-medium text-zinc-300 transition-colors hover:bg-white/[0.07] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <Mic className="h-2.5 w-2.5 text-zinc-400" />
            <span>{t('home.dictation')}</span>
          </button>

          <span aria-hidden="true" className="h-3 w-px shrink-0 bg-white/[0.09]" />

          <button
            type="button"
            onClick={() => onSelectView('shelf')}
            className="inline-flex h-[24px] flex-1 items-center justify-center gap-1.5 rounded-md px-1.5 text-[10px] font-medium text-zinc-300 transition-colors hover:bg-white/[0.07] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <FolderOpen className="h-2.5 w-2.5 text-zinc-400" />
            <span className="tabular">{t('home.trayCount', { count: trayCount })}</span>
          </button>
        </div>
      </div>
    </div>
  );
});
