import { memo } from 'react';
import { TelemetryModule } from '../../components/modules/Dev';
import { useTelemetry } from '../hooks/useTelemetry';

interface TelemetryPanelProps {
  active: boolean;
  nativeDesktop: boolean;
}

/**
 * Isolated leaf wrapper so 1Hz telemetry sampling never re-renders App.tsx
 * or sibling memoized layers (LivingGlowLayer, SideNotch, FloatingDockIsland).
 */
export const TelemetryPanel = memo(function TelemetryPanel({
  active,
  nativeDesktop,
}: TelemetryPanelProps) {
  const telemetry = useTelemetry(active);

  return (
    <TelemetryModule
      cpu={telemetry.cpu}
      cpuHist={telemetry.cpuHist}
      ramUsed={telemetry.ramUsed}
      ramTotalGb={telemetry.ramTotalGb}
      ramPercent={nativeDesktop ? telemetry.ramPercent : undefined}
      ramHist={telemetry.ramHist}
      gpu={nativeDesktop ? null : telemetry.gpu}
      netDown={nativeDesktop ? null : telemetry.netDown}
      netUp={nativeDesktop ? null : telemetry.netUp}
    />
  );
});
