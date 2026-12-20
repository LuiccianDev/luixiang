import { useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import {
  Check,
  Headphones,
  Laptop,
  Mic,
  MicOff,
  RefreshCw,
  SlidersHorizontal,
} from 'lucide-react';
import type {
  AudioInputCategoryFilter,
  AudioInputDspConfig,
  MediaInputDeviceOption,
} from '../config/types';
import {
  DEFAULT_DEVICE_ID,
  filterAudioInputDevices,
  formatFormFactorLabel,
  summarizeAudioInputCounts,
} from '../engine/devices';
import { useI18n } from '../i18n/I18nContext';

interface AudioDeviceSelectorProps {
  devices: MediaInputDeviceOption[];
  selectedDeviceId: string;
  micActive: boolean;
  refreshing: boolean;
  dsp: AudioInputDspConfig;
  readMicRmsRef: MutableRefObject<() => number>;
  onSelectDevice: (deviceId: string) => void;
  onToggleMic: () => void;
  onRefreshDevices: () => void;
  onChangeDsp: (patch: Partial<AudioInputDspConfig>) => void;
}

export function AudioDeviceSelector({
  devices,
  selectedDeviceId,
  micActive,
  refreshing,
  dsp,
  readMicRmsRef,
  onSelectDevice,
  onToggleMic,
  onRefreshDevices,
  onChangeDsp,
}: AudioDeviceSelectorProps) {
  const { language, t } = useI18n();
  const [category, setCategory] = useState<AudioInputCategoryFilter>('all');
  const meterFillRef = useRef<HTMLDivElement | null>(null);
  const peakTextRef = useRef<HTMLSpanElement | null>(null);

  const filterTabs: Array<{ id: AudioInputCategoryFilter; label: string }> = [
    { id: 'all', label: t('settings.devicePicker.filter.all') },
    { id: 'integrated', label: t('settings.devicePicker.filter.integrated') },
    { id: 'external', label: t('settings.devicePicker.filter.external') },
  ];

  const counts = useMemo(() => summarizeAudioInputCounts(devices), [devices]);
  const visibleDevices = useMemo(
    () => filterAudioInputDevices(devices, category),
    [devices, category]
  );
  const selectedDevice = useMemo(
    () => devices.find((d) => d.deviceId === selectedDeviceId) ?? devices[0],
    [devices, selectedDeviceId]
  );

  // Zero-rerender 60fps GPU-accelerated live input level meter when mic is active
  useEffect(() => {
    const fill = meterFillRef.current;
    const peakEl = peakTextRef.current;
    if (!micActive) {
      if (fill) fill.style.transform = 'scaleX(0)';
      if (peakEl) peakEl.textContent = t('settings.devicePicker.standby');
      return;
    }

    let rafId = 0;
    let cancelled = false;
    let smoothLevel = 0;
    let lastLabelTs = 0;

    const step = (ts: number) => {
      if (cancelled) return;
      if (typeof document === 'undefined' || !document.hidden) {
        const raw = readMicRmsRef.current();
        smoothLevel += (raw - smoothLevel) * 0.28;
        const clamped = Math.max(0.03, Math.min(1, smoothLevel));
        if (fill) {
          fill.style.transform = `scaleX(${clamped.toFixed(3)})`;
        }
        if (peakEl && ts - lastLabelTs > 120) {
          lastLabelTs = ts;
          const pct = Math.round(clamped * 100);
          peakEl.textContent = `${pct}%`;
        }
      }
      if (!cancelled) {
        rafId = window.requestAnimationFrame(step);
      }
    };

    rafId = window.requestAnimationFrame(step);
    return () => {
      cancelled = true;
      window.cancelAnimationFrame(rafId);
    };
  }, [micActive, readMicRmsRef, t]);

  const countForTab = (id: AudioInputCategoryFilter): number => {
    if (id === 'integrated') return counts.integrated;
    if (id === 'external') return counts.external;
    return counts.total;
  };

  return (
    <div
      data-testid="advanced-audio-selector"
      className="flex flex-col gap-4 py-4.5"
    >
      <div className="flex flex-wrap items-center justify-between gap-2.5">
        <div
          role="tablist"
          aria-label={t('settings.devicePicker.filterAria')}
          className="inline-flex h-[30px] items-center gap-0.5 rounded-[9px] bg-white/[0.06] p-0.5"
        >
          {filterTabs.map((tab) => {
            const active = category === tab.id;
            const tabCount = countForTab(tab.id);
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={active}
                data-testid={`audio-filter-${tab.id}`}
                onClick={() => setCategory(tab.id)}
                className={`inline-flex h-full items-center gap-1.5 rounded-[7px] px-2.5 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                  active
                    ? 'bg-white font-semibold text-black'
                    : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                }`}
              >
                <span>{tab.label}</span>
                <span
                  className={`font-mono-tech tabular-nums text-[10px] ${
                    active ? 'text-black/65' : 'text-zinc-500'
                  }`}
                >
                  {tabCount}
                </span>
              </button>
            );
          })}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onToggleMic}
            data-testid="audio-selector-test-mic"
            className={`inline-flex h-[30px] items-center gap-1.5 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              micActive
                ? 'bg-rose-500/22 text-rose-200 hover:bg-rose-500/30'
                : 'border border-white/[0.11] bg-white/[0.04] text-zinc-200 hover:bg-white/[0.10] hover:text-white'
            }`}
          >
            {micActive ? (
              <MicOff className="h-3.5 w-3.5" />
            ) : (
              <Mic className="h-3.5 w-3.5" />
            )}
            <span>
              {micActive ? t('settings.devicePicker.testStop') : t('settings.devicePicker.testStart')}
            </span>
          </button>
        </div>
      </div>

      {/* Live Input Level Bar & Active Selection Summary */}
      <div className="flex flex-col gap-2 rounded-[11px] border border-white/[0.08] bg-white/[0.025] px-3.5 py-2.5">
        <div className="flex items-center justify-between gap-3 text-[11.5px]">
          <div className="flex min-w-0 items-center gap-2">
            <span className="truncate font-medium text-white">
              {selectedDevice?.label ?? t('device.formFactor.system')}
            </span>
            <span aria-hidden="true" className="text-zinc-600">
              ·
            </span>
            <span className="shrink-0 text-zinc-400">
              {formatFormFactorLabel(selectedDevice?.formFactor ?? 'system', language)}
            </span>
          </div>
          <span
            ref={peakTextRef}
            className="font-mono-tech tabular-nums shrink-0 text-[11px] text-zinc-400"
          >
            {micActive ? '0%' : t('settings.devicePicker.standby')}
          </span>
        </div>

        <div
          aria-label={t('settings.devicePicker.levelAria')}
          className="h-[5px] w-full overflow-hidden rounded-full bg-white/[0.08]"
        >
          <div
            ref={meterFillRef}
            className="h-full w-full origin-left rounded-full bg-gradient-to-r from-emerald-400 via-sky-400 to-amber-300 transition-opacity duration-200"
            style={{
              transform: 'scaleX(0)',
              opacity: micActive ? 1 : 0.25,
            }}
          />
        </div>
      </div>

      {/* Selectable Hardware Device List */}
      <div
        role="radiogroup"
        aria-label={t('settings.devicePicker.listAria')}
        className="flex flex-col divide-y divide-white/[0.06] overflow-hidden rounded-[11px] border border-white/[0.08] bg-white/[0.02]"
      >
        {visibleDevices.length === 0 ? (
          <div
            data-testid="audio-selector-empty"
            className="flex flex-col items-center justify-center gap-2 px-4 py-5 text-center"
          >
            <span className="text-[12px] font-medium text-zinc-300">
              {category === 'external'
                ? t('settings.devicePicker.emptyExternal')
                : t('settings.devicePicker.emptyIntegrated')}
            </span>
            <span className="max-w-[420px] text-[11px] text-zinc-500">
              {t('settings.devicePicker.emptyHint')}
            </span>
            <button
              type="button"
              disabled={refreshing}
              onClick={onRefreshDevices}
              className="mt-1 inline-flex h-[28px] items-center gap-1.5 rounded-[7px] border border-white/[0.12] bg-white/[0.06] px-3 text-[11px] font-medium text-white transition-colors hover:bg-white/[0.14] disabled:opacity-50"
            >
              <RefreshCw className={`h-3 w-3 ${refreshing ? 'animate-spin' : ''}`} />
              <span>
                {refreshing ? t('settings.audio.detecting') : t('settings.devicePicker.detectBtn')}
              </span>
            </button>
          </div>
        ) : (
          visibleDevices.map((dev) => {
            const isSelected = dev.deviceId === selectedDeviceId;
            const isSystem = dev.deviceId === DEFAULT_DEVICE_ID;
            const Icon = isSystem
              ? SlidersHorizontal
              : dev.formFactor === 'integrated'
                ? Laptop
                : Headphones;

            const subtitle = isSystem
              ? t('settings.devicePicker.subSystem')
              : dev.formFactor === 'integrated'
                ? t('settings.devicePicker.subIntegrated')
                : t('settings.devicePicker.subExternal');

            return (
              <button
                key={dev.deviceId}
                type="button"
                role="radio"
                aria-checked={isSelected}
                data-testid={`audio-device-option-${dev.deviceId}`}
                onClick={() => onSelectDevice(dev.deviceId)}
                className={`flex w-full items-center justify-between gap-3 px-3.5 py-2.5 text-left transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                  isSelected
                    ? 'bg-white/[0.08]'
                    : 'hover:bg-white/[0.04]'
                }`}
              >
                <div className="flex min-w-0 items-center gap-3">
                  <div
                    className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-[8px] border ${
                      isSelected
                        ? 'border-white/25 bg-white text-black'
                        : 'border-white/[0.08] bg-white/[0.03] text-zinc-400'
                    }`}
                  >
                    <Icon className="h-3.5 w-3.5" strokeWidth={2} />
                  </div>
                  <div className="flex min-w-0 flex-col gap-0.5">
                    <span className="truncate text-[12.5px] font-medium text-white">
                      {dev.label}
                    </span>
                    <span className="truncate text-[11px] text-zinc-400">
                      {subtitle}
                    </span>
                  </div>
                </div>

                <div className="flex shrink-0 items-center gap-2">
                  <span className="text-[10.5px] text-zinc-500">
                    {formatFormFactorLabel(dev.formFactor, language)}
                  </span>
                  <span
                    aria-hidden="true"
                    className={`flex h-4 w-4 items-center justify-center rounded-full border transition-colors ${
                      isSelected
                        ? 'border-white bg-white text-black'
                        : 'border-white/[0.18] bg-transparent'
                    }`}
                  >
                    {isSelected && <Check className="h-2.5 w-2.5 stroke-[3]" />}
                  </span>
                </div>
              </button>
            );
          })
        )}
      </div>

      {/* DSP Capture Controls (Noise Suppression, Echo Cancellation, Auto Gain) */}
      <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5">
        <span className="text-[11px] text-zinc-400">
          {t('settings.devicePicker.dspLabel')}
        </span>
        <div className="flex flex-wrap items-center gap-1.5">
          {(
            [
              { key: 'noiseSuppression', label: t('settings.devicePicker.dspNs') },
              { key: 'echoCancellation', label: t('settings.devicePicker.dspEc') },
              { key: 'autoGainControl', label: t('settings.devicePicker.dspAgc') },
            ] as const
          ).map((item) => {
            const active = dsp[item.key];
            return (
              <button
                key={item.key}
                type="button"
                aria-pressed={active}
                data-testid={`audio-dsp-${item.key}`}
                onClick={() => onChangeDsp({ [item.key]: !active })}
                className={`inline-flex h-[26px] items-center gap-1.5 rounded-[7px] border px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                  active
                    ? 'border-white/25 bg-white/[0.12] text-white'
                    : 'border-white/[0.08] bg-white/[0.02] text-zinc-500 hover:bg-white/[0.06] hover:text-zinc-300'
                }`}
              >
                {active && <Check className="h-2.5 w-2.5 stroke-[2.6]" />}
                <span>{item.label}</span>
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
