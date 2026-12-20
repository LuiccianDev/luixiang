import { useRef, useState, type KeyboardEvent } from 'react';
import { AlertCircle, ArrowUp, ChevronDown, Mic, Plus, Square, X } from 'lucide-react';
import type { AiAgentMode, AskAiModelProfile, RgbTuple } from '../../config/types';
import { formatMmSs } from '../../config/data';
import { rgbToHex } from '../../engine/color';
import { useI18n } from '../../i18n/I18nContext';

interface AskAiViewProps {
  mode: 'idle' | 'streaming' | 'answered';
  agentMode: AiAgentMode;
  modelProfile?: AskAiModelProfile;
  usedModel?: string | null;
  errorMessage?: string | null;
  isVaultError?: boolean;
  lastPrompt: string;
  answer: string;
  draft: string;
  copiedKey: string | null;
  paletteRgb?: RgbTuple[];
  voicePhase?: 'idle' | 'listening' | 'transcribing';
  voiceElapsedSec?: number;
  onFocusChange?: (focused: boolean) => void;
  onDraftChange: (val: string) => void;
  onSubmitPrompt: (prompt: string) => void;
  onStopStream: () => void;
  onClear: () => void;
  onCycleAgent: () => void;
  onStartVoiceInput: () => void;
  onCancelVoiceInput?: () => void;
  onOpenConnectionsSettings?: () => void;
  onCopy: (text: string, key: string, msg: string) => void;
  onClose: () => void;
}

function rgba(rgb: RgbTuple, alpha: number): string {
  return `rgba(${Math.round(rgb[0])}, ${Math.round(rgb[1])}, ${Math.round(rgb[2])}, ${alpha.toFixed(3)})`;
}

