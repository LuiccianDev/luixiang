interface PrismaticFoxLogoProps {
  size?: number;
  className?: string;
}

/**
 * Official Luixiang brand mark rendered from the bundled app icon asset.
 * Keeps the exported component name for compatibility with SettingsPanel and AboutTab.
 */
export function PrismaticFoxLogo({ size = 38, className = '' }: PrismaticFoxLogoProps) {
  return (
    <img
      src="/assets/luixiang-icon.png"
      alt="Luixiang"
      width={size}
      height={size}
      aria-hidden="true"
      draggable={false}
      data-testid="luixiang-brand-logo"
      className={`shrink-0 rounded-[22%] object-cover select-none ${className}`.trim()}
    />
  );
}
