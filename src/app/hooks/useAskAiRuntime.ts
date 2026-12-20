import { useCallback, useEffect, useRef, useState, type MutableRefObject } from 'react';
import type { AiAgentMode, AskAiModelProfile, NotchEyeGestureId } from '../../config/types';
import { nativeAiAsk } from '../../engine/nativeIpc';
import { formatLocalizedNativeError, translate, type AppLanguage } from '../../i18n';

export interface UseAskAiRuntimeOptions {
  nativeDesktop: boolean;
  askAiProfile: AskAiModelProfile;
  languageRef: MutableRefObject<AppLanguage>;
  showToast: (msg: string) => void;
  triggerEyeContextReaction: (gesture: NotchEyeGestureId) => void;
  onTypingSignal: () => void;
  onPulseSignal: () => void;
}

export function useAskAiRuntime({
  nativeDesktop,
  askAiProfile,
  languageRef,
  showToast,
  triggerEyeContextReaction,
  onTypingSignal,
  onPulseSignal,
}: UseAskAiRuntimeOptions) {
  const [aiMode, setAiMode] = useState<'idle' | 'streaming' | 'answered'>('idle');
  const [aiAgentMode, setAiAgentMode] = useState<AiAgentMode>('Agent');
  const [aiLastPrompt, setAiLastPrompt] = useState('');
  const [aiAnswer, setAiAnswer] = useState('');
  const [aiUsedModel, setAiUsedModel] = useState<string | null>(null);
  const [aiErrorMsg, setAiErrorMsg] = useState<string | null>(null);
  const [aiErrorIsVault, setAiErrorIsVault] = useState(false);
  const [aiDraft, setAiDraft] = useState('');
  const [aiInputFocused, setAiInputFocused] = useState(false);

  const aiTimerRef = useRef<number | null>(null);
  const aiRequestSeqRef = useRef(0);

  useEffect(() => {
    return () => {
      if (aiTimerRef.current) window.clearInterval(aiTimerRef.current);
    };
  }, []);

  const stopAiStream = useCallback(() => {
    aiRequestSeqRef.current += 1;
    if (aiTimerRef.current) {
      window.clearInterval(aiTimerRef.current);
      aiTimerRef.current = null;
    }
    setAiMode((m) => (m === 'streaming' ? 'idle' : m));
  }, []);

  const submitAiPrompt = useCallback(
    (promptText: string) => {
      const cleanPrompt = promptText.trim();
      if (!cleanPrompt) return;
      stopAiStream();
      const requestSeq = ++aiRequestSeqRef.current;
      setAiLastPrompt(cleanPrompt);
      setAiDraft('');
      setAiAnswer('');
      setAiUsedModel(null);
      setAiErrorMsg(null);
      setAiErrorIsVault(false);
      setAiMode('streaming');

      if (!nativeDesktop) {
        setAiErrorIsVault(false);
        setAiErrorMsg(translate(languageRef.current, 'ai.desktopRequiredError'));
        setAiMode('answered');
        return;
      }

      void nativeAiAsk({
        prompt: cleanPrompt,
        agentMode: aiAgentMode,
        profile: askAiProfile,
      }).then((res) => {
        if (requestSeq !== aiRequestSeqRef.current) return;
        if (res.ok) {
          setAiAnswer(res.data.answer);
          setAiUsedModel(res.data.model);
          setAiErrorMsg(null);
          setAiErrorIsVault(false);
          setAiMode('answered');
          triggerEyeContextReaction('starry');
        } else {
          const isVaultMissing = res.error.code === 'VAULT_NOT_FOUND';
          const msg = isVaultMissing
            ? translate(languageRef.current, 'ai.vaultMissingError')
            : formatLocalizedNativeError(
                languageRef.current,
                res.error.code,
                res.error.message,
                'ai.genericError'
              );
          setAiErrorIsVault(isVaultMissing);
          setAiErrorMsg(msg);
          setAiMode('answered');
          showToast(msg);
        }
      });
    },
    [
      aiAgentMode,
      askAiProfile,
      languageRef,
      nativeDesktop,
      showToast,
      stopAiStream,
      triggerEyeContextReaction,
    ]
  );

  const handleDraftChange = useCallback(
    (val: string) => {
      setAiDraft(val);
      onTypingSignal();
    },
    [onTypingSignal]
  );

  const handleSubmitPrompt = useCallback(
    (prompt: string) => {
      onPulseSignal();
      submitAiPrompt(prompt);
    },
    [onPulseSignal, submitAiPrompt]
  );

  const handleClear = useCallback(() => {
    stopAiStream();
    setAiMode('idle');
    setAiAnswer('');
    setAiUsedModel(null);
    setAiErrorMsg(null);
    setAiErrorIsVault(false);
    setAiDraft('');
  }, [stopAiStream]);

  const handleCycleAgent = useCallback(() => {
    const modes: AiAgentMode[] = ['Agent', 'Concise', 'Rust Spec'];
    setAiAgentMode((m) => modes[(modes.indexOf(m) + 1) % modes.length]);
    onTypingSignal();
  }, [onTypingSignal]);

  return {
    aiMode,
    setAiMode,
    aiAgentMode,
    aiLastPrompt,
    aiAnswer,
    aiUsedModel,
    aiErrorMsg,
    aiErrorIsVault,
    aiDraft,
    setAiDraft,
    aiInputFocused,
    setAiInputFocused,
    stopAiStream,
    submitAiPrompt,
    handleDraftChange,
    handleSubmitPrompt,
    handleClear,
    handleCycleAgent,
  };
}
