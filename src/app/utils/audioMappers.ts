import type { AppAudioSession } from '../../config/types';
import type { WasapiSessionDto } from '../../engine/nativeIpc';

export function clampPercent(val: number): number {
  return Math.max(0, Math.min(100, Math.round(val)));
}

export function mapWasapiSessionDto(s: WasapiSessionDto): AppAudioSession {
  return {
    id: s.id,
    name: s.name,
    channel: s.channel,
    volume: s.volume,
    muted: s.muted,
    accent: s.accent,
    glyph: s.glyph,
  };
}
