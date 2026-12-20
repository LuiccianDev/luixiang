/**
 * Generates a collision-resistant canonical string ID for frontend-created
 * entities (`todos`, `shelf`) so UI state, SQLite, MCP, and Android Bridge
 * share a single identity from creation without temporary numeric IDs.
 */
export function generateEntityId(prefix: 'todo' | 'sh'): string {
  if (
    typeof globalThis.crypto !== 'undefined' &&
    typeof globalThis.crypto.randomUUID === 'function'
  ) {
    return `${prefix}-${globalThis.crypto.randomUUID()}`;
  }
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
}
