import type { ReactNode } from 'react';

export function SectionGroup({
  title,
  subtitle,
  action,
  noDivide = false,
  children,
}: {
  title: string;
  subtitle?: string;
  action?: ReactNode;
  noDivide?: boolean;
  children: ReactNode;
}) {
  return (
    <section className="flex flex-col gap-2.5">
      <div className="flex flex-wrap items-end justify-between gap-4 pb-1">
        <div className="flex min-w-0 flex-col gap-0.5">
          <h4 className="text-[14px] font-semibold tracking-[-0.012em] text-white">{title}</h4>
          {subtitle && (
            <p className="max-w-[62ch] text-[12px] leading-relaxed text-zinc-400">{subtitle}</p>
          )}
        </div>
        {action && <div className="shrink-0">{action}</div>}
      </div>
      <div className={noDivide ? 'flex flex-col gap-3' : 'divide-y divide-white/[0.06]'}>
        {children}
      </div>
    </section>
  );
}

export function SettingsCard({
  children,
  className = '',
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={`flex flex-col divide-y divide-white/[0.06] overflow-hidden rounded-xl border border-white/[0.09] bg-white/[0.02] ${className}`}
    >
      {children}
    </div>
  );
}

export function SettingRow({
  title,
  description,
  children,
  compact = false,
}: {
  title: string;
  description?: string;
  children: ReactNode;
  compact?: boolean;
}) {
  return (
    <div
      className={`flex flex-wrap items-center justify-between gap-x-8 gap-y-3 ${
        compact ? 'min-h-[56px] px-4 py-3.5' : 'min-h-[66px] py-4'
      }`}
    >
      <div className="flex min-w-[220px] flex-1 flex-col gap-1">
        <span className="text-[13px] font-medium tracking-[-0.008em] text-white">{title}</span>
        {description && (
          <span className="max-w-[58ch] text-[11.5px] leading-[1.55] text-zinc-400">
            {description}
          </span>
        )}
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  );
}

export function CompactSwitchRow({
  title,
  description,
  hint,
  checked,
  label,
  onToggle,
  padded = false,
  disabled = false,
}: {
  title: string;
  description?: string;
  hint?: string;
  checked: boolean;
  label?: string;
  onToggle: () => void;
  padded?: boolean;
  disabled?: boolean;
}) {
  return (
    <div
      className={`flex min-h-[44px] items-center justify-between gap-4 transition-opacity ${
        padded ? 'px-4 py-3' : 'py-2.5'
      } ${disabled ? 'opacity-50' : ''}`}
    >
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="text-[13px] font-medium tracking-[-0.006em] text-zinc-100">{title}</span>
        {description && (
          <span className="text-[11.5px] leading-snug text-zinc-400">{description}</span>
        )}
      </div>
      <div className="flex shrink-0 items-center gap-3">
        {hint && (
          <span className="text-[11px] whitespace-nowrap text-amber-400">{hint}</span>
        )}
        <ToggleSwitch
          checked={checked}
          label={label ?? title}
          disabled={disabled}
          onToggle={onToggle}
        />
      </div>
    </div>
  );
}

export function ToggleSwitch({
  checked,
  label,
  disabled = false,
  onToggle,
}: {
  checked: boolean;
  label: string;
  disabled?: boolean;
  onToggle: () => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={onToggle}
      className={`relative inline-flex h-[20px] w-[36px] shrink-0 items-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 disabled:cursor-not-allowed ${
        checked ? 'bg-white' : 'bg-white/[0.15] hover:bg-white/[0.22]'
      }`}
    >
      <span
        className={`h-[14px] w-[14px] rounded-full transition-transform duration-150 ${
          checked ? 'translate-x-[19px] bg-black' : 'translate-x-[3px] bg-zinc-300'
        }`}
      />
    </button>
  );
}

export function SegmentedControl<T extends string>({
  value,
  options,
  ariaLabel,
  onChange,
}: {
  value: T;
  options: Array<{ id: T; label: string; icon?: ReactNode }>;
  ariaLabel: string;
  onChange: (next: T) => void;
}) {
  return (
    <div
      role="group"
      aria-label={ariaLabel}
      className="inline-flex h-[30px] items-center gap-0.5 rounded-[9px] bg-white/[0.06] p-0.5"
    >
      {options.map((opt) => {
        const active = opt.id === value;
        return (
          <button
            key={opt.id}
            type="button"
            onClick={() => onChange(opt.id)}
            className={`inline-flex h-full items-center gap-1.5 rounded-[7px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              active
                ? 'bg-white font-semibold text-black'
                : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
            }`}
          >
            {opt.icon}
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export function SliderRow({
  label,
  description,
  valueText,
  min,
  max,
  value,
  onChange,
  compact = false,
}: {
  label: string;
  description?: string;
  valueText: string;
  min: number;
  max: number;
  value: number;
  onChange: (next: number) => void;
  compact?: boolean;
}) {
  return (
    <label
      className={`flex flex-wrap items-center justify-between gap-x-8 gap-y-3 ${
        compact ? 'min-h-[60px] px-4 py-3.5' : 'min-h-[66px] py-4'
      }`}
    >
      <div className="flex min-w-[210px] flex-1 flex-col gap-1">
        <span className="text-[13px] font-medium tracking-[-0.008em] text-white">{label}</span>
        {description && (
          <span className="max-w-[58ch] text-[11.5px] leading-[1.55] text-zinc-400">
            {description}
          </span>
        )}
      </div>
      <div className="flex shrink-0 items-center gap-4">
        <input
          type="range"
          aria-label={label}
          min={min}
          max={max}
          value={value}
          onChange={(e) => onChange(Number(e.target.value))}
          className="studio-range w-[164px]"
        />
        <span className="font-mono-tech tabular-nums w-12 text-right text-[12px] font-semibold text-white">
          {valueText}
        </span>
      </div>
    </label>
  );
}
