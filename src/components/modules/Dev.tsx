import { Cpu, MemoryStick } from 'lucide-react';
import { useI18n } from '../../i18n/I18nContext';

/* ---------------------------------------------------------------------------
   TELEMETRY MODULE (Decluttered Live Hardware Telemetry: CPU + RAM + GPU/Net)
   --------------------------------------------------------------------------- */
interface TelemetryModuleProps {
  cpu: number;
  cpuHist: number[];
  ramUsed: number;
  ramTotalGb: number;
  ramPercent?: number;
  ramHist: number[];
  gpu?: number | null;
  netDown?: number | null;
  netUp?: number | null;
}

function SparklineSvg({
  id,
  values,
  color,
  maxVal = 100,
  width = 196,
  height = 28,
}: {
  id: string;
  values: number[];
  color: string;
  maxVal?: number;
  width?: number;
  height?: number;
}) {
  const step = width / Math.max(1, values.length - 1);
  const coords = values.map((v, i) => ({
    x: Number((i * step).toFixed(1)),
    y: Number(
      (height - 3 - (Math.min(maxVal, Math.max(0, v)) / maxVal) * (height - 6)).toFixed(1)
    ),
  }));
  const linePath = `M ${coords.map((c) => `${c.x},${c.y}`).join(' L ')}`;
  const areaPath = `${linePath} L ${width},${height} L 0,${height} Z`;

  return (
    <svg
      width="100%"
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      fill="none"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={`spark-${id}`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor={color} stopOpacity="0.26" />
          <stop offset="100%" stopColor={color} stopOpacity="0.0" />
        </linearGradient>
      </defs>
      <path d={areaPath} fill={`url(#spark-${id})`} />
      <path
        d={linePath}
        stroke={color}
        strokeWidth="1.75"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function TelemetryModule({
  cpu,
  cpuHist,
  ramUsed,
  ramTotalGb,
  ramPercent,
  ramHist,
  gpu = null,
  netDown = null,
  netUp = null,
}: TelemetryModuleProps) {
  const { t } = useI18n();
  const ramPct =
    typeof ramPercent === 'number' && Number.isFinite(ramPercent)
      ? Math.max(0, Math.min(100, Math.round(ramPercent)))
      : ramTotalGb > 0
        ? Math.max(0, Math.min(100, Math.round((ramUsed / ramTotalGb) * 100)))
        : 0;
  const ramTotalLabel = ramTotalGb > 0 ? `${Number(ramTotalGb.toFixed(1))} GB` : '— GB';
  const cpuAccent = cpu >= 85 ? '#F43F5E' : cpu >= 75 ? '#F59E0B' : '#818CF8';
  const cpuStatusLabel =
    cpu >= 85
      ? t('system.loadHigh')
      : cpu >= 75
        ? t('system.loadMedium')
        : t('system.loadLive');
  const hasGpu = typeof gpu === 'number' && Number.isFinite(gpu);
  const hasNet =
    typeof netDown === 'number' &&
    Number.isFinite(netDown) &&
    typeof netUp === 'number' &&
    Number.isFinite(netUp);

  return (
    <div className="flex h-full w-full flex-col justify-between gap-2 py-0.5">
      {/* Spacious Symmetrical Dual Gauges + Rolling Sparklines */}
      <div className="grid flex-1 grid-cols-2 gap-6">
        {/* CPU Panel */}
        <div className="flex flex-col justify-between">
          <div className="flex items-center gap-3.5">
            <div className="relative flex h-[46px] w-[46px] shrink-0 items-center justify-center">
              <svg width="46" height="46" viewBox="0 0 48 48" className="-rotate-90" aria-hidden="true">
                <circle cx="24" cy="24" r="19.5" stroke="rgba(255,255,255,0.09)" strokeWidth="4" fill="none" />
                <circle
                  cx="24"
                  cy="24"
                  r="19.5"
                  stroke={cpuAccent}
                  strokeWidth="4"
                  fill="none"
                  strokeLinecap="round"
                  strokeDasharray={122.5}
                  strokeDashoffset={122.5 * (1 - Math.min(100, cpu) / 100)}
                  style={{ transition: 'stroke-dashoffset 0.35s ease' }}
                />
              </svg>
              <Cpu className="absolute h-3.5 w-3.5 text-indigo-300" />
            </div>

            <div className="min-w-0">
              <div className="text-[10.5px] font-medium text-indigo-300/90">CPU</div>
              <div
                className="tabular text-[23px] leading-none font-bold tracking-tight"
                style={{ color: cpu >= 85 ? '#F43F5E' : cpu >= 75 ? '#F59E0B' : '#FFFFFF' }}
              >
                {cpu}
                <span className="ml-0.5 text-[11px] font-medium text-zinc-400">%</span>
              </div>
              <div className="tabular mt-1 text-[10px] text-zinc-400">{cpuStatusLabel}</div>
            </div>
          </div>

          <div className="mt-1">
            <SparklineSvg
              id="cpu-live"
              values={cpuHist}
              color={cpuAccent}
              maxVal={100}
            />
          </div>
        </div>

        {/* RAM Panel (Symmetrical Ring-Left Orientation) */}
        <div className="flex flex-col justify-between border-l border-white/[0.08] pl-6">
          <div className="flex items-center gap-3.5">
            <div className="relative flex h-[46px] w-[46px] shrink-0 items-center justify-center">
              <svg width="46" height="46" viewBox="0 0 48 48" className="-rotate-90" aria-hidden="true">
                <circle cx="24" cy="24" r="19.5" stroke="rgba(255,255,255,0.09)" strokeWidth="4" fill="none" />
                <circle
                  cx="24"
                  cy="24"
                  r="19.5"
                  stroke="#34D399"
                  strokeWidth="4"
                  fill="none"
                  strokeLinecap="round"
                  strokeDasharray={122.5}
                  strokeDashoffset={122.5 * (1 - Math.min(100, ramPct) / 100)}
                  style={{ transition: 'stroke-dashoffset 0.35s ease' }}
                />
              </svg>
              <MemoryStick className="absolute h-3.5 w-3.5 text-emerald-300" />
            </div>

            <div className="min-w-0">
              <div className="text-[10.5px] font-medium text-emerald-300/90">RAM</div>
              <div className="tabular text-[23px] leading-none font-bold tracking-tight text-white">
                {ramPct}
                <span className="ml-0.5 text-[11px] font-medium text-zinc-400">%</span>
              </div>
              <div className="tabular mt-1 text-[10px] text-zinc-400">
                {ramUsed.toFixed(1)} / {ramTotalLabel}
              </div>
            </div>
          </div>

          <div className="mt-1">
            <SparklineSvg
              id="ram-live"
              values={ramHist}
              color="#34D399"
              maxVal={100}
            />
          </div>
        </div>
      </div>

      {/* Footer Strip: render only metrics actually provided by the active runtime */}
      {(hasGpu || hasNet) && (
        <div className="tabular flex shrink-0 items-center justify-between border-t border-white/[0.07] pt-2 text-[10.5px] text-zinc-400">
          <div className="flex items-center gap-3.5">
            {hasGpu && (
              <span>
                GPU <strong className="font-semibold text-zinc-200">{gpu}%</strong>
              </span>
            )}
            {hasGpu && hasNet && (
              <span aria-hidden="true" className="text-white/15">
                |
              </span>
            )}
            {hasNet && (
              <span>
                {t('system.net')}{' '}
                <strong className="font-semibold text-emerald-300">↓ {netDown.toFixed(1)}</strong> /{' '}
                <strong className="font-semibold text-indigo-300">↑ {netUp.toFixed(1)}</strong> MB/s
              </span>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
