interface PrismaticFoxLogoProps {
  size?: number;
  className?: string;
}

/**
 * Pure-white minimalist prismatic fox mascot mark for Luixiang Desktop Notch.
 * Constructed from 6 solid geometric facets separated by uniform negative-space prism cuts
 * that subtly form expressive eyes and a refined fox silhouette with zero background box.
 */
export function PrismaticFoxLogo({ size = 38, className = '' }: PrismaticFoxLogoProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 48 48"
      fill="none"
      aria-hidden="true"
      data-testid="luixiang-brand-logo"
      className={`shrink-0 text-white ${className}`.trim()}
    >
      {/* Left Ear Prism Facet */}
      <path
        d="M7.6 5.4 C7.1 4.6 7.9 4.2 8.7 4.7 L19.8 12.6 C20.5 13.1 20.4 13.8 19.7 14.3 L11.1 20.3 C10.4 20.8 9.7 20.5 9.4 19.7 C7.3 14.8 6.8 9.9 7.6 5.4 Z"
        fill="currentColor"
      />

      {/* Right Ear Prism Facet */}
      <path
        d="M40.4 5.4 C40.9 4.6 40.1 4.2 39.3 4.7 L28.2 12.6 C27.5 13.1 27.6 13.8 28.3 14.3 L36.9 20.3 C37.6 20.8 38.3 20.5 38.6 19.7 C40.7 14.8 41.2 9.9 40.4 5.4 Z"
        fill="currentColor"
      />

      {/* Center Forehead Crown Facet */}
      <path
        d="M24 13.6 L33.4 20.6 C34.1 21.1 34 21.9 33.2 22.3 L24.6 26.8 C24.2 27 23.8 27 23.4 26.8 L14.8 22.3 C14 21.9 13.9 21.1 14.6 20.6 Z"
        fill="currentColor"
      />

      {/* Left Cheek & Jaw Facet (carves sleek negative-space left eye) */}
      <path
        d="M9.6 22.7 C10.1 22.2 10.9 22.3 11.6 22.8 C14.1 25.1 17.5 27.1 21.3 28.6 C22 28.9 22.3 29.5 22.1 30.3 L19.4 38.4 C19.1 39.2 18.2 39.5 17.5 38.9 L7.1 30.2 C6.3 29.5 6.1 28.5 6.6 27.5 Z"
        fill="currentColor"
      />

      {/* Right Cheek & Jaw Facet (carves sleek negative-space right eye) */}
      <path
        d="M38.4 22.7 C37.9 22.2 37.1 22.3 36.4 22.8 C33.9 25.1 30.5 27.1 26.7 28.6 C26 28.9 25.7 29.5 25.9 30.3 L28.6 38.4 C28.9 39.2 29.8 39.5 30.5 38.9 L40.9 30.2 C41.7 29.5 41.9 28.5 41.4 27.5 Z"
        fill="currentColor"
      />

      {/* Center Snout / Chin Prism Anchor */}
      <path
        d="M24 33.8 L27.3 38.6 C27.6 39.1 27.6 39.6 27.2 40.1 L24.6 43.3 C24.3 43.7 23.7 43.7 23.4 43.3 L20.8 40.1 C20.4 39.6 20.4 39.1 20.7 38.6 Z"
        fill="currentColor"
      />
    </svg>
  );
}
