import type {
  AudioInputCategoryFilter,
  AudioInputDspConfig,
  FaceIdHelloConfig,
  HelloCapabilityInfo,
  MediaDeviceFormFactor,
  MediaInputDeviceOption,
} from '../config/types';
import type { AppLanguage } from '../i18n/types';
import { translate } from '../i18n';
import {
  isNativeDesktop,
  nativeHelloAvailability,
  nativeHelloVerify,
} from './nativeIpc';

export const DEFAULT_DEVICE_ID = 'default';

export const INITIAL_AUDIO_INPUT_DSP: AudioInputDspConfig = {
  echoCancellation: true,
  noiseSuppression: true,
  autoGainControl: true,
};

export const INITIAL_FACE_ID_HELLO_CONFIG: FaceIdHelloConfig = {
  protectClipboard: true,
  confirmCriticalActions: true,
  autoLockMinutes: 5,
};

const EXTERNAL_DEVICE_RE =
  /\b(usb|external|externo|headset|earbuds|airpods|bluetooth|bt|logitech|brio|c920|c922|elgato|rode|shure|blue yeti|yeti|hyperx|solocast|quadcast|fifine|at2020|focusrite|scarlett|obs|virtual|snap camera|droidcam|iriun|camo|continuity|iphone|hdmi|display audio|dock)\b/i;

const INTEGRATED_DEVICE_RE =
  /\b(integrated|integrada|integrado|internal|interno|interna|built-in|array|laptop|realtek|macbook|facetime|truedepth|hd webcam|hd camera|ir camera|hp truevision|thinkpad|dell webcam|intel smart sound|surface)\b/i;

export function classifyDeviceFormFactor(
  label: string,
  deviceId: string
): MediaDeviceFormFactor {
  if (!deviceId || deviceId === DEFAULT_DEVICE_ID || deviceId === 'communications') {
    return 'system';
  }
  if (EXTERNAL_DEVICE_RE.test(label)) {
    return 'external';
  }
  if (INTEGRATED_DEVICE_RE.test(label)) {
    return 'integrated';
  }
  return 'external';
}

export function formatFormFactorLabel(
  formFactor: MediaDeviceFormFactor,
  language: AppLanguage = 'es'
): string {
  switch (formFactor) {
    case 'integrated':
      return translate(language, 'device.formFactor.integrated');
    case 'external':
      return translate(language, 'device.formFactor.external');
    default:
      return translate(language, 'device.formFactor.system');
  }
}

export interface RawMediaDeviceLike {
  deviceId: string;
  kind: string;
  label: string;
}

export function normalizeMediaDevices(
  devices: ReadonlyArray<RawMediaDeviceLike>,
  kind: 'audioinput' | 'videoinput'
): MediaInputDeviceOption[] {
  const defaultLabel =
    kind === 'audioinput'
      ? 'Predeterminado del sistema'
      : 'Predeterminada del sistema';

  const result: MediaInputDeviceOption[] = [
    {
      deviceId: DEFAULT_DEVICE_ID,
      kind,
      label: defaultLabel,
      formFactor: 'system',
      hasPermissionLabel: true,
    },
  ];

  const seen = new Set<string>([DEFAULT_DEVICE_ID, 'communications', '']);
  let unnamedIdx = 1;

  for (const dev of devices) {
    if (dev.kind !== kind) continue;
    const id = dev.deviceId?.trim() ?? '';
    if (!id || seen.has(id)) continue;
    seen.add(id);

    const rawLabel = (dev.label ?? '').trim();
    const hasPermissionLabel = rawLabel.length > 0;
    const cleanLabel = hasPermissionLabel
      ? rawLabel.replace(/\s*\([0-9a-f]{4}:[0-9a-f]{4}\)\s*$/i, '').trim()
      : kind === 'audioinput'
        ? `Micrófono ${unnamedIdx++}`
        : `Cámara ${unnamedIdx++}`;

    result.push({
      deviceId: id,
      kind,
      label: cleanLabel,
      formFactor: hasPermissionLabel
        ? classifyDeviceFormFactor(cleanLabel, id)
        : 'integrated',
      hasPermissionLabel,
    });
  }

  return result;
}

export function resolveSelectedDeviceId(
  requestedId: string,
  options: ReadonlyArray<MediaInputDeviceOption>
): string {
  if (!requestedId || requestedId === DEFAULT_DEVICE_ID) {
    return DEFAULT_DEVICE_ID;
  }
  return options.some((opt) => opt.deviceId === requestedId)
    ? requestedId
    : DEFAULT_DEVICE_ID;
}

