export function scheduleTrailingDispatch(
  timerRef: { current: number | null },
  pendingRef: { current: number | null },
  value: number,
  delayMs: number,
  onFlush: (latest: number) => void
): void {
  pendingRef.current = value;
  if (timerRef.current !== null) return;
  timerRef.current = window.setTimeout(() => {
    timerRef.current = null;
    const latest = pendingRef.current;
    pendingRef.current = null;
    if (latest !== null) onFlush(latest);
  }, delayMs);
}