export function AskAiView({
  mode,
  agentMode,
  modelProfile = 'fast',
  usedModel = null,
  errorMessage = null,
  isVaultError = false,
  lastPrompt,
  answer,
  draft,
  copiedKey,
  paletteRgb,
  voicePhase = 'idle',
  voiceElapsedSec = 0,
  onFocusChange,
  onDraftChange,
  onSubmitPrompt,
  onStopStream,
  onClear,
  onCycleAgent,
  onStartVoiceInput,
  onCancelVoiceInput,
  onOpenConnectionsSettings,
  onCopy,
  onClose,
}: AskAiViewProps) {
  const { t } = useI18n();
  const [isFocused, setIsFocused] = useState(false);
  const aiChips = [t('ai.chip.1'), t('ai.chip.2'), t('ai.chip.3')];
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const isStreaming = mode === 'streaming';
  const isVoiceListening = voicePhase === 'listening';
  const isVoiceTranscribing = voicePhase === 'transcribing';
  const hasDraft = draft.trim().length > 0;
  const isComposing = mode === 'idle' && (isFocused || hasDraft || voicePhase !== 'idle');
  const copied = copiedKey === 'ai-copy';

  const primaryRgb: RgbTuple = paletteRgb?.[0] ?? [129, 140, 248];
  const midRgb: RgbTuple = paletteRgb?.[2] ?? paletteRgb?.[1] ?? [56, 189, 248];
  const warmRgb: RgbTuple = paletteRgb?.[4] ?? paletteRgb?.[3] ?? [232, 121, 249];
  const accentHex = rgbToHex(primaryRgb);

  const handleKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      if (isStreaming) {
        onStopStream();
      } else if (hasDraft) {
        onSubmitPrompt(draft.trim());
      }
    }
  };

  const handleQuickPlus = () => {
    if (voicePhase !== 'idle') {
      onCancelVoiceInput?.();
    }
    onClear();
    window.requestAnimationFrame(() => {
      textareaRef.current?.focus();
    });
  };

  const glassCircleBtn =
    'flex h-[25px] w-[25px] shrink-0 items-center justify-center rounded-full border border-white/[0.13] bg-black/38 shadow-[inset_0_1px_0_rgba(255,255,255,0.09)] backdrop-blur-md transition-all hover:border-white/[0.24] hover:bg-white/[0.15] active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60';

  const bodyTintAlpha = isStreaming ? 0.16 : isComposing ? 0.14 : 0.09;
  const horizonTintAlpha = isStreaming ? 0.22 : isComposing ? 0.18 : 0.12;

  return (
    <div
      data-testid="ask-ai-view"
      data-ai-mode={mode}
      data-composing={isComposing ? 'true' : 'false'}
      data-accent={accentHex}
      className="relative flex h-full w-full flex-col justify-between overflow-hidden px-5 pt-4 pb-3.5 transition-all duration-300"
      style={{
        backgroundImage: `radial-gradient(ellipse 92% 72% at 50% 106%, ${rgba(midRgb, horizonTintAlpha)} 0%, ${rgba(primaryRgb, bodyTintAlpha)} 44%, transparent 78%), radial-gradient(ellipse 70% 50% at 14% 0%, ${rgba(warmRgb, bodyTintAlpha * 0.55)} 0%, transparent 68%)`,
      }}
    >
      {/* Upper Composition / Response Field */}
      <div className="clean-scroll relative z-[1] flex flex-1 flex-col justify-between">
        {mode === 'idle' ? (
          <div className="flex flex-1 flex-col justify-between">
            <textarea
              ref={textareaRef}
              rows={2}
              aria-label={t('ai.inputAria')}
              value={draft}
              onFocus={() => {
                setIsFocused(true);
                onFocusChange?.(true);
              }}
              onBlur={() => {
                setIsFocused(false);
                onFocusChange?.(false);
              }}
              onChange={(e) => onDraftChange(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder={t('ai.placeholder')}
              className="w-full resize-none bg-transparent pt-0.5 text-[14px] leading-snug font-medium tracking-[-0.012em] outline-none placeholder:text-white/44"
              style={{
                color: 'var(--text-1)',
                caretColor: accentHex,
              }}
            />

            {/* Quiet unboxed prompt suggestions */}
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1 pb-2 text-[10.5px]">
              {aiChips.map((chip, idx) => (
                <span key={chip} className="inline-flex items-center gap-2">
                  <button
                    type="button"
                    onClick={() => onSubmitPrompt(chip)}
                    className="text-left text-white/48 transition-colors hover:text-white/95"
                  >
                    {chip}
                  </button>
                  {idx < aiChips.length - 1 && (
                    <span aria-hidden="true" className="text-white/22">
                      ·
                    </span>
                  )}
                </span>
              ))}
            </div>
          </div>
        ) : (
          <div className="flex flex-1 flex-col justify-between gap-2">
            <div>
              <div
                className="mb-1 flex items-center justify-between gap-2 text-[10.5px] font-medium"
                style={{ color: 'rgba(255,255,255,0.52)' }}
              >
                <span className="truncate">{lastPrompt}</span>
                <span className="font-mono-tech shrink-0 text-[9.5px] text-white/40">
                  {usedModel ?? (modelProfile === 'balanced' ? 'gemini-2.5-pro' : 'gemini-2.5-flash')}
                </span>
              </div>
              {errorMessage ? (
                <div
                  role="alert"
                  className="flex items-start gap-2 rounded-lg border border-white/10 bg-white/[0.04] px-2.5 py-2 text-[11.5px] leading-snug text-zinc-200"
                >
                  <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-300/65" />
                  <div className="min-w-0 flex-1">
                    <p>{errorMessage}</p>
                    {isVaultError && onOpenConnectionsSettings && (
                      <button
                        type="button"
                        onClick={onOpenConnectionsSettings}
                        className="mt-1 inline-block text-[10.5px] font-medium text-zinc-400 underline decoration-white/20 underline-offset-2 transition-colors hover:text-white"
                      >
                        {t('ai.openVaultLink')}
                      </button>
                    )}
                  </div>
                </div>
              ) : (
                <div
                  className="max-h-[96px] overflow-y-auto clean-scroll whitespace-pre-wrap text-[12px] leading-[1.52] font-normal"
                  style={{ color: 'var(--text-1)' }}
                >
                  {answer ||
                    (isStreaming
                      ? t('ai.streamingStatus', {
                          tier: modelProfile === 'balanced' ? 'Pro' : 'Flash',
                        })
                      : '')}
                  {isStreaming && <span className="stream-cursor" />}
                </div>
              )}
            </div>

            {mode === 'answered' && (
              <div className="flex items-center gap-2 pt-1 text-[10.5px] font-medium">
                {!errorMessage && answer && (
                  <>
                    <button
                      type="button"
                      onClick={() => onCopy(answer, 'ai-copy', t('ai.copiedToast'))}
                      className="transition-colors hover:text-white"
                      style={copied ? { color: '#34D399' } : { color: 'rgba(255,255,255,0.72)' }}
                    >
                      {copied ? t('common.copied') : t('common.copy')}
                    </button>
                    <span aria-hidden="true" className="text-white/22">
                      ·
                    </span>
                  </>
                )}
                <button
                  type="button"
                  onClick={() => onSubmitPrompt(lastPrompt)}
                  className="text-white/72 transition-colors hover:text-white"
                >
                  {t('common.retry')}
                </button>
                <span aria-hidden="true" className="text-white/22">
                  ·
                </span>
                <button
                  type="button"
                  onClick={onClear}
                  className="text-white/72 transition-colors hover:text-white"
                >
                  {t('ai.newPrompt')}
                </button>
              </div>
            )}
          </div>
        )}
      </div>

      {/* Bottom Floating Smoked-Glass Bar hovering cleanly over the WebGL Living Glow */}
      <div className="relative z-[1] flex shrink-0 items-center justify-between gap-1.5 pt-1.5">
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={handleQuickPlus}
            aria-label={t('ai.plusAria')}
            title={t('ai.plusTitle')}
            className={glassCircleBtn}
            style={{ color: 'rgba(255,255,255,0.88)' }}
          >
            <Plus className="h-[11px] w-[11px]" />
          </button>

          {isVoiceListening && (
            <div
              data-testid="ask-ai-voice-status"
              className="inline-flex h-[24px] items-center gap-1.5 rounded-full border border-white/12 bg-white/[0.06] px-2.5 text-[10px] font-medium text-zinc-200"
            >
              <span className="h-1.5 w-1.5 rounded-full bg-zinc-300/80" />
              <span>{t('ai.listening')}</span>
              <span className="font-mono-tech tabular-nums text-zinc-400">
                {formatMmSs(voiceElapsedSec)}
              </span>
              {onCancelVoiceInput && (
                <button
                  type="button"
                  onClick={onCancelVoiceInput}
                  aria-label={t('ai.cancelVoiceAria')}
                  title={t('ai.cancelVoiceTitle')}
                  className="ml-0.5 flex h-4 w-4 items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/12 hover:text-white"
                >
                  <X className="h-2.5 w-2.5" />
                </button>
              )}
            </div>
          )}

          {isVoiceTranscribing && (
            <div
              data-testid="ask-ai-voice-transcribing"
              className="inline-flex h-[24px] items-center gap-1.5 rounded-full border border-white/[0.12] bg-white/[0.07] px-2.5 text-[10px] font-medium text-zinc-200"
            >
              <svg
                className="h-2.5 w-2.5 animate-spin"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2.2"
                aria-hidden="true"
              >
                <path d="M21 12a9 9 0 1 1-6.219-8.56" />
              </svg>
              <span>{t('ai.transcribing')}</span>
            </div>
          )}
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={onCycleAgent}
            aria-label={t('ai.cycleModeAria', { mode: agentMode })}
            className="inline-flex h-[25px] items-center gap-1 rounded-full border border-white/[0.13] bg-black/38 px-2.5 text-[10.5px] font-medium whitespace-nowrap shadow-[inset_0_1px_0_rgba(255,255,255,0.09)] backdrop-blur-md transition-colors hover:border-white/[0.24] hover:bg-white/[0.15] focus-visible:outline-2 focus-visible:outline-white/60"
            style={{ color: 'rgba(255,255,255,0.92)' }}
          >
            <span>{agentMode}</span>
            <ChevronDown className="h-[10px] w-[10px] opacity-75" />
          </button>

          {isVoiceListening ? (
            <button
              type="button"
              data-testid="ask-ai-voice-stop"
              onClick={onStartVoiceInput}
              aria-label={t('ai.stopVoiceAria')}
              title={t('ai.stopVoiceTitle')}
              className="flex h-[25px] w-[25px] shrink-0 items-center justify-center rounded-full border border-white/30 bg-white text-black transition-transform hover:opacity-92 active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Square className="h-[8.5px] w-[8.5px] fill-current" />
            </button>
          ) : isStreaming || hasDraft ? (
            <button
              type="button"
              aria-label={isStreaming ? t('ai.stopStreamAria') : t('ai.sendPromptAria')}
              onClick={() => {
                if (isStreaming) onStopStream();
                else if (hasDraft) onSubmitPrompt(draft.trim());
              }}
              className="flex h-[25px] w-[25px] shrink-0 items-center justify-center rounded-full border border-white/30 bg-white text-black transition-transform hover:opacity-92 active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
              style={{
                boxShadow: `0 2px 10px ${rgba(primaryRgb, 0.32)}`,
              }}
            >
              {isStreaming ? (
                <Square className="h-[8.5px] w-[8.5px] fill-current" />
              ) : (
                <ArrowUp className="h-[11px] w-[11px]" />
              )}
            </button>
          ) : (
            <button
              type="button"
              disabled={isVoiceTranscribing}
              onClick={onStartVoiceInput}
              aria-label={t('ai.startVoiceAria')}
              title={t('ai.startVoiceTitle')}
              className={`${glassCircleBtn} ${isVoiceTranscribing ? 'opacity-50' : ''}`}
              style={{ color: 'rgba(255,255,255,0.90)' }}
            >
              <Mic className="h-[11px] w-[11px]" />
            </button>
          )}

          <button
            type="button"
            onClick={onClose}
            aria-label={t('ai.closeAria')}
            className={glassCircleBtn}
            style={{ color: 'rgba(255,255,255,0.86)' }}
          >
            <X className="h-[11px] w-[11px]" />
          </button>
        </div>
      </div>
    </div>
  );
}
