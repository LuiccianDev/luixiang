import { act, renderHook } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import {
  useConnectionsRuntime,
  type UseConnectionsRuntimeParams,
} from './useConnectionsRuntime';
import type { ViewId } from '../config/types';

function createConnectionsParams(
  overrides: Partial<UseConnectionsRuntimeParams> = {}
): UseConnectionsRuntimeParams {
  return {
    nativeDesktop: false,
    language: 'en',
    view: 'home',
    lastModule: 'home',
    clipboardOpen: false,
    viewRef: { current: 'home' as ViewId },
    lastModuleRef: { current: 'home' as ViewId },
    setView: vi.fn(),
    selectViewRef: { current: vi.fn() },
    setIsPinned: vi.fn(),
    showToast: vi.fn(),
    ...overrides,
  };
}

describe('useConnectionsRuntime', () => {
  it('initializes Android Bridge and MCP Server strictly opt-in (OFF) and persists Hello flags', () => {
    const params = createConnectionsParams();
    const { result } = renderHook(() => useConnectionsRuntime(params));

    expect(result.current.androidBridge.enabled).toBe(false);
    expect(result.current.mcpConfig.enabled).toBe(false);
    expect(result.current.faceIdHelloEnabled).toBe(false);
    expect(result.current.vaultRequireWindowsHello).toBe(true);

    act(() => {
      result.current.toggleFaceIdHelloEnabled();
    });
    expect(result.current.faceIdHelloEnabled).toBe(true);
    expect(localStorage.getItem('luixiang_hello_enabled_v1')).toBe('true');

    act(() => {
      result.current.changeFaceIdHelloConfig({ protectClipboard: true, autoLockMinutes: 2 });
    });
    expect(result.current.faceIdHelloConfig.protectClipboard).toBe(true);
    expect(result.current.faceIdHelloConfig.autoLockMinutes).toBe(2);
  });

  it('enforces MCP delete-requires-read dependency, applies presets, and records/clears audit log', () => {
    const params = createConnectionsParams();
    const { result } = renderHook(() => useConnectionsRuntime(params));

    // Enabling delete_clear_items while no read permission is active is blocked
    act(() => {
      result.current.toggleMcpPermission('delete_clear_items');
    });
    expect(result.current.mcpConfig.permissions.delete_clear_items).toBe(false);

    // Enabling a read permission allows enabling delete_clear_items
    act(() => {
      result.current.toggleMcpPermission('read_clipboard');
    });
    expect(result.current.mcpConfig.permissions.read_clipboard).toBe(true);

    act(() => {
      result.current.toggleMcpPermission('delete_clear_items');
    });
    expect(result.current.mcpConfig.permissions.delete_clear_items).toBe(true);

    // Disabling the last read permission automatically turns off delete_clear_items
    act(() => {
      result.current.toggleMcpPermission('read_clipboard');
    });
    expect(result.current.mcpConfig.permissions.read_clipboard).toBe(false);
    expect(result.current.mcpConfig.permissions.delete_clear_items).toBe(false);

    // Recording and clearing audit entries keeps zero-payload invariant
    act(() => {
      result.current.recordAndroidAudit('media:play_pause', 'ok', 'DeskDeck Pixel');
    });
    expect(result.current.connectionAudit[0]?.action).toBe('media:play_pause');
    expect(result.current.connectionAudit[0]?.payloadStored).toBe(false);

    act(() => {
      result.current.clearConnectionAudit();
    });
    expect(result.current.connectionAudit).toEqual([]);

    // Resetting security restores fail-closed defaults
    act(() => {
      result.current.toggleFaceIdHelloEnabled();
      result.current.resetConnectionsSecurity();
    });
    expect(result.current.faceIdHelloEnabled).toBe(false);
    expect(result.current.vaultRequireWindowsHello).toBe(true);
    expect(result.current.helloUnlocked).toBe(false);
  });
});
