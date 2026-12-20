import { useCallback, useEffect, useRef, useState, type MutableRefObject } from 'react';
import type { NotchEyeGestureId, NotchSfxConfig } from '../../config/types';
import {
  nativeSyncPomodoroState,
  type BridgePomodoroControlEvent,
} from '../../engine/nativeIpc';
import { playNotchSfx } from '../../engine/sfx';
import { translate, type AppLanguage } from '../../i18n';

export interface UsePomodoroRuntimeOptions {
  nativeDesktop: boolean;
  languageRef: MutableRefObject<AppLanguage>;
  sfxConfigRef: MutableRefObject<NotchSfxConfig>;
  isSilentFocusActiveRef: MutableRefObject<boolean>;
  showToast: (msg: string) => void;
  triggerEyeContextReaction: (gesture: NotchEyeGestureId) => void;
}

export function usePomodoroRuntime({
  nativeDesktop,
  languageRef,
  sfxConfigRef,
  isSilentFocusActiveRef,
  showToast,
  triggerEyeContextReaction,
}: UsePomodoroRuntimeOptions) {
  const [pomoDurationMin, setPomoDurationMin] = useState(25);
  const [pomoPhase, setPomoPhase] = useState<'focus' | 'break'>('focus');
  const [pomoSoundOn, setPomoSoundOn] = useState(true);
  const [pomoSec, setPomoSec] = useState(25 * 60);
  const [pomoRunning, setPomoRunning] = useState(false);

  const pomoDurationMinRef = useRef(pomoDurationMin);
  pomoDurationMinRef.current = pomoDurationMin;
  const pomoPhaseRef = useRef(pomoPhase);
  pomoPhaseRef.current = pomoPhase;
  const pomoSecRef = useRef(pomoSec);
  pomoSecRef.current = pomoSec;
  const pomoSoundOnRef = useRef(pomoSoundOn);
  pomoSoundOnRef.current = pomoSoundOn;
  const pomoFromBridgeRef = useRef(false);

  /* Pomodoro real 1s countdown */
  useEffect(() => {
    if (!pomoRunning) return;
    const id = window.setInterval(() => {
      if (pomoSecRef.current <= 1) {
        setPomoSec(0);
        setPomoRunning(false);
        triggerEyeContextReaction('happy');
        showToast(
          translate(
            languageRef.current,
            pomoPhase === 'focus' ? 'toast.pomoFocusDone' : 'toast.pomoBreakDone'
          )
        );
        if (pomoSoundOnRef.current) {
          playNotchSfx('pomodoro_done', sfxConfigRef.current, {
            silentFocusActive: isSilentFocusActiveRef.current,
            bypassCooldown: true,
          });
        }
        return;
      }
      setPomoSec((prev) => Math.max(0, prev - 1));
    }, 1000);
    return () => window.clearInterval(id);
  }, [
    pomoRunning,
    pomoPhase,
    showToast,
    triggerEyeContextReaction,
    languageRef,
    sfxConfigRef,
    isSilentFocusActiveRef,
  ]);

  /* Sync Desktop Pomodoro transitions back to DeskDeck Android */
  useEffect(() => {
    if (!nativeDesktop) return;
    if (pomoFromBridgeRef.current) {
      pomoFromBridgeRef.current = false;
      return;
    }
    void nativeSyncPomodoroState({
      isRunning: pomoRunning,
      remainingSeconds: pomoSecRef.current,
      totalSeconds: pomoDurationMin * 60,
      modeLabel: pomoPhase === 'focus' ? 'Focus' : 'Short Break',
    });
  }, [nativeDesktop, pomoRunning, pomoPhase, pomoDurationMin]);

  const toggleRun = useCallback(() => {
    setPomoRunning((running) => {
      if (!running && pomoSecRef.current <= 0) {
        setPomoSec(pomoDurationMinRef.current * 60);
      }
      return !running;
    });
  }, []);

  const reset = useCallback(() => {
    setPomoRunning(false);
    setPomoSec(pomoDurationMinRef.current * 60);
  }, []);

  const setPhase = useCallback((phase: 'focus' | 'break') => {
    const defaultMin = phase === 'focus' ? 25 : 5;
    setPomoPhase(phase);
    setPomoRunning(false);
    setPomoDurationMin(defaultMin);
    setPomoSec(defaultMin * 60);
  }, []);

  const setDurationMin = useCallback((minutes: number) => {
    setPomoRunning(false);
    setPomoDurationMin(minutes);
    setPomoSec(minutes * 60);
  }, []);

  const toggleSound = useCallback(() => {
    setPomoSoundOn((s) => !s);
  }, []);

  const applyBridgeControl = useCallback(
    (payload: BridgePomodoroControlEvent) => {
      if (!payload?.command) return;
      const cmd = payload.command.toLowerCase();
      const hasValidDuration =
        typeof payload.durationMinutes === 'number' &&
        Number.isFinite(payload.durationMinutes) &&
        payload.durationMinutes > 0;
      const targetMin = hasValidDuration
        ? Math.max(1, Math.round(payload.durationMinutes as number))
        : pomoDurationMinRef.current;

      pomoFromBridgeRef.current = true;
      if (cmd === 'start' || cmd === 'resume') {
        if (hasValidDuration && targetMin !== pomoDurationMinRef.current) {
          setPomoDurationMin(targetMin);
          setPomoSec(targetMin * 60);
        }
        setPomoRunning(true);
        showToast(
          translate(languageRef.current, 'toast.androidPomodoroStart', { min: targetMin })
        );
      } else if (cmd === 'pause' || cmd === 'stop') {
        setPomoRunning(false);
        showToast(translate(languageRef.current, 'toast.androidPomodoroPause'));
      } else if (cmd === 'reset') {
        if (hasValidDuration) {
          setPomoDurationMin(targetMin);
        }
        setPomoRunning(false);
        setPomoSec(targetMin * 60);
        showToast(translate(languageRef.current, 'toast.androidPomodoroReset'));
      } else if (cmd === 'skip') {
        const nextPhase = pomoPhaseRef.current === 'focus' ? 'break' : 'focus';
        const nextMin = hasValidDuration ? targetMin : nextPhase === 'focus' ? 25 : 5;
        setPomoPhase(nextPhase);
        setPomoDurationMin(nextMin);
        setPomoRunning(false);
        setPomoSec(nextMin * 60);
        showToast(
          translate(
            languageRef.current,
            nextPhase === 'focus'
              ? 'toast.pomodoroFocusAndroid'
              : 'toast.pomodoroBreakAndroid',
            { min: nextMin }
          )
        );
      }
    },
    [languageRef, showToast]
  );

  return {
    pomoDurationMin,
    pomoPhase,
    pomoSoundOn,
    pomoSec,
    pomoRunning,
    setPomoRunning,
    toggleRun,
    reset,
    setPhase,
    setDurationMin,
    toggleSound,
    applyBridgeControl,
  };
}
