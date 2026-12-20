import { useEffect, useState } from 'react';
import { isNativeDesktop, nativeGetTelemetry } from '../../engine/nativeIpc';

export interface TelemetrySnapshot {
  cpu: number;
  cpuHist: number[];
  ramUsed: number;
  ramTotalGb: number;
  ramPercent: number | undefined;
  ramHist: number[];
  gpu: number;
  netDown: number;
  netUp: number;
}

const INITIAL_TELEMETRY: TelemetrySnapshot = {
  cpu: 24,
  cpuHist: [18, 22, 20, 26, 24, 21, 28, 25, 23, 27, 24, 22, 26, 25, 23, 24, 22, 24],
  ramUsed: 11.4,
  ramTotalGb: 32,
  ramPercent: undefined,
  ramHist: [34, 34, 35, 35, 35, 36, 36, 35, 36, 36, 36, 35, 36, 36, 36, 36, 36, 36],
  gpu: 12,
  netDown: 4.2,
  netUp: 0.6,
};

export function useTelemetry(active: boolean): TelemetrySnapshot {
  const [state, setState] = useState<TelemetrySnapshot>(INITIAL_TELEMETRY);

  useEffect(() => {
    if (!active) return;

    if (isNativeDesktop()) {
      let cancelled = false;
      const sample = () => {
        if (typeof document !== 'undefined' && document.hidden) return;
        void nativeGetTelemetry().then((res) => {
          if (cancelled || !res.ok) return;
          setState((prev) => ({
            ...prev,
            cpu: res.data.cpuPercent,
            cpuHist: [...prev.cpuHist.slice(1), res.data.cpuPercent],
            ramUsed: res.data.ramUsedGb,
            ramTotalGb: res.data.ramTotalGb > 0 ? res.data.ramTotalGb : prev.ramTotalGb,
            ramPercent: res.data.ramPercent,
            ramHist: [...prev.ramHist.slice(1), res.data.ramPercent],
          }));
        });
      };
      sample();
      const id = window.setInterval(sample, 1000);
      return () => {
        cancelled = true;
        window.clearInterval(id);
      };
    }

    const id = window.setInterval(() => {
      if (typeof document !== 'undefined' && document.hidden) return;
      setState((prev) => {
        const nextCpu = Math.max(
          12,
          Math.min(42, Math.round(prev.cpu + (24 - prev.cpu) * 0.25 + (Math.random() - 0.5) * 6))
        );
        const nextGpu = Math.max(
          6,
          Math.min(26, Math.round(prev.gpu + (12 - prev.gpu) * 0.25 + (Math.random() - 0.5) * 5))
        );
        const nextRamUsed = Number(
          Math.max(10.6, Math.min(13.2, prev.ramUsed + (Math.random() - 0.5) * 0.15)).toFixed(1)
        );
        const nextNetDown = Number(
          Math.max(0.4, Math.min(9.2, prev.netDown + (Math.random() - 0.48) * 1.3)).toFixed(1)
        );
        return {
          ...prev,
          cpu: nextCpu,
          cpuHist: [...prev.cpuHist.slice(1), nextCpu],
          gpu: nextGpu,
          ramUsed: nextRamUsed,
          netDown: nextNetDown,
        };
      });
    }, 950);
    return () => window.clearInterval(id);
  }, [active]);

  return state;
}
