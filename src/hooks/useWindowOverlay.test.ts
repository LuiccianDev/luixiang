import { act, renderHook } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import {
  resolveAtomicLeaveCleanup,
  resolveCameraExitTarget,
  shouldAutoStayExpandedForView,
  shouldIgnoreStaleDomEnter,
  shouldOverlayBeFocusable,
  useWindowOverlay,
  type UseWindowOverlayParams,
} from './useWindowOverlay';
import { DEFAULT_QUICK_ACTION_SHORTCUTS } from '../engine/shortcuts';
import { MODULE_ORDER } from '../config/data';

function createOverlayParams(
  overrides: Partial<UseWindowOverlayParams> = {}
): UseWindowOverlayParams {
  return {
    nativeDesktop: false,
    language: 'en',
    prefersReducedMotion: true,
    initialShellStyle: 'notch',
    view: 'home',
    lastModule: 'home',
    visibleModules: [...MODULE_ORDER],
    selectView: vi.fn(),
    stepModule: vi.fn(),
    sideEnabled: true,
    sideEdge: 'right',
    floatingDockVisibility: 'hover',
    toastMsg: null,
    clipboardOpen: false,
    setClipboardOpen: vi.fn(),
    settingsModalOpen: false,
    settingsDragging: false,
    openSettingsSurface: vi.fn(),
    closeSettingsSurface: vi.fn(),
    isPlaying: false,
    toggleMediaPlay: vi.fn(),
    dictationRecording: false,
    dictationBusy: false,
    sideDictPhase: 'idle',
    cameraVoiceShortcutKey: 'K',
    quickActionShortcuts: { ...DEFAULT_QUICK_ACTION_SHORTCUTS },
    triggerCameraVoiceCommand: vi.fn(),
    handleTogglePushToTalkDictation: vi.fn(),
    cancelActiveDictation: vi.fn(),
    isExpandedRef: { current: false },
    isShellTransitioningRef: { current: false },
    showToast: vi.fn(),
    onPulse: vi.fn(),
    ...overrides,
  };
}

describe('useWindowOverlay helpers and runtime hook', () => {
  it('evaluates pure focus, hover cleanup, and auto-expand predicates accurately', () => {
    expect(
      shouldIgnoreStaleDomEnter({
        nativeDesktop: true,
        fullCapture: false,
        nativeTopHovered: false,
      })
    ).toBe(true);
    expect(
      shouldIgnoreStaleDomEnter({
        nativeDesktop: false,
        fullCapture: false,
        nativeTopHovered: false,
      })
    ).toBe(false);

    expect(resolveAtomicLeaveCleanup('native', true).alertPeekActive).toBe(false);
    expect(resolveAtomicLeaveCleanup('dom', true).alertPeekActive).toBe(true);

    expect(shouldAutoStayExpandedForView('camera')).toBe(true);
    expect(shouldAutoStayExpandedForView('agents')).toBe(true);
    expect(shouldAutoStayExpandedForView('dict_listening')).toBe(true);
    expect(shouldAutoStayExpandedForView('home')).toBe(false);

    expect(resolveCameraExitTarget('camera')).toBe('home');
    expect(resolveCameraExitTarget('music')).toBe('music');

    expect(
      shouldOverlayBeFocusable({
        nativeDesktop: true,
        settingsModalOpen: true,
        clipboardOpen: false,
        isFocusLocked: false,
        isExpanded: true,
        view: 'ai',
      })
    ).toBe(true);
    expect(
      shouldOverlayBeFocusable({
        nativeDesktop: true,
        settingsModalOpen: true,
        clipboardOpen: false,
        isFocusLocked: false,
        isExpanded: false,
        view: 'home',
      })
    ).toBe(false);
  });

  it('manages hover expansion, monitor scale tiers, shell style, and quick actions in happy-dom', () => {
    const params = createOverlayParams();
    const { result } = renderHook(() => useWindowOverlay(params));

    expect(result.current.isExpanded).toBe(false);
    expect(result.current.shellStyle).toBe('notch');
    expect(result.current.monitors.length).toBeGreaterThanOrEqual(1);

    act(() => {
      result.current.handleNotchPointerEnter();
    });
    expect(result.current.isHovering).toBe(true);
    expect(result.current.isExpanded).toBe(true);

    act(() => {
      result.current.handleSelectNotchScale(1.15);
    });
    expect(result.current.activeNotchScale).toBe(1.15);
    expect(params.showToast).toHaveBeenCalled();

    act(() => {
      result.current.setShellStyle('island');
    });
    expect(result.current.shellStyle).toBe('island');

    act(() => {
      result.current.executeQuickAction('play_pause');
    });
    expect(params.toggleMediaPlay).toHaveBeenCalledTimes(1);

    act(() => {
      result.current.resetMonitorsAndOverlay();
    });
    expect(result.current.showGrid).toBe(false);
    expect(result.current.forceHover).toBe(false);
  });
});
