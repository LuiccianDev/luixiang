import { memo, type MutableRefObject } from 'react';
import type {
  MiniNotchMode,
  NotchEyeConfig,
  NotchEyeMoodState,
  NotchEyePreviewRequest,
  TrackItem,
} from '../config/types';
import { DEFAULT_NOTCH_EYE_CONFIG } from '../engine/eyes';
import { useI18n } from '../i18n/I18nContext';
import { ExpressiveNotchEyes, type NotchEyeContextSignal } from './ExpressiveEyes';

export interface PointerPositionState {
  x: number;
  y: number;
  active: boolean;
}

interface MiniNotchContentProps {
  mode: MiniNotchMode;
  clockStr: string;
  track: TrackItem;
  pointerPosRef: MutableRefObject<PointerPositionState>;
  eyeConfig?: NotchEyeConfig;
  eyeColor?: string;
  lastActivityMsRef?: MutableRefObject<number>;
  silentFocusActive?: boolean;
  eyePreviewRequest?: NotchEyePreviewRequest | null;
  eyeContextSignal?: NotchEyeContextSignal | null;
  onEyeMoodChange?: (mood: NotchEyeMoodState) => void;
}

const MINI_EQ_BARS = [
  { height: 4, delay: '0s', duration: '0.82s' },
  { height: 8, delay: '-0.28s', duration: '0.68s' },
  { height: 11, delay: '-0.12s', duration: '0.74s' },
  { height: 8, delay: '-0.44s', duration: '0.70s' },
  { height: 4, delay: '-0.18s', duration: '0.86s' },
];

export const MiniNotchContent = memo(function MiniNotchContent({
  mode,
  clockStr,
  track,
  pointerPosRef,
  eyeConfig = DEFAULT_NOTCH_EYE_CONFIG,
  eyeColor = '#FFFFFF',
  lastActivityMsRef,
  silentFocusActive = false,
  eyePreviewRequest = null,
  eyeContextSignal = null,
  onEyeMoodChange,
}: MiniNotchContentProps) {
  const { t } = useI18n();
  return (
    <div
      data-testid="mini-notch-content"
      data-mini-mode={mode}
      className="relative flex h-full w-full items-center justify-center"
    >
      {mode === 'ambient_eyes' ? (
        <ExpressiveNotchEyes
          eyeConfig={eyeConfig}
          eyeColor={eyeColor}
          pointerPosRef={pointerPosRef}
          lastActivityMsRef={lastActivityMsRef}
          silentFocusActive={silentFocusActive}
          previewRequest={eyePreviewRequest}
          contextSignal={eyeContextSignal}
          onMoodChange={onEyeMoodChange}
          testId="mini-notch-eyes"
        />
      ) : (
        <div
          className="flex h-full w-full items-center justify-between px-3.5"
          aria-label={t('mini.ariaPlaying', { title: track.title, clock: clockStr })}
        >
          {/* Compact Track Cover Artwork */}
          <div
            data-testid="mini-notch-art"
            className="relative flex h-[18px] w-[18px] shrink-0 items-center justify-center overflow-hidden rounded-[5px] ring-1 ring-white/15"
            style={{
              background: track.artworkDataUrl
                ? '#09090B'
                : `linear-gradient(135deg, ${track.art[0]} 0%, ${track.art[1]} 54%, ${track.art[2]} 100%)`,
            }}
          >
            {track.artworkDataUrl ? (
              <img
                src={track.artworkDataUrl}
                alt=""
                width={18}
                height={18}
                draggable={false}
                className="h-full w-full object-cover"
              />
            ) : (
              <>
                <span
                  aria-hidden="true"
                  className="h-[6px] w-[6px] rounded-full border border-white/45 bg-black/35"
                />
                <span
                  aria-hidden="true"
                  className="pointer-events-none absolute inset-0 bg-gradient-to-b from-white/22 via-transparent to-black/30"
                />
              </>
            )}
          </div>

          {/* Crisp Centered Tabular Digital Clock */}
          <span
            data-testid="mini-notch-clock"
            className="tabular text-[13.5px] font-semibold leading-none tracking-[-0.015em] text-white"
          >
            {clockStr}
          </span>

          {/* 5-Bar Symmetric White Audio Waveform synced to Track BPM (isolated 18x13 compositor box) */}
          <div
            data-testid="mini-notch-eq"
            className="flex h-[13px] w-[18px] shrink-0 transform-gpu items-center justify-center gap-[2px]"
            style={{ contain: 'strict' }}
            aria-hidden="true"
          >
            {MINI_EQ_BARS.map((bar, idx) => {
              const beatSec = 60 / Math.max(60, Math.min(180, track.bpm || 108));
              const mult = [1.28, 1.0, 0.92, 1.04, 1.32][idx] ?? 1.0;
              return (
                <span
                  key={idx}
                  className="mini-eq-bar"
                  style={{
                    height: `${bar.height}px`,
                    animationDelay: bar.delay,
                    animationDuration: `${(beatSec * mult).toFixed(2)}s`,
                  }}
                />
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
});
