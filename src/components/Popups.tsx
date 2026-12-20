import { memo, useRef, type MutableRefObject } from 'react';
import {
  AlertCircle,
  Check,
  ChevronDown,
  Maximize2,
  Mic,
  MicOff,
  Minimize2,
  Square,
  Upload,
  X,
} from 'lucide-react';
import type {
  AudioSimMode,
  DictAgentMode,
  DictationSessionResult,
  LocalSpeechPreviewState,
  NotificationItem,
  TrackItem,
  ViewId,
} from '../config/types';
import { formatMmSs } from '../config/data';
import type { AgentPromptRequest } from '../engine/connections';
import { useI18n } from '../i18n/I18nContext';
import { AgentApprovalCard } from './AgentApprovalCard';
import { AudioBars, TrackThumb } from './Thumb';

interface NotchPopupsProps {
  view: ViewId;
  lastModule: ViewId;
  audioMode: AudioSimMode;
  micActive: boolean;
  dictMuted?: boolean;
  readMicRmsRef: MutableRefObject<() => number>;
  dictElapsedSec: number;
  dictAgentMode: DictAgentMode;
  dictationSource: 'microphone' | 'file';
  dictationFileName: string | null;
  dictationResult: DictationSessionResult | null;
  dictationError: string | null;
  localSpeechPreview?: LocalSpeechPreviewState;
  copiedKey: string | null;
  queue: NotificationItem[];
  track: TrackItem;
  lyricIdx: number;
  isPlaying: boolean;
  onSelectView: (v: ViewId) => void;
  onExpandDictCompact?: () => void;
  onStopDictation: () => void;
  onCancelDictation: () => void;
  onRetryDictation: () => void;
  onUploadDictationAudio: (file: File) => void;
  onUndoDictationPaste: () => void;
  onToggleDictMute: () => void;
  onCycleDictAgent: () => void;
  onCopy: (text: string, key: string | null, toastMsg: string) => void;
  onDismissNotif: (id: number) => void;
  onClearQueue: () => void;
  onCloseNotif?: () => void;
  onCloseQueue?: () => void;
  onDismissAgent?: () => void;
  onOpenNotifTarget?: (item: NotificationItem) => void;
  activeAgentPrompt?: AgentPromptRequest | null;
  onRespondAgentPrompt?: (
    decision: 'allow' | 'always_allow' | 'deny' | 'choice',
    choiceLabel?: string
  ) => void;
}