export function summarizeAudioInputCounts(
  devices: ReadonlyArray<MediaInputDeviceOption>
): { total: number; integrated: number; external: number } {
  let integrated = 0;
  let external = 0;
  for (const dev of devices) {
    if (dev.deviceId === DEFAULT_DEVICE_ID) continue;
    if (dev.formFactor === 'integrated') integrated += 1;
    else if (dev.formFactor === 'external') external += 1;
  }
  return {
    total: integrated + external,
    integrated,
    external,
  };
}

export function filterAudioInputDevices(
  devices: ReadonlyArray<MediaInputDeviceOption>,
  category: AudioInputCategoryFilter
): MediaInputDeviceOption[] {
  if (category === 'all') {
    return [...devices];
  }
  return devices.filter(
    (dev) => dev.deviceId !== DEFAULT_DEVICE_ID && dev.formFactor === category
  );
}

export function buildAudioConstraints(
  deviceId: string,
  dsp: AudioInputDspConfig = INITIAL_AUDIO_INPUT_DSP
): boolean | MediaTrackConstraints {
  const baseConstraints: MediaTrackConstraints = {
    echoCancellation: dsp.echoCancellation,
    noiseSuppression: dsp.noiseSuppression,
    autoGainControl: dsp.autoGainControl,
  };

  if (!deviceId || deviceId === DEFAULT_DEVICE_ID) {
    const allDefaultDsp =
      dsp.echoCancellation && dsp.noiseSuppression && dsp.autoGainControl;
    return allDefaultDsp ? true : baseConstraints;
  }
  return {
    deviceId: { ideal: deviceId },
    ...baseConstraints,
  };
}

export function buildVideoConstraints(deviceId: string): MediaTrackConstraints {
  if (!deviceId || deviceId === DEFAULT_DEVICE_ID) {
    return {
      facingMode: { ideal: 'user' },
      width: { ideal: 1280 },
      height: { ideal: 720 },
    };
  }
  return {
    deviceId: { exact: deviceId },
    width: { ideal: 1280 },
    height: { ideal: 720 },
  };
}

export function formatCameraStreamError(
  err: unknown,
  language: AppLanguage = 'en'
): string {
  const name =
    err && typeof err === 'object' && 'name' in err && typeof err.name === 'string'
      ? err.name.trim()
      : '';
  const message =
    err && typeof err === 'object' && 'message' in err && typeof err.message === 'string'
      ? err.message.trim()
      : '';

  const detail = name && message ? `${name}: ${message}` : name || message;

  switch (name) {
    case 'NotAllowedError':
    case 'PermissionDeniedError':
      return detail
        ? translate(language, 'camera.err.deniedDetail', { detail })
        : translate(language, 'camera.err.denied');
    case 'NotReadableError':
    case 'TrackStartError':
      return detail
        ? translate(language, 'camera.err.inUseDetail', { detail })
        : translate(language, 'camera.err.inUse');
    case 'NotFoundError':
    case 'DevicesNotFoundError':
      return detail
        ? translate(language, 'camera.err.notFoundDetail', { detail })
        : translate(language, 'camera.err.notFound');
    case 'OverconstrainedError':
      return detail
        ? translate(language, 'camera.err.overconstrainedDetail', { detail })
        : translate(language, 'camera.err.overconstrained');
    default:
      return detail
        ? translate(language, 'camera.err.genericDetail', { detail })
        : translate(language, 'camera.err.generic');
  }
}

export function shouldGuardClipboardWithHello(params: {
  pluginInstalled: boolean;
  pluginEnabled: boolean;
  protectClipboard: boolean;
  isUnlocked: boolean;
}): boolean {
  return (
    params.pluginInstalled &&
    params.pluginEnabled &&
    params.protectClipboard &&
    !params.isUnlocked
  );
}

export function shouldConfirmCriticalWithHello(params: {
  pluginInstalled: boolean;
  pluginEnabled: boolean;
  confirmCriticalActions: boolean;
}): boolean {
  return (
    params.pluginInstalled &&
    params.pluginEnabled &&
    params.confirmCriticalActions
  );
}

