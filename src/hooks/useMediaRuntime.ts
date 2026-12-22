import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type MutableRefObject,
} from 'react';
import { TRACKS } from '../config/data';
import { deriveHarmonicPalette, rgbToHex } from '../engine/color';
import {
  applyMediaPositionTick,
  hasNowPlayingChanged,
  listenNativeEvent,
  nativeGetNowPlaying,
  nativeMediaCommand,
  nativeSetAudioSession,
  type GsmtcNowPlayingDto,
  type MediaPositionTickDto,
} from '../engine/nativeIpc';

export interface UseMediaRuntimeParams {
  nativeDesktop: boolean;
  isExpandedRef: MutableRefObject<boolean>;
  keepLyricsAliveRef?: MutableRefObject<boolean>;
  isShellTransitioningRef: MutableRefObject<boolean>;
  onPulse: () => void;
}

export function useMediaRuntime({
  nativeDesktop,
  isExpandedRef,
  keepLyricsAliveRef,
  isShellTransitioningRef,
  onPulse,
}: UseMediaRuntimeParams) {
  const [nativeNowPlaying, setNativeNowPlaying] = useState<GsmtcNowPlayingDto | null>(null);
  const [trackIdx, setTrackIdx] = useState(0);
  const [musicEmpty, setMusicEmpty] = useState(nativeDesktop);
  const [isPlaying, setIsPlaying] = useState(false);
  const [elapsed, setElapsed] = useState(nativeDesktop ? 0 : 84);
  const [lyricIdx, setLyricIdx] = useState(nativeDesktop ? 0 : 1);

  /* Music playback elapsed ticker (skips full-App React re-renders while collapsed or transitioning) */
  useEffect(() => {
    if (!isPlaying || musicEmpty) return;
    const isNativeRealTrack = Boolean(nativeDesktop && nativeNowPlaying?.active);
    const maxDur = isNativeRealTrack
      ? Math.max(1, nativeNowPlaying?.durationSec ?? 1)
      : TRACKS[trackIdx].duration;
    const id = window.setInterval(() => {
      if ((!isExpandedRef.current && !keepLyricsAliveRef?.current) || isShellTransitioningRef.current) return;
      setElapsed((prev) => {
        const next = prev + 1;
        if (next >= maxDur) return isNativeRealTrack ? maxDur : 0;
        if (isNativeRealTrack) {
          const synced = nativeNowPlaying?.lyrics ?? [];
          if (synced.length > 0 && nativeNowPlaying?.lyricsStatus === 'synced') {
            const posMs = next * 1000;
            let active = 0;
            for (let i = 0; i < synced.length; i++) {
              if (synced[i].timestampMs <= posMs) active = i;
              else break;
            }
            setLyricIdx(active);
          }
        } else if (next % 7 === 0) {
          setLyricIdx((li) => (li + 1) % TRACKS[trackIdx].lyrics.length);
        }
        return next;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [isPlaying, musicEmpty, trackIdx, nativeDesktop, nativeNowPlaying, isExpandedRef, keepLyricsAliveRef, isShellTransitioningRef]);

  /* Live WinRT GSMTC Now Playing push subscription (`media:updated` + `media:position`) + initial cached snapshot hydration */
  const lastNowPlayingRef = useRef<GsmtcNowPlayingDto | null>(null);
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    let unlistenUpdated: (() => void) | null = null;
    let unlistenPosition: (() => void) | null = null;

    const applySnapshot = (next: GsmtcNowPlayingDto) => {
      if (cancelled) return;
      if (
        hasNowPlayingChanged(lastNowPlayingRef.current, next, {
          ignorePositionWhenIdle: !isExpandedRef.current && !keepLyricsAliveRef?.current,
        })
      ) {
        lastNowPlayingRef.current = next;
        setNativeNowPlaying(next);
        if (next.active) {
          setMusicEmpty(false);
          setIsPlaying(next.isPlaying);
          setElapsed(next.positionSec);
          if (typeof next.activeLyricIndex === 'number') {
            setLyricIdx(next.activeLyricIndex);
          } else if ((next.lyrics?.length ?? 0) === 0) {
            setLyricIdx(0);
          }
        } else {
          setIsPlaying(false);
          setMusicEmpty(true);
          setElapsed(0);
          setLyricIdx(0);
        }
      }
    };

    const applyPositionTick = (tick: MediaPositionTickDto) => {
      if (cancelled) return;
      const merged = applyMediaPositionTick(lastNowPlayingRef.current, tick);
      if (!merged || merged === lastNowPlayingRef.current) return;
      lastNowPlayingRef.current = merged;
      if (
        (!isExpandedRef.current && !keepLyricsAliveRef?.current) ||
        isShellTransitioningRef.current
      ) {
        return;
      }
      setElapsed(tick.positionSec);
      if (typeof tick.activeLyricIndex === 'number') {
        setLyricIdx(tick.activeLyricIndex);
      }
    };

    void nativeGetNowPlaying().then((res) => {
      if (!cancelled && res.ok) {
        applySnapshot(res.data);
      }
    });

    void listenNativeEvent<GsmtcNowPlayingDto>('media:updated', (payload) => {
      if (payload) {
        applySnapshot(payload);
      }
    }).then((fn) => {
      if (cancelled) fn();
      else unlistenUpdated = fn;
    });

    void listenNativeEvent<MediaPositionTickDto>('media:position', (payload) => {
      if (payload) {
        applyPositionTick(payload);
      }
    }).then((fn) => {
      if (cancelled) fn();
      else unlistenPosition = fn;
    });

    return () => {
      cancelled = true;
      unlistenUpdated?.();
      unlistenPosition?.();
    };
  }, [nativeDesktop, isExpandedRef, keepLyricsAliveRef, isShellTransitioningRef]);

  const currentTrack = useMemo(() => {
    const base = TRACKS[trackIdx];
    if (!nativeNowPlaying?.active) {
      if (!nativeDesktop) return base;
      return {
        ...base,
        id: 'gsmtc_idle',
        title: 'Not Playing',
        artist: 'Sin reproducción activa',
        duration: 0,
        artworkDataUrl: undefined,
        dominantColorHex: undefined,
        sourceApp: undefined,
        syncedLyrics: [],
        lyrics: [],
        lyricsStatus: 'idle' as const,
      };
    }
    const dominantHex = nativeNowPlaying.dominantColorHex || undefined;
    const harmonicPalette: [string, string, string, string, string] = dominantHex
      ? (deriveHarmonicPalette(dominantHex).map(rgbToHex) as [
          string,
          string,
          string,
          string,
          string,
        ])
      : base.palette;
    const syncedLines = nativeNowPlaying.lyrics ?? [];
    return {
      ...base,
      id: `gsmtc_${nativeNowPlaying.artworkHash ?? nativeNowPlaying.title}`,
      title: nativeNowPlaying.title || base.title,
      artist: nativeNowPlaying.artist || nativeNowPlaying.sourceApp || base.artist,
      duration: Math.max(1, nativeNowPlaying.durationSec || base.duration),
      palette: harmonicPalette,
      art: dominantHex
        ? ([harmonicPalette[0], dominantHex, harmonicPalette[3]] as [string, string, string])
        : base.art,
      artworkDataUrl: nativeNowPlaying.artworkDataUrl || undefined,
      dominantColorHex: dominantHex,
      sourceApp: nativeNowPlaying.sourceApp || undefined,
      syncedLyrics: syncedLines,
      lyrics: syncedLines.map((l) => l.text),
      lyricsStatus: nativeNowPlaying.lyricsStatus ?? 'idle',
    };
  }, [trackIdx, nativeNowPlaying, nativeDesktop]);

  const handleSwitchTrack = useCallback(
    (dir: -1 | 1) => {
      if (nativeDesktop) {
        void nativeMediaCommand(dir > 0 ? 'next' : 'previous');
        onPulse();
        if (nativeNowPlaying?.active) {
          return;
        }
      }
      setTrackIdx((i) => (i + dir + TRACKS.length) % TRACKS.length);
      setElapsed(42);
      setLyricIdx(1);
      onPulse();
    },
    [nativeDesktop, nativeNowPlaying?.active, onPulse]
  );

  const toggleMediaPlay = useCallback(
    (clearEmpty = true) => {
      if (nativeDesktop && !nativeNowPlaying?.active) {
        void nativeMediaCommand('toggle_play');
        return;
      }
      if (clearEmpty) {
        setMusicEmpty(false);
      }
      if (nativeDesktop) {
        void nativeMediaCommand('toggle_play');
      }
      setIsPlaying((p) => !p);
    },
    [nativeDesktop, nativeNowPlaying?.active]
  );

  const seekMedia = useCallback(
    (sec: number) => {
      if (nativeDesktop) {
        void nativeMediaCommand('seek', sec);
      }
      setElapsed(sec);
    },
    [nativeDesktop]
  );

  const selectMediaLyric = useCallback(
    (idx: number) => {
      setLyricIdx(idx);
      const targetLine = currentTrack.syncedLyrics?.[idx];
      if (targetLine && targetLine.timestampMs > 0) {
        const sec = Math.floor(targetLine.timestampMs / 1000);
        setElapsed(sec);
        if (nativeDesktop) {
          void nativeMediaCommand('seek', sec);
        }
      }
    },
    [currentTrack.syncedLyrics, nativeDesktop]
  );

  const toggleMasterMute = useCallback(() => {
    if (!nativeDesktop) return;
    const nextMuted = !(nativeNowPlaying?.isMuted ?? false);
    void nativeSetAudioSession('master', { muted: nextMuted });
    setNativeNowPlaying((prev) => (prev ? { ...prev, isMuted: nextMuted } : prev));
  }, [nativeDesktop, nativeNowPlaying?.isMuted]);

  const selectTrackPreset = useCallback(
    (idx: number) => {
      setTrackIdx(idx);
      setElapsed(42);
      setLyricIdx(1);
      onPulse();
    },
    [onPulse]
  );

  return {
    nativeNowPlaying,
    trackIdx,
    musicEmpty,
    setMusicEmpty,
    isPlaying,
    setIsPlaying,
    elapsed,
    lyricIdx,
    currentTrack,
    handleSwitchTrack,
    toggleMediaPlay,
    seekMedia,
    selectMediaLyric,
    toggleMasterMute,
    selectTrackPreset,
  };
}
