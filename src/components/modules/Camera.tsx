import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  Camera,
  FlipHorizontal2,
  RefreshCw,
} from 'lucide-react';
import {
  CAMERA_ASPECT_RATIOS,
  CAMERA_ASPECT_STORAGE_KEY,
  computeCoverCropRect,
  computePreviewVideoLayout,
  detectSymmetricBlackBars,
  haveActiveBoundsChangedSignificantly,
  nextCameraAspectPreset,
  normalizeCameraAspectPreset,
  type ActiveFrameBounds,
  type CameraAspectPreset,
} from '../../engine/cameraFrame';
import {
  buildVideoConstraints,
  DEFAULT_DEVICE_ID,
  formatCameraStreamError,
} from '../../engine/devices';
import { useI18n } from '../../i18n/I18nContext';

export interface CameraSnapshotPayload {
  title: string;
  blob: Blob | null;
  dataUrl: string | null;
  width: number;
  height: number;
}

interface FaceCameraModuleProps {
  selectedCameraDeviceId?: string;
  selectedCameraLabel?: string;
  onCameraPermissionGranted?: () => void;
  onFallbackToDefaultCamera?: () => void;
  onCaptureSnapshot: (payload: CameraSnapshotPayload) => Promise<void> | void;
  onClose: () => void;
  onToast: (msg: string) => void;
}

const ASPECT_VIEWPORT_CLASS: Readonly<Record<CameraAspectPreset, string>> = {
  '1:1': 'w-full max-w-[236px] aspect-square',
  '4:3': 'w-full max-w-[244px] aspect-[4/3]',
  '16:9': 'w-full max-w-[244px] aspect-video',
};

function loadSavedCameraAspect(): CameraAspectPreset {
  if (typeof window === 'undefined') return '1:1';
  try {
    return normalizeCameraAspectPreset(window.localStorage.getItem(CAMERA_ASPECT_STORAGE_KEY));
  } catch {
    return '1:1';
  }
}

