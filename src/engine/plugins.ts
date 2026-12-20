import type { FaceFrameAnalysis, FaceTrackingStatus } from '../config/types';

export function formatByteSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

/**
 * Pure geometric evaluation for the circular face-framing ring inside the vertical camera notch.
 * Coordinates are normalized in [0, 1] with the ring centered at (0.5, 0.5).
 */
export function evaluateFaceFrameAlignment(
  centroidX: number,
  centroidY: number,
  coverageRatio: number,
  maxAllowedOffset = 0.16
): FaceFrameAnalysis {
  if (coverageRatio < 0.035) {
    return {
      status: 'out_of_view',
      offsetNorm: 1,
      centroidX: 0.5,
      centroidY: 0.5,
      headline: 'Face Out of View',
      subtitle: 'Reposition your face within the frame.',
    };
  }

  const dx = centroidX - 0.5;
  const dy = centroidY - 0.5;
  const dist = Math.hypot(dx, dy);
  const offsetNorm = Math.min(1, dist / Math.max(0.01, maxAllowedOffset));
  const isCentered =
    dist <= maxAllowedOffset && coverageRatio >= 0.055 && coverageRatio <= 0.62;

  const status: FaceTrackingStatus = isCentered ? 'centered' : 'out_of_view';

  return {
    status,
    offsetNorm,
    centroidX,
    centroidY,
    headline: isCentered ? 'Face Centered' : 'Face Out of View',
    subtitle: isCentered
      ? 'Framing locked inside the guide ring.'
      : 'Reposition your face within the frame.',
  };
}