export const NotchPopups = memo(function NotchPopups({
  view,
  lastModule,
  audioMode,
  micActive,
  dictMuted = false,
  dictElapsedSec,
  dictAgentMode,
  dictationSource,
  dictationFileName,
  dictationResult,
  dictationError,
  localSpeechPreview,
  copiedKey,
  queue,
  track,
  lyricIdx,
  isPlaying,
  onSelectView,
  onExpandDictCompact,
  onStopDictation,
  onCancelDictation,
  onRetryDictation,
  onUploadDictationAudio,
  onUndoDictationPaste: _onUndoDictationPaste,
  onToggleDictMute,
  onCycleDictAgent,
  onCopy,
  onDismissNotif,
  onClearQueue,
  onCloseNotif,
  onCloseQueue,
  onDismissAgent,
  onOpenNotifTarget,
  activeAgentPrompt = null,
  onRespondAgentPrompt,
}: NotchPopupsProps) {
  const audioFileInputRef = useRef<HTMLInputElement | null>(null);
  const { t } = useI18n();
  const isSilent = dictMuted || (audioMode === 'silent' && !micActive);

  const hiddenAudioFileInput = (
    <input
      ref={audioFileInputRef}
      type="file"
      accept=".mp3,.wav,.webm,.m4a,.mp4,.ogg,.opus,.aac,.flac,audio/*"
      aria-label={t('dictation.uploadAria')}
      className="sr-only"
      onChange={(e) => {
        const file = e.target.files?.[0];
        if (file) {
          onUploadDictationAudio(file);
        }
        e.target.value = '';
      }}
    />
  );

  // =========================================================================
  // 1A. EXPANDED PUSH-TO-TALK VOICE DICTATION CARD
  // =========================================================================
  if (view === 'dict_listening') {
    return (
      <div
        data-testid="dictation-listening-card"
        className="flex h-full w-full flex-col justify-between px-4.5 pt-3.5 pb-3.5"
      >
        {hiddenAudioFileInput}

        {/* Top header with status & tabular recording timer */}
        <div className="flex items-center justify-between gap-2 text-[11px]">
          <span className="font-medium text-zinc-200">
            {isSilent
              ? t('dictation.status.paused')
              : micActive
                ? t('dictation.status.recording')
                : t('dictation.status.ready')}
          </span>
          <span
            data-testid="dictation-listening-timer"
            className="font-mono-tech tabular text-[11.5px] font-medium text-zinc-300"
          >
            {formatMmSs(dictElapsedSec)}
          </span>
        </div>

        {/* Center Live Text Preview & Minimal Guide (No vertical bar waveform) */}
        <div className="flex flex-1 flex-col items-center justify-center gap-2 px-3">
          {localSpeechPreview?.status === 'listening' ? (
            <div
              data-testid="dictation-local-preview"
              className="flex w-full max-w-[368px] flex-col items-center gap-1.5 text-center"
            >
              {localSpeechPreview.finalText || localSpeechPreview.interimText ? (
                <>
                  <p className="line-clamp-3 text-[14px] leading-[1.45] font-normal text-zinc-100">
                    <span>{localSpeechPreview.finalText}</span>
                    {localSpeechPreview.finalText && localSpeechPreview.interimText ? ' ' : ''}
                    {localSpeechPreview.interimText && (
                      <span className="text-zinc-400">{localSpeechPreview.interimText}</span>
                    )}
                  </p>
                  <span className="text-[10.5px] text-zinc-500">
                    {t('dictation.previewBadge')}
                  </span>
                </>
              ) : (
                <>
                  <p className="text-[13px] leading-snug text-zinc-300">
                    {t('dictation.speakPrompt')}
                  </p>
                  {dictationResult?.text && (
                    <p
                      className="line-clamp-2 max-w-full text-[11.5px] leading-snug text-zinc-400"
                      title={dictationResult.text}
                    >
                      <span className="text-zinc-500">{t('dictation.lastClean')}</span>
                      {dictationResult.text}
                    </p>
                  )}
                </>
              )}
            </div>
          ) : (
            <div
              data-testid="dictation-local-fallback"
              className="flex w-full max-w-[368px] flex-col items-center gap-2 text-center"
            >
              <p className="text-[12.5px] leading-snug text-zinc-400">
                {localSpeechPreview?.status === 'unsupported' || localSpeechPreview?.status === 'error'
                  ? t('dictation.fallbackUnavailable')
                  : t('dictation.fallbackSpeak')}
              </p>
              {dictationResult?.text && (
                <p
                  className="line-clamp-2 max-w-full text-[11.5px] leading-snug text-zinc-300/85"
                  title={dictationResult.text}
                >
                  <span className="text-zinc-500">{t('dictation.lastClean')}</span>
                  {dictationResult.text}
                </p>
              )}
            </div>
          )}
        </div>

        {/* Bottom control bar */}
        <div className="flex items-center justify-between gap-2 pt-1">
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={onCycleDictAgent}
              aria-label={t('dictation.cycleAgentAria', { mode: dictAgentMode })}
              className="inline-flex h-[26px] shrink-0 items-center gap-1 rounded-[8px] border border-white/[0.11] bg-white/[0.075] px-2.5 text-[10.5px] font-medium whitespace-nowrap backdrop-blur-md transition-colors hover:bg-white/[0.14] focus-visible:outline-2 focus-visible:outline-white/60"
              style={{ color: 'rgba(255,255,255,0.88)' }}
            >
              <span>{dictAgentMode}</span>
              <ChevronDown className="h-[10px] w-[10px] opacity-70" />
            </button>

            <button
              type="button"
              onClick={() => audioFileInputRef.current?.click()}
              aria-label={t('dictation.uploadBtnAria')}
              title={t('dictation.uploadBtnTitle')}
              className="inline-flex h-[26px] shrink-0 items-center gap-1 rounded-[8px] border border-white/[0.11] bg-white/[0.06] px-2.5 text-[10.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.14] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Upload className="h-[10.5px] w-[10.5px]" />
              <span>{t('dictation.uploadBtn')}</span>
            </button>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => onSelectView('dict_compact')}
              aria-label={t('dictation.compactAria')}
              title={t('dictation.compactTitle')}
              className="flex h-[26px] w-[26px] shrink-0 items-center justify-center rounded-[8px] border border-white/[0.10] bg-white/[0.07] text-zinc-200 transition-colors hover:bg-white/[0.14] focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Minimize2 className="h-[11px] w-[11px]" />
            </button>

            <button
              type="button"
              onClick={onToggleDictMute}
              aria-label={isSilent ? t('dictation.micResume') : t('dictation.micPause')}
              title={isSilent ? t('dictation.micResume') : t('dictation.micPause')}
              className={`flex h-[26px] w-[26px] shrink-0 items-center justify-center rounded-[8px] border transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                isSilent
                  ? 'border-white/[0.10] bg-white/[0.06] text-zinc-400 hover:bg-white/[0.14]'
                  : 'border-white/[0.20] bg-white/[0.13] text-white hover:bg-white/[0.21]'
              }`}
            >
              {isSilent ? <MicOff className="h-[11px] w-[11px]" /> : <Mic className="h-[11px] w-[11px]" />}
            </button>

            <button
              type="button"
              onClick={onCancelDictation}
              aria-label={t('dictation.cancelAria')}
              title={t('side.cancelTitle')}
              className="flex h-[26px] w-[26px] shrink-0 items-center justify-center rounded-[8px] border border-white/[0.10] bg-white/[0.075] text-zinc-200 transition-colors hover:bg-white/[0.15] focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <X className="h-[11px] w-[11px]" />
            </button>

            <button
              type="button"
              data-testid="dictation-stop-transcribe"
              onClick={onStopDictation}
              aria-label={t('dictation.stopAria')}
              className="inline-flex h-[26px] shrink-0 items-center gap-1 rounded-[8px] bg-white px-2.5 text-[10.5px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Check className="h-[11px] w-[11px]" strokeWidth={2.6} />
              <span>{t('common.done')}</span>
            </button>
          </div>
        </div>
      </div>
    );
  }

  // =========================================================================
  // 1B. COMPACT DICTATION RECORDING PILL (Mic · 00:01 · Expand · Cancel · Stop)
  // =========================================================================
  if (view === 'dict_compact') {
    return (
      <div
        data-testid="dictation-compact-pill"
        className="flex h-full w-full items-center justify-between gap-1.5 px-2.5"
      >
        <button
          type="button"
          onClick={onToggleDictMute}
          aria-label={isSilent ? t('dictation.micResume') : t('dictation.micMute')}
          title={isSilent ? t('dictation.micResume') : t('dictation.micMute')}
          className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full transition-colors hover:bg-white/[0.10] focus-visible:outline-2 focus-visible:outline-white/60"
          style={{ color: isSilent ? 'var(--text-3)' : 'rgba(255,255,255,0.88)' }}
        >
          {isSilent ? <MicOff className="h-3 w-3" /> : <Mic className="h-3 w-3" />}
        </button>

        <span
          data-testid="dictation-compact-timer"
          aria-label={t('dictation.timerAria', { time: formatMmSs(dictElapsedSec) })}
          className="font-mono-tech tabular flex-1 select-none text-center text-[12px] font-medium tracking-[0.04em]"
          style={{ color: isSilent ? 'var(--text-3)' : 'rgba(255,255,255,0.86)' }}
        >
          {formatMmSs(dictElapsedSec)}
        </span>

        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            onClick={() => (onExpandDictCompact ? onExpandDictCompact() : onSelectView('dict_listening'))}
            aria-label={t('dictation.expandAria')}
            title={t('dictation.expandAria')}
            className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.12] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <Maximize2 className="h-3 w-3" />
          </button>

          <button
            type="button"
            onClick={onCancelDictation}
            aria-label={t('dictation.cancelAria')}
            title={t('side.cancelTitle')}
            className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-300 transition-colors hover:bg-white/[0.12] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <X className="h-3 w-3" />
          </button>

          <button
            type="button"
            data-testid="dictation-compact-stop"
            onClick={onStopDictation}
            aria-label={t('dictation.compactStopAria')}
            title={t('dictation.compactStopTitle')}
            className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full border border-white/[0.12] bg-white/[0.12] backdrop-blur-md transition-all hover:bg-white/[0.22] active:scale-95 focus-visible:outline-2 focus-visible:outline-white/60"
            style={{ color: '#ffffff' }}
          >
            <Square className="h-[8.5px] w-[8.5px] fill-current rounded-[1.5px]" />
          </button>
        </div>
      </div>
    );
  }

  // =========================================================================
  // 1C. DICTATION AI CLEANUP (Sending 1 request to gemini-3.5-transcribe)
  // =========================================================================
  if (view === 'dict_cleanup') {
    return (
      <div
        data-testid="dictation-cleanup-card"
        className="flex h-full w-full items-center justify-between gap-3 px-4"
      >
        <div className="flex min-w-0 flex-1 items-center gap-2.5">
          <svg
            className="h-3.5 w-3.5 shrink-0 animate-spin"
            viewBox="0 0 24 24"
            fill="none"
            stroke="var(--accent-solid)"
            strokeWidth="1.9"
            strokeLinecap="round"
            aria-hidden="true"
          >
            <path d="M21 12a9 9 0 1 1-6.219-8.56" />
          </svg>
          <div className="min-w-0 flex-1">
            <div className="truncate text-[11.5px] font-medium text-white">
              {dictationSource === 'file' && dictationFileName
                ? t('dictation.transcribingFile', { file: dictationFileName })
                : t('dictation.cleaningSmart')}
            </div>
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          <span className="font-mono-tech text-[10px] whitespace-nowrap text-zinc-400">
            {dictAgentMode}
          </span>
          <button
            type="button"
            onClick={onCancelDictation}
            aria-label={t('dictation.cancelTranscriptionAria')}
            className="flex h-5 w-5 items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/10 hover:text-white"
          >
            <X className="h-3 w-3" />
          </button>
        </div>
      </div>
    );
  }

  // =========================================================================
  // 1D. DICTATION RESULT (CLIPBOARD + HISTORY + SMART PASTE) OR ERROR CARD
  // =========================================================================
  if (view === 'dict_pasted') {
    if (dictationError) {
      return (
        <div
          data-testid="dictation-error-card"
          className="flex h-full w-full items-center justify-between gap-3 px-4.5"
        >
          {hiddenAudioFileInput}
          <div className="flex min-w-0 flex-1 items-center gap-2.5">
            <AlertCircle className="h-4 w-4 shrink-0 text-rose-400" />
            <div className="min-w-0 flex-1">
              <div className="text-[11.5px] font-semibold leading-tight text-white">
                {t('dictation.errorHeadline')}
              </div>
              <div className="mt-0.5 truncate text-[10.5px] text-rose-200/85" title={dictationError}>
                {dictationError}
              </div>
            </div>
          </div>
          <div className="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              onClick={onRetryDictation}
              className="inline-flex h-[24px] items-center rounded-[7px] bg-white px-2.5 text-[10.5px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200"
            >
              {t('common.retry')}
            </button>
            <button
              type="button"
              onClick={() => audioFileInputRef.current?.click()}
              className="inline-flex h-[24px] items-center rounded-[7px] border border-white/[0.12] bg-white/[0.08] px-2 text-[10.5px] font-medium whitespace-nowrap text-white transition-colors hover:bg-white/[0.15]"
            >
              {t('dictation.audioBtn')}
            </button>
            <button
              type="button"
              onClick={() => onSelectView(lastModule)}
              aria-label={t('dictation.closeErrorAria')}
              className="flex h-6 w-6 items-center justify-center rounded-full text-zinc-400 transition-colors hover:bg-white/10 hover:text-white"
            >
              <X className="h-3 w-3" />
            </button>
          </div>
        </div>
      );
    }

    const transcriptText = dictationResult?.text ?? '';
    const delivery = dictationResult?.delivery;
    const headline = delivery?.insertedIntoField
      ? t('dictation.headline.inserted')
      : delivery?.copiedToClipboard
        ? t('dictation.headline.copied')
        : t('dictation.headline.saved');
    const compactMeta = dictationResult
      ? `${dictationResult.wordCount}w`
      : '';

    return (
      <div
        data-testid="dictation-ready-card"
        onClick={() => onSelectView(lastModule)}
        className="flex h-full w-full cursor-pointer items-center justify-center gap-2 px-4"
      >
        <Check className="h-3.5 w-3.5 shrink-0 text-white/85" />
        <span className="truncate text-[11.5px] font-semibold leading-none text-white">
          {headline}
        </span>
        {compactMeta && (
          <span className="font-mono-tech shrink-0 text-[10px] font-normal leading-none text-zinc-400">
            · {compactMeta}
          </span>
        )}
        <span data-testid="dictation-final-text" className="sr-only">
          {transcriptText || t('dictation.readyFallback')}
        </span>
      </div>
    );
  }

  // =========================================================================
  // 2. NOTIFICATION & QUEUE POPUPS (Real alerts from MCP / system queue)
  // =========================================================================
  if (view === 'notif') {
    const latestNotif = queue[0] ?? null;
    const copied = latestNotif ? copiedKey === `notif-${latestNotif.id}` : false;
    return (
      <div className="flex h-full w-full items-center justify-between gap-3 px-5">
        <button
          type="button"
          onClick={() => onSelectView('queue')}
          className="flex min-w-0 flex-1 items-center gap-2.5 text-left"
          aria-label={t('notif.openQueueAria')}
        >
          <span
            className="h-1.5 w-1.5 shrink-0 rounded-full"
            style={{ background: latestNotif?.dot ?? 'var(--accent-alert)' }}
          />
          <div className="min-w-0 flex-1">
            <div className="truncate text-[12px] font-semibold leading-tight" style={{ color: 'var(--text-1)' }}>
              {latestNotif?.title ?? t('notif.emptyTitle')}
            </div>
            <div className="mt-0.5 truncate text-[10.5px]" style={{ color: 'var(--text-2)' }}>
              {latestNotif?.body ?? t('notif.emptyBody')}
            </div>
          </div>
        </button>

        <div className="notch-hover-swap relative flex h-6 min-w-[70px] shrink-0 items-center justify-end">
          <div className="at-rest">
            <span className="tabular px-1.5 py-0.5 text-[11px]" style={{ color: 'var(--text-2)' }}>
              {queue.length > 1 ? `+${queue.length - 1}` : `${queue.length}`}
            </span>
          </div>
          <div className="on-hover absolute right-0 flex items-center gap-1">
            {latestNotif?.openTarget && onOpenNotifTarget && (
              <button
                type="button"
                onClick={() => onOpenNotifTarget(latestNotif)}
                className="rounded-full px-2 py-0.5 text-[10px] font-medium whitespace-nowrap"
                style={{ background: 'var(--pill-bg)', color: 'var(--text-1)' }}
              >
                {t('common.open')}
              </button>
            )}
            {latestNotif?.copy && (
              <button
                type="button"
                onClick={() =>
                  onCopy(latestNotif.copy ?? latestNotif.body, `notif-${latestNotif.id}`, t('notif.copiedToast'))
                }
                className="rounded-full px-2 py-0.5 text-[10px] font-medium whitespace-nowrap"
                style={
                  copied
                    ? { background: 'rgba(52,211,153,0.18)', color: '#34D399' }
                    : { background: 'var(--pill-bg)', color: 'var(--text-1)' }
                }
              >
                {copied ? t('common.copied') : t('common.copy')}
              </button>
            )}
            <button
              type="button"
              onClick={() => (onCloseNotif ? onCloseNotif() : onSelectView(lastModule))}
              aria-label={t('notif.closeAria')}
              className="flex h-5 w-5 items-center justify-center rounded-full transition-colors hover:bg-white/10"
              style={{ color: 'var(--text-2)' }}
            >
              <X className="h-[11px] w-[11px]" />
            </button>
          </div>
        </div>
      </div>
    );
  }

  if (view === 'queue') {
    return (
      <div className="flex h-full w-full flex-col px-4 py-3.5">
        <div className="flex items-center justify-between px-2 pb-1.5">
          <span className="tabular text-[11px] font-semibold" style={{ color: 'var(--text-2)' }}>
            {t('notif.queueTitle', { count: queue.length })}
          </span>
          <div className="flex items-center gap-1.5">
            {queue.length > 0 && (
              <button
                type="button"
                onClick={onClearQueue}
                className="rounded-full px-2 py-0.5 text-[10px] transition-colors hover:bg-white/10"
                style={{ color: 'var(--text-2)' }}
              >
                {t('notif.clearAll')}
              </button>
            )}
            <button
              type="button"
              onClick={() => (onCloseQueue ? onCloseQueue() : onSelectView(lastModule))}
              aria-label={t('notif.closeQueueAria')}
              className="flex h-5 w-5 items-center justify-center rounded-full transition-colors hover:bg-white/10"
              style={{ color: 'var(--text-2)' }}
            >
              <X className="h-3 w-3" />
            </button>
          </div>
        </div>

        <div className="clean-scroll flex flex-1 flex-col gap-0.5">
          {queue.length === 0 ? (
            <div className="m-auto text-center text-[11.5px]" style={{ color: 'var(--text-3)' }}>
              {t('notif.queueEmpty')}
            </div>
          ) : (
            queue.map((q) => {
              const copied = copiedKey === `q-${q.id}`;
              return (
                <div
                  key={q.id}
                  className="row-hover-item flex items-center justify-between gap-2.5 rounded-lg px-2 py-1.5 transition-colors hover:bg-white/[0.05]"
                >
                  <div className="flex min-w-0 flex-1 items-center gap-2.5">
                    <span
                      className="h-1.5 w-1.5 shrink-0 rounded-full"
                      style={{ background: q.dot }}
                    />
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-[11.5px] font-semibold" style={{ color: 'var(--text-1)' }}>
                        {q.title}
                      </div>
                      <div className="truncate text-[10.5px]" style={{ color: 'var(--text-2)' }}>
                        {q.body}
                      </div>
                    </div>
                  </div>
                  <div className="relative flex min-w-[74px] items-center justify-end">
                    <span className="row-meta tabular text-[10px]" style={{ color: 'var(--text-3)' }}>
                      {q.time}
                    </span>
                    <div className="row-actions absolute right-0 flex items-center gap-1">
                      {q.openTarget && onOpenNotifTarget && (
                        <button
                          type="button"
                          onClick={() => onOpenNotifTarget(q)}
                          className="rounded-full px-2 py-0.5 text-[10px] font-medium whitespace-nowrap"
                          style={{ background: 'var(--pill-bg)', color: 'var(--text-1)' }}
                        >
                          {t('common.open')}
                        </button>
                      )}
                      {q.copy && (
                        <button
                          type="button"
                          onClick={() => onCopy(q.copy!, `q-${q.id}`, t('notif.copiedItemToast', { title: q.title }))}
                          className="rounded-full px-2 py-0.5 text-[10px] font-medium whitespace-nowrap"
                          style={
                            copied
                              ? { background: 'rgba(52,211,153,0.18)', color: '#34D399' }
                              : { background: 'var(--pill-bg)', color: 'var(--text-1)' }
                          }
                        >
                          {copied ? t('common.copied') : t('common.copy')}
                        </button>
                      )}
                      <button
                        type="button"
                        onClick={() => onDismissNotif(q.id)}
                        aria-label={t('notif.dismissAria', { title: q.title })}
                        className="flex h-5 w-5 items-center justify-center rounded-full hover:bg-white/10"
                        style={{ color: 'var(--text-2)' }}
                      >
                        <X className="h-[11px] w-[11px]" />
                      </button>
                    </div>
                  </div>
                </div>
              );
            })
          )}
        </div>
      </div>
    );
  }

  // =========================================================================
  // 3. AGENT APPROVAL POPUP (120s MCP & Android Mirror)
  // =========================================================================
  if (view === 'agents') {
    return (
      <AgentApprovalCard
        prompt={activeAgentPrompt}
        onRespond={(decision, choiceLabel) => {
          onRespondAgentPrompt?.(decision, choiceLabel);
        }}
        onDismiss={() => (onDismissAgent ? onDismissAgent() : onSelectView(lastModule))}
      />
    );
  }

  // =========================================================================
  // 5. COLLAPSED LYRICS PILL (Clean Smoked Glass over Bottom Living Glow)
  // =========================================================================
  const clampedLyricIdx =
    track.lyrics.length > 0 ? Math.max(0, Math.min(track.lyrics.length - 1, lyricIdx)) : 0;
  return (
    <div
      data-testid="lyrics-pill-surface"
      className="flex h-full w-full items-center justify-between gap-2.5 px-3.5"
    >
      <TrackThumb track={track} size={22} />
      <div
        className="flex-1 truncate text-center text-[11.5px] font-medium tracking-[-0.01em]"
        style={{ color: 'var(--text-1)' }}
      >
        {track.lyrics[clampedLyricIdx] ?? track.lyrics[0] ?? track.title}
      </div>
      <div className="flex h-5 w-5 shrink-0 items-center justify-end">
        <AudioBars paused={!isPlaying} />
      </div>
    </div>
  );
});
