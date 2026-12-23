import os from 'node:os';

/**
 * Resolves a process exit code from a `spawnSync` result.
 * Returns `result.status` when numeric, `128 + os.constants.signals[result.signal]`
 * when terminated by a known signal, or `1` as a non-zero fallback when `status` is nullish.
 *
 * @param {{ status?: number | null, signal?: string | null } | null | undefined} result
 * @returns {number}
 */
export function resolveExitCode(result) {
  if (typeof result?.status === 'number') {
    return result.status;
  }
  const signal = result?.signal;
  if (typeof signal === 'string' && Object.hasOwn(os.constants.signals, signal)) {
    const signalNumber = os.constants.signals[signal];
    if (typeof signalNumber === 'number') {
      return 128 + signalNumber;
    }
  }
  return 1;
}
