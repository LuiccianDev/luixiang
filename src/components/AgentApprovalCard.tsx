import { memo } from 'react';
import { AlertTriangle, Check, ShieldCheck, Smartphone, Terminal, X } from 'lucide-react';
import type { AgentPromptRequest } from '../engine/connections';
import { useI18n } from '../i18n/I18nContext';

interface AgentApprovalCardProps {
  prompt: AgentPromptRequest | null;
  onRespond: (
    decision: 'allow' | 'always_allow' | 'deny' | 'choice',
    choiceLabel?: string
  ) => void;
  onDismiss: () => void;
}

function formatCountdown(sec: number): string {
  const safe = Math.max(0, Math.floor(sec));
  const mins = Math.floor(safe / 60);
  const rem = safe % 60;
  return `${mins}:${rem.toString().padStart(2, '0')}`;
}

export const AgentApprovalCard = memo(function AgentApprovalCard({
  prompt,
  onRespond,
  onDismiss,
}: AgentApprovalCardProps) {
  const { t } = useI18n();
  if (!prompt) {
    return (
      <div
        data-testid="notch-agent-empty"
        className="flex h-full w-full items-center justify-between gap-3 px-5"
      >
        <div className="flex min-w-0 flex-col gap-0.5">
          <span className="text-[12.5px] font-semibold text-white">{t('agent.emptyTitle')}</span>
          <span className="text-[11px] text-zinc-400">
            {t('agent.emptyBody')}
          </span>
        </div>
        <button
          type="button"
          onClick={onDismiss}
          aria-label={t('agent.closeEmptyAria')}
          className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    );
  }

  const urgent = prompt.remainingSec <= 30;

  return (
    <div
      data-testid="notch-agent-approval-card"
      className="flex h-full w-full flex-col justify-between px-5 py-4"
    >
      {/* Top Row: Verified Client + Countdown + Lock/Close */}
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-0.5">
          <div className="flex items-center gap-1.5 text-[12px] font-semibold text-white">
            {prompt.isScriptRunner ? (
              <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-amber-400" />
            ) : (
              <ShieldCheck className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
            )}
            <span className="truncate">{prompt.clientName}</span>
            <span aria-hidden="true" className="text-zinc-600">
              ·
            </span>
            <span className="truncate font-normal text-zinc-400">{prompt.title}</span>
          </div>

          <div className="flex flex-wrap items-center gap-x-1.5 text-[10.5px] text-zinc-400">
            <span>{prompt.signerLabel}</span>
            {prompt.mirroredToAndroid && (
              <>
                <span aria-hidden="true" className="text-zinc-600">
                  ·
                </span>
                <span className="inline-flex items-center gap-1 text-zinc-300">
                  <Smartphone className="h-2.5 w-2.5 text-zinc-400" />
                  {t('agent.mirroredAndroid')}
                </span>
              </>
            )}
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <span
            data-testid="notch-agent-countdown"
            className={`font-mono-tech tabular-nums text-[11px] font-medium ${
              urgent ? 'text-amber-400' : 'text-zinc-300'
            }`}
            title={t('agent.countdownTitle')}
          >
            {formatCountdown(prompt.remainingSec)}
          </span>

          <button
            type="button"
            onClick={() => onRespond('deny')}
            aria-label={t('agent.denyAndCloseAria')}
            className="flex h-6 w-6 shrink-0 items-center justify-center rounded-md text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <X className="h-3 w-3" />
          </button>
        </div>
      </div>

      {/* Middle Row: Action Detail / Command Preview */}
      <div className="my-2 flex flex-col gap-1.5">
        <p className="line-clamp-2 text-[11.5px] leading-snug text-zinc-200">{prompt.detail}</p>
        {prompt.commandPreview && (
          <div className="flex items-center gap-2 rounded-[10px] border border-white/[0.08] bg-white/[0.045] px-2.5 py-1.5">
            <Terminal className="h-3 w-3 shrink-0 text-zinc-400" />
            <code className="font-mono-tech truncate text-[10.5px] text-zinc-100">
              {prompt.commandPreview}
            </code>
          </div>
        )}
      </div>

      {/* Bottom Row: Permission Actions OR Codex Multi-Choice Buttons */}
      {prompt.kind === 'choice' && prompt.choices && prompt.choices.length > 0 ? (
        <div
          data-testid="notch-agent-choice-group"
          className="grid grid-cols-3 gap-2"
        >
          {prompt.choices.map((option, idx) => (
            <button
              key={option}
              type="button"
              onClick={() => onRespond('choice', option)}
              className={`inline-flex h-[32px] items-center justify-center truncate rounded-[10px] px-2.5 text-[11px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                idx === 0
                  ? 'bg-white font-semibold text-black hover:bg-zinc-200'
                  : 'border border-white/[0.11] bg-white/[0.06] text-zinc-100 hover:bg-white/[0.13]'
              }`}
            >
              {option}
            </button>
          ))}
        </div>
      ) : (
        <div className="flex items-center justify-between gap-2">
          <button
            type="button"
            data-testid="notch-agent-deny-btn"
            onClick={() => onRespond('deny')}
            className="inline-flex h-[32px] shrink-0 items-center justify-center rounded-[10px] border border-red-400/25 bg-red-500/[0.10] px-3.5 text-[11.5px] font-medium whitespace-nowrap text-red-300 transition-colors hover:bg-red-500/[0.18] focus-visible:outline-2 focus-visible:outline-white/60"
          >
            {t('agent.deny')}
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              data-testid="notch-agent-always-btn"
              onClick={() => onRespond('always_allow')}
              className="inline-flex h-[32px] shrink-0 items-center justify-center rounded-[10px] border border-white/[0.11] bg-white/[0.06] px-3 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.13] focus-visible:outline-2 focus-visible:outline-white/60"
            >
              {t('agent.alwaysAllow')}
            </button>
            <button
              type="button"
              data-testid="notch-agent-allow-btn"
              onClick={() => onRespond('allow')}
              className="inline-flex h-[32px] shrink-0 items-center justify-center gap-1.5 rounded-[10px] bg-white px-4 text-[11.5px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Check className="h-3.5 w-3.5" strokeWidth={2.5} />
              {t('agent.allow')}
            </button>
          </div>
        </div>
      )}
    </div>
  );
});
