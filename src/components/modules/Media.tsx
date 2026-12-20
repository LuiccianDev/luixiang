import { memo, type MouseEvent } from 'react';
import {
  MessageSquareQuote,
  Music,
  Pause,
  Play,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  Volume2,
  VolumeX,
} from 'lucide-react';
import type { TrackItem, ViewId } from '../../config/types';
import { formatMmSs } from '../../config/data';
import { useI18n } from '../../i18n/I18nContext';
import { TrackThumb } from '../Thumb';

interface MediaModulesProps {
  mode: 'music' | 'lyrics';
  track: TrackItem;
  musicEmpty: boolean;
  isPlaying: boolean;
  elapsed: number;
  lyricIdx: number;
  volume?: number;
  isMuted?: boolean;
  onToggleMute?: () => void;
  onTogglePlay: () => void;
  onSwitchTrack: (dir: -1 | 1) => void;
  onSeek: (seconds: number) => void;
  onSelectLyric: (idx: number) => void;
  onSelectView: (v: ViewId) => void;
}

export const MediaModules = memo(function MediaModules({
  mode,
  track,
  musicEmpty,
  isPlaying,
  elapsed,
  lyricIdx,
  volume,
  isMuted,
  onToggleMute,
  onTogglePlay,
  onSwitchTrack,
  onSeek,
  onSelectLyric,
  onSelectView,
}: MediaModulesProps) {
  const { t } = useI18n();
  const handleRailClick = (e: MouseEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    onSeek(Math.round(ratio * track.duration));
  };

  const pct = Math.min(100, Math.max(0, (elapsed / Math.max(1, track.duration)) * 100));
  const rem = Math.max(0, track.duration - elapsed);
  const lyricsCount = track.lyrics.length;
  const clampedLyricIdx =
    lyricsCount > 0 ? Math.max(0, Math.min(lyricsCount - 1, lyricIdx)) : 0;
  const windowStart = Math.max(
    0,
    Math.min(Math.max(0, lyricsCount - 4), clampedLyricIdx - 1)
  );
  const visibleLyrics = track.lyrics
    .slice(windowStart, windowStart + 4)
    .map((line, offset) => ({ line, idx: windowStart + offset }));
  const lyricsEmptyHint =
    track.lyricsStatus === 'loading'
      ? t('media.lyricsLoading')
      : t('media.lyricsEmpty');

  const subtleIconBtn =
    'flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.045] text-white/75 transition-all hover:bg-white/[0.13] hover:text-white active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60';

  /* Empty State — Seamlessly integrated into OLED Notch */
  if (mode === 'music' && musicEmpty) {
    return (
      <div className="flex h-full w-full flex-col justify-between py-0.5">
        <div className="flex items-center justify-between gap-3">
          <div className="flex items-center gap-3.5">
            <div
              className="flex h-[50px] w-[50px] shrink-0 items-center justify-center rounded-[13px] bg-white/[0.05]"
              style={{ color: 'var(--text-3)' }}
            >
              <Music className="h-5 w-5" />
            </div>
            <div>
              <div
                className="text-[14.5px] font-semibold tracking-[-0.01em]"
                style={{ color: 'var(--text-1)' }}
              >
                {t('media.notPlaying')}
              </div>
              <div className="mt-0.5 text-[11.5px]" style={{ color: 'var(--text-2)' }}>
                {t('media.notPlayingHint')}
              </div>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2.5 opacity-35">
          <span className="font-mono-tech tabular text-[10px]">00:00</span>
          <div className="h-[3px] flex-1 rounded-full" style={{ background: 'var(--track-bg)' }} />
          <span className="font-mono-tech tabular text-[10px]">-00:00</span>
        </div>

        <div className="flex items-center justify-between">
          <span className="flex h-7 w-7 items-center justify-center opacity-35" style={{ color: 'var(--text-3)' }}>
            <MessageSquareQuote className="h-3.5 w-3.5" />
          </span>
          <button
            type="button"
            onClick={onTogglePlay}
            aria-label={t('media.startPlaybackAria')}
            className="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.14] text-white transition-all hover:bg-white/[0.22] active:scale-95"
          >
            <Play className="ml-0.5 h-3.5 w-3.5 fill-current" />
          </button>
          <span className="flex h-7 w-7 items-center justify-center opacity-35" style={{ color: 'var(--text-3)' }}>
            <Volume2 className="h-3.5 w-3.5" />
          </span>
        </div>
      </div>
    );
  }

  /* Lyrics Split Mode — Borderless OLED Split (Player Left + Hairline Divider + Live Lyrics Right) */
  if (mode === 'lyrics') {
    return (
      <div className="grid h-full w-full grid-cols-[236px_1fr] items-stretch gap-6 py-0.5">
        <div className="flex flex-col justify-between py-0.5">
          <div className="flex items-center gap-3">
            <div className="shrink-0 overflow-hidden rounded-[11px]">
              <TrackThumb track={track} size={44} />
            </div>
            <div className="min-w-0">
              <div
                className="truncate text-[13.5px] font-semibold tracking-[-0.012em]"
                style={{ color: 'var(--text-1)' }}
              >
                {track.title}
              </div>
              <div className="mt-0.5 truncate text-[11px]" style={{ color: 'var(--text-2)' }}>
                {track.artist}
              </div>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <span className="font-mono-tech tabular w-8 text-[10px]" style={{ color: 'var(--text-2)' }}>
              {formatMmSs(elapsed)}
            </span>
            <div
              role="slider"
              aria-label={t('home.scrubberAria')}
              aria-valuemin={0}
              aria-valuemax={track.duration}
              aria-valuenow={elapsed}
              tabIndex={0}
              onClick={handleRailClick}
              onKeyDown={(e) => {
                if (e.key === 'ArrowRight') onSeek(Math.min(track.duration, elapsed + 10));
                if (e.key === 'ArrowLeft') onSeek(Math.max(0, elapsed - 10));
              }}
              className="relative h-[3px] flex-1 cursor-pointer rounded-full bg-white/[0.14]"
            >
              <div
                className="h-full rounded-full bg-white/90 transition-[width] duration-150"
                style={{ width: `${pct}%` }}
              />
            </div>
            <span className="font-mono-tech tabular w-9 text-right text-[10px]" style={{ color: 'var(--text-2)' }}>
              -{formatMmSs(rem)}
            </span>
          </div>

          <div className="flex items-center justify-between">
            <button
              type="button"
              onClick={() => onSelectView('music')}
              aria-label={t('media.backToMusicAria')}
              title={t('media.closeLyricsTitle')}
              className="flex h-7 w-7 items-center justify-center rounded-full bg-white text-black transition-transform active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <MessageSquareQuote className="h-3.5 w-3.5" />
            </button>

            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => onSwitchTrack(-1)}
                aria-label={t('home.prevTrackAria')}
                className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.10] hover:text-white"
              >
                <SkipBack className="h-3.5 w-3.5 fill-current" />
              </button>
              <button
                type="button"
                onClick={onTogglePlay}
                aria-label={isPlaying ? t('media.pauseSongAria') : t('media.playSongAria')}
                className="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.16] text-white transition-all hover:bg-white/[0.24] active:scale-95"
              >
                {isPlaying ? (
                  <Pause className="h-3.5 w-3.5 fill-current" />
                ) : (
                  <Play className="ml-0.5 h-3.5 w-3.5 fill-current" />
                )}
              </button>
              <button
                type="button"
                onClick={() => onSwitchTrack(1)}
                aria-label={t('home.nextTrackAria')}
                className="flex h-7 w-7 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.10] hover:text-white"
              >
                <SkipForward className="h-3.5 w-3.5 fill-current" />
              </button>
            </div>

            <span className="h-7 w-7 shrink-0" aria-hidden="true" />
          </div>
        </div>

        <div className="flex flex-col justify-center gap-1.5 border-l border-white/[0.08] pl-6">
          {visibleLyrics.length === 0 ? (
            <div className="text-[11.5px] italic" style={{ color: 'var(--text-3)' }}>
              {lyricsEmptyHint}
            </div>
          ) : (
            visibleLyrics.map(({ line, idx }) => {
              const active = idx === clampedLyricIdx;
              const isPast = idx < clampedLyricIdx;
              return (
                <button
                  key={`${idx}-${line}`}
                  type="button"
                  onClick={() => onSelectLyric(idx)}
                  className={`truncate text-left transition-all duration-300 focus-visible:outline-2 focus-visible:outline-white/60 ${
                    active
                      ? 'opacity-100'
                      : isPast
                        ? 'opacity-35 hover:opacity-75'
                        : 'opacity-60 hover:opacity-90'
                  }`}
                  style={{
                    fontSize: active ? '14px' : '11.5px',
                    fontWeight: active ? 600 : 400,
                    letterSpacing: active ? '-0.012em' : '0',
                    color: active ? 'var(--text-1)' : 'var(--text-2)',
                  }}
                >
                  {line}
                </button>
              );
            })
          )}
        </div>
      </div>
    );
  }

  /* Standalone Primary Music Module — Seamlessly Integrated Directly into OLED Notch */
  return (
    <div className="flex h-full w-full flex-col justify-between py-0.5">
      <div className="flex items-center justify-between gap-4">
        <div className="flex min-w-0 items-center gap-3.5">
          <div className="shrink-0 overflow-hidden rounded-[12px]">
            <TrackThumb track={track} size={48} />
          </div>
          <div className="min-w-0">
            <div
              className="truncate text-[14.5px] font-semibold tracking-[-0.015em]"
              style={{ color: 'var(--text-1)' }}
            >
              {track.title}
            </div>
            <div className="mt-0.5 truncate text-[11.5px]" style={{ color: 'var(--text-2)' }}>
              {track.artist}
            </div>
          </div>
        </div>

        <div className="flex min-w-0 max-w-[196px] flex-col items-end gap-1 text-right">
          <button
            type="button"
            onClick={() => onSelectView('lyrics')}
            title={t('media.openLyricsAria')}
            className="max-w-full truncate text-[11.5px] italic transition-colors hover:text-white"
            style={{ color: 'var(--text-2)' }}
          >
            {lyricsCount > 0
              ? `“${track.lyrics[clampedLyricIdx] ?? track.lyrics[0]}”`
              : lyricsEmptyHint}
          </button>
          {track.sourceApp && (
            <span
              className="text-[10px] font-medium whitespace-nowrap"
              style={{ color: 'var(--text-3)' }}
            >
              {track.sourceApp}
            </span>
          )}
        </div>
      </div>

      {/* Full-Width Scrubber */}
      <div className="flex items-center gap-2.5">
        <span className="font-mono-tech tabular w-8 text-[10px]" style={{ color: 'var(--text-2)' }}>
          {formatMmSs(elapsed)}
        </span>
        <div
          role="slider"
          aria-label={t('home.scrubberAria')}
          aria-valuemin={0}
          aria-valuemax={track.duration}
          aria-valuenow={elapsed}
          tabIndex={0}
          onClick={handleRailClick}
          onKeyDown={(e) => {
            if (e.key === 'ArrowRight') onSeek(Math.min(track.duration, elapsed + 10));
            if (e.key === 'ArrowLeft') onSeek(Math.max(0, elapsed - 10));
          }}
          className="relative h-[3.5px] flex-1 cursor-pointer rounded-full bg-white/[0.14]"
        >
          <div
            className="h-full rounded-full bg-white/92 transition-[width] duration-150"
            style={{ width: `${pct}%` }}
          />
        </div>
        <span className="font-mono-tech tabular w-9 text-right text-[10px]" style={{ color: 'var(--text-2)' }}>
          -{formatMmSs(rem)}
        </span>
      </div>

      {/* Clean Integrated Transport Controls */}
      <div className="flex items-center justify-between">
        <button
          type="button"
          onClick={() => onSelectView('lyrics')}
          aria-label={t('media.openLyricsAria')}
          title={t('media.openLyricsTitle')}
          className={subtleIconBtn}
        >
          <MessageSquareQuote className="h-[13px] w-[13px]" />
        </button>

        <div className="flex items-center gap-2.5">
          <button
            type="button"
            onClick={() => onSwitchTrack(-1)}
            aria-label={t('home.prevTrackAria')}
            className={subtleIconBtn}
          >
            <SkipBack className="h-[13px] w-[13px] fill-current" />
          </button>
          <button
            type="button"
            onClick={onTogglePlay}
            aria-label={isPlaying ? t('home.pauseMusicAria') : t('home.playMusicAria')}
            className="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.16] text-white transition-all hover:bg-white/[0.25] active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
          >
            {isPlaying ? (
              <Pause className="h-3.5 w-3.5 fill-current" />
            ) : (
              <Play className="ml-0.5 h-3.5 w-3.5 fill-current" />
            )}
          </button>
          <button
            type="button"
            onClick={() => onSwitchTrack(1)}
            aria-label={t('home.nextTrackAria')}
            className={subtleIconBtn}
          >
            <SkipForward className="h-[13px] w-[13px] fill-current" />
          </button>
        </div>

        <div className="flex items-center gap-1.5">
          {onToggleMute && (
            <button
              type="button"
              onClick={onToggleMute}
              aria-label={isMuted ? t('media.unmuteMasterAria') : t('media.muteMasterAria')}
              title={
                isMuted
                  ? t('media.masterMutedTitle')
                  : t('media.masterUnmutedTitle', {
                      vol: typeof volume === 'number' ? `${volume}% ` : '',
                    })
              }
              className={`flex h-7 items-center justify-center gap-1 rounded-full px-2 transition-all active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60 ${
                isMuted
                  ? 'bg-rose-500/20 text-rose-300 hover:bg-rose-500/30'
                  : 'bg-white/[0.045] text-white/75 hover:bg-white/[0.13] hover:text-white'
              }`}
            >
              {isMuted ? (
                <VolumeX className="h-[13px] w-[13px]" />
              ) : (
                <Volume2 className="h-[13px] w-[13px]" />
              )}
              {typeof volume === 'number' && !isMuted && (
                <span className="font-mono-tech tabular text-[9.5px] leading-none">
                  {volume}%
                </span>
              )}
            </button>
          )}
          <button
            type="button"
            onClick={() => onSelectView('audio')}
            aria-label={t('home.openAudioAria')}
            title={t('home.openAudioTitle')}
            className={subtleIconBtn}
          >
            <SlidersHorizontal className="h-[13px] w-[13px]" />
          </button>
        </div>
      </div>
    </div>
  );
});
