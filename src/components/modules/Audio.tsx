import {
  useState,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import {
  Globe,
  Headphones,
  Mic,
  MicOff,
  Music,
  PhoneCall,
  RotateCcw,
  Volume2,
  VolumeX,
} from 'lucide-react';
import type { AppAudioSession } from '../../config/types';
import { useI18n } from '../../i18n/I18nContext';

interface AudioMixerModuleProps {
  sessions: AppAudioSession[];
  onChangeVolume: (id: string, volume: number) => void;
  onToggleMute: (id: string) => void;
  onResetChannel: (channel: 'output' | 'input') => void;
}

function SessionGlyph({
  glyph,
  muted,
  channel,
}: {
  glyph: AppAudioSession['glyph'];
  muted: boolean;
  channel: 'output' | 'input';
}) {
  if (muted) {
    return channel === 'input' ? (
      <MicOff className="h-[11.5px] w-[11.5px] text-zinc-400" strokeWidth={2.1} />
    ) : (
      <VolumeX className="h-[11.5px] w-[11.5px] text-zinc-400" strokeWidth={2.1} />
    );
  }
  switch (glyph) {
    case 'music':
      return <Music className="h-[11.5px] w-[11.5px] text-white/90" strokeWidth={2.1} />;
    case 'call':
      return <PhoneCall className="h-[11.5px] w-[11.5px] text-white/90" strokeWidth={2.1} />;
    case 'browser':
      return <Globe className="h-[11.5px] w-[11.5px] text-white/90" strokeWidth={2.1} />;
    case 'podcast':
      return <Headphones className="h-[11.5px] w-[11.5px] text-white/90" strokeWidth={2.1} />;
    case 'mic':
      return <Mic className="h-[11.5px] w-[11.5px] text-white/90" strokeWidth={2.1} />;
  }
}

export function AudioMixerModule({
  sessions,
  onChangeVolume,
  onToggleMute,
  onResetChannel,
}: AudioMixerModuleProps) {
  const { t } = useI18n();
  const [channel, setChannel] = useState<'output' | 'input'>('output');
  const [draggingId, setDraggingId] = useState<string | null>(null);

  const visibleSessions = sessions.filter((s) => s.channel === channel);

  const updateFromPointer = (
    e: ReactPointerEvent<HTMLDivElement>,
    id: string
  ) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    onChangeVolume(id, Math.round(ratio * 100));
  };

  return (
    <div className="flex h-full min-h-0 w-full flex-col justify-between gap-1.5">
      {/* Top Header: Rounded-Full Segmented Pill (Apps | Mic) + Circular Reset Button */}
      <div className="flex h-[24px] shrink-0 items-center justify-between">
        <div
          role="tablist"
          aria-label={t('audio.tabAria')}
          className="inline-flex items-center gap-0.5 rounded-full bg-white/[0.07] p-0.5"
        >
          <button
            type="button"
            role="tab"
            aria-selected={channel === 'output'}
            onClick={() => setChannel('output')}
            className={`inline-flex h-[20px] items-center gap-1.5 rounded-full px-2.5 text-[10.5px] font-semibold whitespace-nowrap transition-colors ${
              channel === 'output'
                ? 'bg-white/[0.17] text-white'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            <Volume2 className="h-3 w-3" strokeWidth={2.1} />
            <span>{t('audio.appsTab')}</span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={channel === 'input'}
            onClick={() => setChannel('input')}
            className={`inline-flex h-[20px] items-center gap-1.5 rounded-full px-2.5 text-[10.5px] font-semibold whitespace-nowrap transition-colors ${
              channel === 'input'
                ? 'bg-white/[0.17] text-white'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            <Mic className="h-3 w-3" strokeWidth={2.1} />
            <span>{t('audio.micTab')}</span>
          </button>
        </div>

        <button
          type="button"
          onClick={() => onResetChannel(channel)}
          aria-label={t('audio.resetAria')}
          title={t('audio.resetTitle')}
          className="flex h-[24px] w-[24px] items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/[0.10] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
        >
          <RotateCcw className="h-3 w-3" strokeWidth={2.1} />
        </button>
      </div>

      {/* Rounded-Full Monochrome Capsule Sliders (All 4 rows visible within 140px stage height) */}
      <div
        data-wheel-local="vertical"
        className="clean-scroll flex min-h-0 flex-1 flex-col justify-start gap-[4px]"
      >
        {visibleSessions.length === 0 ? (
          <div className="flex flex-1 items-center justify-center rounded-xl border border-dashed border-white/[0.10] bg-white/[0.03] px-3 py-4 text-center text-[11px] font-medium text-zinc-400">
            {channel === 'input'
              ? t('audio.noInputs')
              : t('audio.noOutputs')}
          </div>
        ) : (
        visibleSessions.map((session) => {
          const effVol = session.muted ? 0 : session.volume;
          const isDragging = draggingId === session.id;

          return (
            <div
              key={session.id}
              role="slider"
              tabIndex={0}
              data-wheel-allow-carousel="true"
              aria-label={t('audio.volumeAria', { name: session.name })}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={effVol}
              onPointerDown={(e) => {
                const target = e.target as HTMLElement | null;
                if (target?.closest('[data-mute-btn="true"]')) return;
                e.currentTarget.setPointerCapture(e.pointerId);
                setDraggingId(session.id);
                updateFromPointer(e, session.id);
              }}
              onPointerMove={(e) => {
                if (draggingId !== session.id && e.buttons !== 1) return;
                updateFromPointer(e, session.id);
              }}
              onPointerUp={(e) => {
                if (e.currentTarget.hasPointerCapture(e.pointerId)) {
                  e.currentTarget.releasePointerCapture(e.pointerId);
                }
                setDraggingId(null);
              }}
              onPointerCancel={() => setDraggingId(null)}
              onKeyDown={(e) => {
                if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
                  e.preventDefault();
                  onChangeVolume(session.id, Math.min(100, session.volume + 5));
                } else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
                  e.preventDefault();
                  onChangeVolume(session.id, Math.max(0, session.volume - 5));
                } else if (e.key === 'Home') {
                  e.preventDefault();
                  onChangeVolume(session.id, 0);
                } else if (e.key === 'End') {
                  e.preventDefault();
                  onChangeVolume(session.id, 100);
                }
              }}
              className={`group relative flex h-[24px] w-full shrink-0 cursor-ew-resize touch-none items-center justify-between overflow-hidden rounded-full px-1 select-none transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                isDragging
                  ? 'bg-white/[0.09]'
                  : 'bg-white/[0.055] hover:bg-white/[0.08]'
              }`}
            >
              {/* Clean Monochrome / Smoked-White Capsule Fill */}
              <div
                aria-hidden="true"
                className={`pointer-events-none absolute inset-y-0 left-0 ${
                  isDragging ? '' : 'transition-[width] duration-100'
                }`}
                style={{
                  width: `${effVol}%`,
                  backgroundColor: session.muted
                    ? 'rgba(255, 255, 255, 0.05)'
                    : isDragging
                      ? 'rgba(255, 255, 255, 0.22)'
                      : 'rgba(255, 255, 255, 0.165)',
                }}
              />

              {/* Subtle Midpoint Vertical Tick Mark */}
              <span
                aria-hidden="true"
                className="pointer-events-none absolute inset-y-[5px] left-1/2 w-[1px] bg-white/[0.15]"
              />

              {/* Left Inside Capsule: Round Dark Icon Button (White Icon) + App Name */}
              <div className="relative z-10 flex min-w-0 items-center gap-2.5">
                <button
                  type="button"
                  data-mute-btn="true"
                  onPointerDown={(e) => e.stopPropagation()}
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleMute(session.id);
                  }}
                  aria-label={
                    session.muted
                      ? t('audio.unmuteSessionAria', { name: session.name })
                      : t('audio.muteSessionAria', { name: session.name })
                  }
                  title={session.muted ? t('audio.unmuteTitle') : t('audio.muteTitle')}
                  className={`flex h-[18px] w-[18px] shrink-0 items-center justify-center rounded-full transition-all active:scale-95 ${
                    session.muted
                      ? 'bg-black/45 text-zinc-400 hover:bg-black/65'
                      : 'bg-black/50 text-white hover:bg-black/70'
                  }`}
                >
                  <SessionGlyph
                    glyph={session.glyph}
                    muted={session.muted}
                    channel={channel}
                  />
                </button>

                <span
                  title={session.name}
                  className={`truncate text-[11.5px] font-semibold tracking-[-0.01em] transition-colors ${
                    session.muted
                      ? 'text-zinc-500 line-through'
                      : 'text-white'
                  }`}
                >
                  {session.name}
                </span>
              </div>

              {/* Right Inside Capsule: Tabular Volume Percentage */}
              <span
                className={`tabular relative z-10 pr-2.5 text-right text-[11px] font-semibold transition-colors ${
                  session.muted
                    ? 'text-zinc-500'
                    : 'text-white/95'
                }`}
              >
                {session.muted ? t('audio.mutedBadge') : `${session.volume}%`}
              </span>
            </div>
          );
        })
        )}
      </div>
    </div>
  );
}