export function FaceCameraModule({
  selectedCameraDeviceId = DEFAULT_DEVICE_ID,
  selectedCameraLabel,
  onCameraPermissionGranted,
  onFallbackToDefaultCamera,
  onCaptureSnapshot,
  onClose,
  onToast,
}: FaceCameraModuleProps) {
  const { language, t } = useI18n();
  const languageRef = useRef(language);
  languageRef.current = language;
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const probeCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const streamRequestSeqRef = useRef(0);
  const activeBoundsRef = useRef<ActiveFrameBounds | null>(null);
  const onCameraPermissionGrantedRef = useRef(onCameraPermissionGranted);
  onCameraPermissionGrantedRef.current = onCameraPermissionGranted;
  const onFallbackToDefaultCameraRef = useRef(onFallbackToDefaultCamera);
  onFallbackToDefaultCameraRef.current = onFallbackToDefaultCamera;

  const [streamReady, setStreamReady] = useState(false);
  const [cameraError, setCameraError] = useState<string | null>(null);
  const [mirrored, setMirrored] = useState(true);
  const [capturingFrame, setCapturingFrame] = useState(false);
  const [aspectPreset, setAspectPreset] = useState<CameraAspectPreset>(loadSavedCameraAspect);
  const [videoDimensions, setVideoDimensions] = useState<{ width: number; height: number } | null>(
    null
  );
  const [activeBounds, setActiveBounds] = useState<ActiveFrameBounds | null>(null);
  activeBoundsRef.current = activeBounds;

  const sampleBlackBars = useCallback(() => {
    const video = videoRef.current;
    if (!video || video.readyState < 2 || video.videoWidth <= 0 || video.videoHeight <= 0) {
      return;
    }

    const vw = video.videoWidth;
    const vh = video.videoHeight;
    const scale = Math.min(1, 120 / Math.max(vw, vh));
    const sampleW = Math.max(8, Math.round(vw * scale));
    const sampleH = Math.max(8, Math.round(vh * scale));

    let canvas = probeCanvasRef.current;
    if (!canvas) {
      canvas = document.createElement('canvas');
      probeCanvasRef.current = canvas;
    }
    if (canvas.width !== sampleW || canvas.height !== sampleH) {
      canvas.width = sampleW;
      canvas.height = sampleH;
    }

    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) return;

    try {
      ctx.drawImage(video, 0, 0, sampleW, sampleH);
      const frame = ctx.getImageData(0, 0, sampleW, sampleH);
      const detected = detectSymmetricBlackBars(frame.data, sampleW, sampleH, vw, vh);
      if (
        haveActiveBoundsChangedSignificantly(activeBoundsRef.current, detected, vw, vh, 0.02)
      ) {
        setActiveBounds(detected);
      }
    } catch {
      // Ignore transient GPU readback errors while stream transitions
    }
  }, []);

  const stopCameraStream = useCallback(() => {
    streamRequestSeqRef.current += 1;
    if (streamRef.current) {
      streamRef.current.getTracks().forEach((track) => track.stop());
      streamRef.current = null;
    }
    if (videoRef.current) {
      videoRef.current.srcObject = null;
    }
    setStreamReady(false);
    setVideoDimensions(null);
    setActiveBounds(null);
  }, []);

  const startCameraStream = useCallback(async () => {
    stopCameraStream();
    const requestId = streamRequestSeqRef.current;
    setCameraError(null);

    if (!navigator.mediaDevices?.getUserMedia) {
      setCameraError(t('camera.webrtcUnavailable'));
      return;
    }

    let stream: MediaStream | null = null;
    let fellBackToDefault = false;
    const hadCustomDeviceId =
      Boolean(selectedCameraDeviceId) && selectedCameraDeviceId !== DEFAULT_DEVICE_ID;

    try {
      stream = await navigator.mediaDevices.getUserMedia({
        video: buildVideoConstraints(selectedCameraDeviceId),
        audio: false,
      });
    } catch {
      // Automatic fallback to bare `{ video: true }` when saved deviceId or ideal constraints fail
      try {
        stream = await navigator.mediaDevices.getUserMedia({
          video: true,
          audio: false,
        });
        fellBackToDefault = hadCustomDeviceId;
      } catch (fallbackErr) {
        if (streamRequestSeqRef.current !== requestId) return;
        setCameraError(formatCameraStreamError(fallbackErr, languageRef.current));
        setStreamReady(false);
        return;
      }
    }

    if (streamRequestSeqRef.current !== requestId) {
      stream.getTracks().forEach((track) => track.stop());
      return;
    }

    streamRef.current = stream;
    if (videoRef.current) {
      videoRef.current.srcObject = stream;
      await videoRef.current.play().catch(() => {});
    }
    if (streamRequestSeqRef.current !== requestId) {
      stream.getTracks().forEach((track) => track.stop());
      return;
    }

    setStreamReady(true);
    if (fellBackToDefault) {
      onFallbackToDefaultCameraRef.current?.();
    }
    onCameraPermissionGrantedRef.current?.();
  }, [selectedCameraDeviceId, stopCameraStream]);

  useEffect(() => {
    startCameraStream();
    return () => {
      stopCameraStream();
    };
  }, [startCameraStream, stopCameraStream]);

  /* Sync natural stream dimensions + lightweight driver black-bar sampling on start and rotation */
  useEffect(() => {
    const video = videoRef.current;
    if (!video || !streamReady || cameraError) return;

    let initialRecheckTimer: number | null = null;
    let resizeRecheckTimer: number | null = null;

    const syncDimensions = () => {
      if (video.videoWidth > 0 && video.videoHeight > 0) {
        setVideoDimensions((prev) =>
          prev && prev.width === video.videoWidth && prev.height === video.videoHeight
            ? prev
            : { width: video.videoWidth, height: video.videoHeight }
        );
      }
    };

    const handlePlaying = () => {
      syncDimensions();
      sampleBlackBars();
      if (initialRecheckTimer !== null) {
        window.clearTimeout(initialRecheckTimer);
      }
      initialRecheckTimer = window.setTimeout(() => {
        sampleBlackBars();
      }, 450);
    };

    const handleResize = () => {
      setActiveBounds(null);
      syncDimensions();
      sampleBlackBars();
      if (resizeRecheckTimer !== null) {
        window.clearTimeout(resizeRecheckTimer);
      }
      resizeRecheckTimer = window.setTimeout(() => {
        sampleBlackBars();
      }, 250);
    };

    syncDimensions();
    if (video.readyState >= 2) {
      handlePlaying();
    }

    video.addEventListener('loadedmetadata', syncDimensions);
    video.addEventListener('playing', handlePlaying);
    video.addEventListener('resize', handleResize);

    // Covers virtual/phone cameras that rotate content inside a fixed output frame without firing `resize`
    const rotationPoll = window.setInterval(() => {
      sampleBlackBars();
    }, 1500);

    return () => {
      video.removeEventListener('loadedmetadata', syncDimensions);
      video.removeEventListener('playing', handlePlaying);
      video.removeEventListener('resize', handleResize);
      window.clearInterval(rotationPoll);
      if (initialRecheckTimer !== null) window.clearTimeout(initialRecheckTimer);
      if (resizeRecheckTimer !== null) window.clearTimeout(resizeRecheckTimer);
    };
  }, [cameraError, sampleBlackBars, streamReady]);

  const handleCycleAspect = useCallback(() => {
    setAspectPreset((prev) => {
      const next = nextCameraAspectPreset(prev);
      try {
        window.localStorage.setItem(CAMERA_ASPECT_STORAGE_KEY, next);
      } catch {
        // Ignore storage write errors
      }
      return next;
    });
  }, []);

  const previewLayoutStyle = useMemo(() => {
    if (!videoDimensions || !activeBounds) {
      return null;
    }
    const crop = computeCoverCropRect(
      videoDimensions.width,
      videoDimensions.height,
      CAMERA_ASPECT_RATIOS[aspectPreset],
      activeBounds
    );
    const layout = computePreviewVideoLayout(videoDimensions.width, videoDimensions.height, crop);
    return {
      width: `${layout.widthPct.toFixed(4)}%`,
      height: `${layout.heightPct.toFixed(4)}%`,
      left: `${layout.leftPct.toFixed(4)}%`,
      top: `${layout.topPct.toFixed(4)}%`,
    };
  }, [activeBounds, aspectPreset, videoDimensions]);

  const handleCaptureFrame = useCallback(async () => {
    const video = videoRef.current;
    if (
      !streamReady ||
      !video ||
      video.readyState < 2 ||
      video.videoWidth <= 0 ||
      video.videoHeight <= 0
    ) {
      onToast(t('camera.activateBeforeCaptureToast'));
      return;
    }
    if (capturingFrame) return;
    setCapturingFrame(true);
    try {
      const srcW = video.videoWidth;
      const srcH = video.videoHeight;
      const crop = computeCoverCropRect(
        srcW,
        srcH,
        CAMERA_ASPECT_RATIOS[aspectPreset],
        activeBoundsRef.current
      );

      const outW = Math.max(1, Math.round(crop.sw));
      const outH = Math.max(1, Math.round(crop.sh));
      const canvas = document.createElement('canvas');
      canvas.width = outW;
      canvas.height = outH;
      const ctx = canvas.getContext('2d');
      if (!ctx) {
        onToast(t('camera.canvasInitErrorToast'));
        return;
      }
      if (mirrored) {
        ctx.translate(outW, 0);
        ctx.scale(-1, 1);
      }
      ctx.drawImage(video, crop.sx, crop.sy, crop.sw, crop.sh, 0, 0, outW, outH);

      const pngBlob = await new Promise<Blob | null>((resolve) => {
        canvas.toBlob((b) => resolve(b), 'image/png');
      });

      const thumbScale = Math.min(1, 360 / Math.max(outW, outH));
      const thumbCanvas = document.createElement('canvas');
      thumbCanvas.width = Math.max(1, Math.round(outW * thumbScale));
      thumbCanvas.height = Math.max(1, Math.round(outH * thumbScale));
      const thumbCtx = thumbCanvas.getContext('2d');
      let thumbDataUrl: string | null = null;
      if (thumbCtx) {
        thumbCtx.drawImage(canvas, 0, 0, thumbCanvas.width, thumbCanvas.height);
        thumbDataUrl = thumbCanvas.toDataURL('image/png');
      }

      await onCaptureSnapshot({
        title: t('camera.snapshotTitle', { aspect: aspectPreset }),
        blob: pngBlob,
        dataUrl: thumbDataUrl,
        width: outW,
        height: outH,
      });
    } finally {
      setCapturingFrame(false);
    }
  }, [aspectPreset, capturingFrame, mirrored, onCaptureSnapshot, onToast, streamReady, t]);

  return (
    <div
      data-testid="face-camera-module"
      className="group/cam relative flex h-full w-full flex-col items-center justify-between px-4 pt-3.5 pb-4 select-none"
    >
      {/* Top Action Bar: Back, Aspect Ratio, Mirror, Snapshot */}
      <div className="flex w-full items-center justify-between">
        <button
          type="button"
          onClick={onClose}
          aria-label={t('camera.backAria')}
          className="inline-flex h-[24px] items-center gap-1 rounded-full bg-white/[0.07] px-2.5 text-[10.5px] font-medium text-zinc-300 transition-colors hover:bg-white/[0.15] hover:text-white"
        >
          <ArrowLeft className="h-3 w-3" />
          <span>{t('camera.back')}</span>
        </button>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={handleCycleAspect}
            aria-label={t('camera.aspectAria', { aspect: aspectPreset })}
            title={t('camera.aspectTitle')}
            className="inline-flex h-[24px] min-w-[36px] items-center justify-center rounded-full bg-white/[0.07] px-2 text-[10px] font-medium tabular-nums text-zinc-300 transition-colors hover:bg-white/[0.15] hover:text-white"
          >
            {aspectPreset}
          </button>

          <button
            type="button"
            onClick={() => setMirrored((m) => !m)}
            aria-label={t('camera.mirrorAria')}
            title={t('camera.mirrorTitle')}
            className="flex h-[24px] w-[24px] items-center justify-center rounded-full bg-white/[0.07] text-zinc-300 transition-colors hover:bg-white/[0.15] hover:text-white"
          >
            <FlipHorizontal2 className="h-3 w-3" />
          </button>

          <button
            type="button"
            disabled={!streamReady || capturingFrame}
            onClick={() => {
              void handleCaptureFrame();
            }}
            aria-label={t('camera.captureAria')}
            title={
              streamReady
                ? t('camera.captureTitleReady', { aspect: aspectPreset })
                : t('camera.captureTitleDisabled')
            }
            className="flex h-[24px] w-[24px] items-center justify-center rounded-full bg-white/[0.07] text-zinc-300 transition-colors hover:bg-white/[0.15] hover:text-white disabled:cursor-not-allowed disabled:opacity-40"
          >
            <Camera className="h-3 w-3" />
          </button>
        </div>
      </div>

      {/* WYSIWYG Aspect-Aware Camera Viewport */}
      <div className="flex w-full flex-1 items-center justify-center">
        <div
          className={`relative flex shrink-0 items-center justify-center overflow-hidden rounded-[22px] border border-white/[0.10] bg-[#141210] shadow-[inset_0_1px_1px_rgba(255,255,255,0.08)] transition-[width,height,aspect-ratio] duration-200 ${ASPECT_VIEWPORT_CLASS[aspectPreset]}`}
        >
          <div className={`relative h-full w-full ${mirrored ? '-scale-x-100' : ''}`}>
            <video
              ref={videoRef}
              autoPlay
              playsInline
              muted
              style={previewLayoutStyle ?? undefined}
              className={`max-w-none max-h-none object-cover transition-opacity duration-300 ${
                previewLayoutStyle ? 'absolute' : 'absolute inset-0 h-full w-full'
              } ${streamReady ? 'opacity-100' : 'opacity-0'}`}
            />
          </div>

          {!streamReady && (
            <div
              className="absolute inset-0 flex flex-col items-center justify-center p-3 text-center"
              style={{
                background:
                  'radial-gradient(circle at 48% 44%, rgba(234, 138, 83, 0.22), rgba(46, 36, 30, 0.72) 56%, rgba(12, 11, 11, 0.96) 100%)',
              }}
            >
              {cameraError && (
                <div className="relative z-20 flex max-w-[200px] flex-col items-center gap-1.5 rounded-[12px] border border-white/10 bg-black/75 px-2.5 py-2 backdrop-blur-md">
                  <p className="line-clamp-3 text-[9.5px] leading-snug text-zinc-200">
                    {cameraError}
                  </p>
                  <button
                    type="button"
                    onClick={() => {
                      void startCameraStream();
                    }}
                    className="inline-flex h-[22px] items-center gap-1 rounded-full border border-white/15 bg-white/[0.08] px-2.5 text-[10px] font-medium text-white transition-colors hover:bg-white/[0.16]"
                  >
                    <RefreshCw className="h-2.5 w-2.5" />
                    <span>{t('common.retry')}</span>
                  </button>
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Subtle footer caption only when custom camera device is selected */}
      <div className="flex h-[18px] w-full items-center justify-center text-center">
        {selectedCameraLabel && selectedCameraDeviceId !== DEFAULT_DEVICE_ID && !cameraError && (
          <p className="max-w-[230px] truncate text-[10.5px] leading-none text-zinc-500">
            {selectedCameraLabel}
          </p>
        )}
      </div>
    </div>
  );
}
