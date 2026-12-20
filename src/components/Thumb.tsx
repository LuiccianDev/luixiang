import type { TrackItem } from '../config/types';

export function TrackThumb({ track, size }: { track: TrackItem; size: number }) {
  const gradId = `trArt_${track.id}_${size}`;
  const radius = size > 30 ? 12 : 6;
  if (track.artworkDataUrl) {
    return (
      <img
        src={track.artworkDataUrl}
        alt=""
        width={size}
        height={size}
        draggable={false}
        className="shrink-0 object-cover transition-opacity duration-200"
        style={{ width: size, height: size, borderRadius: radius }}
      />
    );
  }
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 56 56"
      className="shrink-0"
      style={{ borderRadius: radius }}
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={gradId} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stopColor={track.art[0]} />
          <stop offset="55%" stopColor={track.art[1]} />
          <stop offset="100%" stopColor={track.art[2]} />
        </linearGradient>
      </defs>
      <rect width="56" height="56" rx="12" fill={`url(#${gradId})`} />
      <circle
        cx="28"
        cy="28"
        r="14"
        fill="none"
        stroke="rgba(255,255,255,0.45)"
        strokeWidth="2"
      />
      <circle cx="28" cy="28" r="5" fill="rgba(255,255,255,0.78)" />
    </svg>
  );
}

export function AudioBars({ paused }: { paused: boolean }) {
  return (
    <div
      className={`flex h-3 items-end gap-[2px] ${paused ? 'audio-bars-paused' : ''}`}
      aria-hidden="true"
    >
      <span className="audio-bar h-[6px]" style={{ animationDelay: '0s' }} />
      <span className="audio-bar h-[11px]" style={{ animationDelay: '0.18s' }} />
      <span className="audio-bar h-[8px]" style={{ animationDelay: '0.34s' }} />
      <span className="audio-bar h-[10px]" style={{ animationDelay: '0.12s' }} />
    </div>
  );
}
