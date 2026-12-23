import { afterEach, vi } from 'vitest';
import { cleanup } from '@testing-library/react';

type TauriGlobalWindow = Window & {
  __TAURI__?: unknown;
  __TAURI_INTERNALS__?: unknown;
};

function createMemoryStorage(): Storage {
  const store = new Map<string, string>();
  return {
    get length() {
      return store.size;
    },
    clear() {
      store.clear();
    },
    getItem(key: string) {
      return store.has(key) ? (store.get(key) ?? null) : null;
    },
    key(index: number) {
      return Array.from(store.keys())[index] ?? null;
    },
    removeItem(key: string) {
      store.delete(key);
    },
    setItem(key: string, value: string) {
      store.set(String(key), String(value));
    },
  };
}

function ensureDomGlobals(): void {
  if (typeof window === 'undefined') {
    return;
  }

  // Ensure Tauri globals start undefined so native IPC degrades safely in tests.
  const win = window as TauriGlobalWindow;
  if ('__TAURI__' in win) {
    delete win.__TAURI__;
  }
  if ('__TAURI_INTERNALS__' in win) {
    delete win.__TAURI_INTERNALS__;
  }

  // Ensure a functional localStorage implementation exists.
  if (
    typeof window.localStorage === 'undefined' ||
    typeof window.localStorage.getItem !== 'function'
  ) {
    const storage = createMemoryStorage();
    Object.defineProperty(window, 'localStorage', {
      value: storage,
      configurable: true,
      writable: true,
    });
  }

  // Stub navigator.mediaDevices when absent in happy-dom.
  if (typeof navigator !== 'undefined' && !navigator.mediaDevices) {
    Object.defineProperty(navigator, 'mediaDevices', {
      configurable: true,
      writable: true,
      value: {
        enumerateDevices: vi.fn(async () => []),
        getUserMedia: vi.fn(async () => {
          throw new DOMException('Media devices stubbed in test environment', 'NotFoundError');
        }),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      },
    });
  }

  // Stub matchMedia when absent in happy-dom.
  if (typeof window.matchMedia !== 'function') {
    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn((query: string) => ({
        matches: false,
        media: query,
        onchange: null,
        addListener: vi.fn(),
        removeListener: vi.fn(),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        dispatchEvent: vi.fn(() => false),
      })),
    });
  }

  // Stub ResizeObserver when absent in happy-dom.
  if (typeof globalThis.ResizeObserver === 'undefined') {
    class ResizeObserverStub {
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    }
    globalThis.ResizeObserver = ResizeObserverStub as unknown as typeof ResizeObserver;
  }
}

ensureDomGlobals();

afterEach(() => {
  if (typeof window !== 'undefined') {
    cleanup();
    try {
      window.localStorage.clear();
    } catch {
      // ignore
    }
    const win = window as TauriGlobalWindow;
    delete win.__TAURI__;
    delete win.__TAURI_INTERNALS__;
  }
  vi.restoreAllMocks();
});