export async function probeWindowsHelloCapability(
  language: AppLanguage = 'es'
): Promise<HelloCapabilityInfo> {
  if (typeof window === 'undefined') {
    return {
      available: false,
      mode: 'prototype_fallback',
      providerLabel: translate(language, 'hello.unavailProtoLabel'),
      detail: translate(language, 'hello.unavailDetailOs'),
    };
  }

  if (isNativeDesktop()) {
    const res = await nativeHelloAvailability();
    if (res.ok && res.data.available) {
      return {
        available: true,
        mode: 'native_hello',
        providerLabel: translate(language, 'hello.unavailWinRtLabel'),
        detail: translate(language, 'hello.availDetailWebAuthn'),
      };
    }
    return {
      available: false,
      mode: 'native_hello',
      providerLabel: translate(language, 'hello.unavailWinRtLabel'),
      detail: translate(language, 'hello.unavailDetailMissing'),
    };
  }

  const pkc = (
    window as unknown as {
      PublicKeyCredential?: {
        isUserVerifyingPlatformAuthenticatorAvailable?: () => Promise<boolean>;
      };
    }
  ).PublicKeyCredential;

  if (pkc && typeof pkc.isUserVerifyingPlatformAuthenticatorAvailable === 'function') {
    try {
      const supported = await pkc.isUserVerifyingPlatformAuthenticatorAvailable();
      if (supported) {
        return {
          available: true,
          mode: 'native_hello',
          providerLabel: translate(language, 'hello.unavailWebAuthnLabel'),
          detail: translate(language, 'hello.availDetailWebAuthn'),
        };
      }
    } catch {
      // Restricted context — report unavailable (fail-closed)
    }
  }

  return {
    available: false,
    mode: 'prototype_fallback',
    providerLabel: translate(language, 'hello.unavailProtoLabel'),
    detail: translate(language, 'hello.unavailDetailNoSensor'),
  };
}

export interface HelloVerificationResult {
  verified: boolean;
  via: 'native_hello' | 'prototype_fallback';
  message: string;
}

/**
 * Delegates user verification strictly to native Windows Hello (`UserConsentVerifier` in Tauri)
 * or OS Platform Authenticator (WebAuthn in browser). Strictly fail-closed: any cancellation,
 * error, or missing authenticator denies access (`verified: false`).
 */
export async function verifyWithWindowsHello(
  reasonLabel: string,
  language: AppLanguage = 'es'
): Promise<HelloVerificationResult> {
  if (isNativeDesktop()) {
    const res = await nativeHelloVerify(reasonLabel);
    if (res.ok && res.data.verified) {
      return {
        verified: true,
        via: 'native_hello',
        message:
          res.data.message ||
          translate(language, 'hello.verifiedWithReason', { reason: reasonLabel }),
      };
    }
    return {
      verified: false,
      via: 'native_hello',
      message: res.ok
        ? res.data.message || translate(language, 'hello.verifyDenied')
        : res.error.message || translate(language, 'hello.verifyCancelled'),
    };
  }

  const cap = await probeWindowsHelloCapability(language);

  if (
    cap.available &&
    cap.mode === 'native_hello' &&
    typeof navigator !== 'undefined' &&
    navigator.credentials &&
    typeof navigator.credentials.create === 'function' &&
    typeof crypto !== 'undefined' &&
    typeof crypto.getRandomValues === 'function'
  ) {
    try {
      const challenge = new Uint8Array(32);
      const userId = new Uint8Array(16);
      crypto.getRandomValues(challenge);
      crypto.getRandomValues(userId);

      const cred = await navigator.credentials.create({
        publicKey: {
          challenge,
          rp: {
            name: 'Luixiang Desktop Notch',
          },
          user: {
            id: userId,
            name: 'luixiang-local-user',
            displayName: 'Luixiang User',
          },
          pubKeyCredParams: [
            { type: 'public-key', alg: -7 },
            { type: 'public-key', alg: -257 },
          ],
          authenticatorSelection: {
            authenticatorAttachment: 'platform',
            userVerification: 'required',
            residentKey: 'discouraged',
          },
          timeout: 25000,
          attestation: 'none',
        },
      });

      if (cred) {
        return {
          verified: true,
          via: 'native_hello',
          message: translate(language, 'hello.verifiedWithReason', { reason: reasonLabel }),
        };
      }

      return {
        verified: false,
        via: 'native_hello',
        message: translate(language, 'hello.verifyIncomplete'),
      };
    } catch (err) {
      const errName = err instanceof DOMException ? err.name : '';
      const message =
        errName === 'AbortError' || errName === 'NotAllowedError'
          ? translate(language, 'hello.verifyCancelled')
          : translate(language, 'hello.verifyBioError');
      return {
        verified: false,
        via: 'native_hello',
        message,
      };
    }
  }

  return {
    verified: false,
    via: 'native_hello',
    message: translate(language, 'hello.unavailDetailNoSensor'),
  };
}
