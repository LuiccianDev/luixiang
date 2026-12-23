// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  applySmartPasteToElement,
  blobToBase64,
  describeEditableTarget,
  isEditableElement,
  pickPreferredRecorderMimeType,
  startLocalSpeechPreview,
  transcribeAudioViaApi,
  undoSmartPaste,
} from './dictationClient';

describe('dictationClient DOM & audio helpers', () => {
  afterEach(() => {
    document.body.innerHTML = '';
    delete (window as unknown as Record<string, unknown>).SpeechRecognition;
    delete (window as unknown as Record<string, unknown>).webkitSpeechRecognition;
  });

  it('identifies editable inputs, textareas, and contenteditable elements while rejecting disabled/readonly/non-text', () => {
    const textInput = document.createElement('input');
    textInput.type = 'text';
    expect(isEditableElement(textInput)).toBe(true);

    const passwordInput = document.createElement('input');
    passwordInput.type = 'password';
    expect(isEditableElement(passwordInput)).toBe(false);

    const readonlyInput = document.createElement('input');
    readonlyInput.readOnly = true;
    expect(isEditableElement(readonlyInput)).toBe(false);

    const textarea = document.createElement('textarea');
    expect(isEditableElement(textarea)).toBe(true);
    textarea.disabled = true;
    expect(isEditableElement(textarea)).toBe(false);

    const div = document.createElement('div');
    expect(isEditableElement(div)).toBe(false);
    expect(isEditableElement(null)).toBe(false);

    textInput.setAttribute('aria-label', 'Ask AI prompt');
    expect(describeEditableTarget(textInput)).toBe('Ask AI prompt');
    textInput.removeAttribute('aria-label');
    textInput.setAttribute('placeholder', 'Write here');
    expect(describeEditableTarget(textInput)).toBe('Write here');
    expect(describeEditableTarget(null)).toBe('campo activo');
  });

  it('applies Smart Paste to connected input/textarea and restores previous value on undo', () => {
    const input = document.createElement('input');
    input.type = 'text';
    input.value = 'Hello';
    input.setAttribute('aria-label', 'Quick note');
    document.body.appendChild(input);
    input.setSelectionRange(5, 5);

    const inputSpy = vi.fn();
    input.addEventListener('input', inputSpy);

    const snapshot = applySmartPasteToElement(input, 'world');
    expect(snapshot).not.toBeNull();
    expect(snapshot?.kind).toBe('input');
    expect(snapshot?.targetLabel).toBe('Quick note');
    expect(input.value).toBe('Hello world');
    expect(inputSpy).toHaveBeenCalledTimes(1);

    expect(undoSmartPaste(snapshot)).toBe(true);
    expect(input.value).toBe('Hello');

    // Disconnected elements return null / false safely
    input.remove();
    expect(applySmartPasteToElement(input, 'ignored')).toBeNull();
    expect(undoSmartPaste(snapshot)).toBe(false);
  });

  it('picks preferred MediaRecorder MIME type and encodes Blob to base64', async () => {
    const originalMediaRecorder = globalThis.MediaRecorder;
    try {
      (globalThis as unknown as { MediaRecorder: unknown }).MediaRecorder = {
        isTypeSupported: (mime: string) => mime === 'audio/ogg;codecs=opus',
      };
      expect(pickPreferredRecorderMimeType()).toBe('audio/ogg;codecs=opus');

      (globalThis as unknown as { MediaRecorder: unknown }).MediaRecorder = {
        isTypeSupported: () => false,
      };
      expect(pickPreferredRecorderMimeType()).toBe('');
    } finally {
      (globalThis as unknown as { MediaRecorder: unknown }).MediaRecorder = originalMediaRecorder;
    }

    const base64 = await blobToBase64(new Blob(['abc'], { type: 'audio/webm' }));
    expect(base64).toBe('YWJj');
  });

  it('routes transcribeAudioViaApi through Tauri IPC when native and fails cleanly in browser mode', async () => {
    await expect(
      transcribeAudioViaApi({
        base64Audio: 'YWJj',
        mimeType: 'audio/webm',
        agentMode: 'Agent (auto)',
        durationSec: 2,
        language: 'en',
      })
    ).rejects.toThrow(/Tauri/);

    const invoke = vi.fn(async () => ({
      text: '  Transcribed note  ',
      agentMode: 'Clean Notes',
      durationSec: 2.5,
      model: 'gemini-2.5-flash',
    }));
    (window as unknown as { __TAURI_INTERNALS__: { invoke: typeof invoke } }).__TAURI_INTERNALS__ =
      { invoke };

    const result = await transcribeAudioViaApi({
      base64Audio: 'YWJj',
      mimeType: 'audio/webm',
      agentMode: 'Clean Notes',
      durationSec: 2,
      language: 'en',
    });
    expect(result).toEqual({
      text: 'Transcribed note',
      agentMode: 'Clean Notes',
      durationSec: 2.5,
      model: 'gemini-2.5-flash',
    });

    const controller = new AbortController();
    controller.abort();
    await expect(
      transcribeAudioViaApi({
        base64Audio: 'YWJj',
        mimeType: 'audio/webm',
        agentMode: 'Agent (auto)',
        durationSec: 1,
        language: 'en',
        signal: controller.signal,
      })
    ).rejects.toMatchObject({ name: 'AbortError' });
  });

  it('handles startLocalSpeechPreview unsupported, live updates, benign errors, and stop cleanup', () => {
    const onStatusUnsupported = vi.fn();
    const unsupportedHandle = startLocalSpeechPreview({
      onUpdate: vi.fn(),
      onStatus: onStatusUnsupported,
    });
    expect(onStatusUnsupported).toHaveBeenCalledWith('unsupported');
    unsupportedHandle.stop();

    const instances: Array<{
      onresult: ((ev: unknown) => void) | null;
      onerror: ((ev: { error?: string }) => void) | null;
      onend: (() => void) | null;
      start: ReturnType<typeof vi.fn>;
      stop: ReturnType<typeof vi.fn>;
      abort: ReturnType<typeof vi.fn>;
    }> = [];

    class MockSpeechRecognition {
      continuous = false;
      interimResults = false;
      lang = '';
      onresult: ((ev: unknown) => void) | null = null;
      onerror: ((ev: { error?: string }) => void) | null = null;
      onend: (() => void) | null = null;
      start = vi.fn();
      stop = vi.fn();
      abort = vi.fn();
      constructor() {
        instances.push(this);
      }
    }

    (window as unknown as { webkitSpeechRecognition: typeof MockSpeechRecognition }).webkitSpeechRecognition =
      MockSpeechRecognition;

    const onUpdate = vi.fn();
    const onStatus = vi.fn();
    const handle = startLocalSpeechPreview({
      lang: 'en-US',
      onUpdate,
      onStatus,
    });

    expect(onStatus).toHaveBeenCalledWith('listening');
    expect(instances).toHaveLength(1);
    const rec = instances[0];
    expect(rec.start).toHaveBeenCalledTimes(1);

    rec.onresult?.({
      resultIndex: 0,
      results: {
        length: 2,
        0: { isFinal: true, length: 1, 0: { transcript: 'Hello' } },
        1: { isFinal: false, length: 1, 0: { transcript: 'world' } },
      },
    });
    expect(onUpdate).toHaveBeenCalledWith('Hello', 'world');

    // Benign silence error does not transition to error state
    rec.onerror?.({ error: 'no-speech' });
    expect(onStatus).not.toHaveBeenCalledWith('error');

    // Auto-end restarts recognition
    rec.onend?.();
    expect(rec.start).toHaveBeenCalledTimes(2);

    handle.stop();
    expect(rec.stop).toHaveBeenCalledTimes(1);
  });
});
