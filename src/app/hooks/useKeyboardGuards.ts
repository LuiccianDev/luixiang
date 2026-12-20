export const NON_TEXT_FOCUS_INPUT_TYPES = new Set([
  'range',
  'checkbox',
  'radio',
  'button',
  'submit',
  'reset',
  'file',
  'color',
  'hidden',
  'image',
]);

export function isTextEntryFocusTarget(el: EventTarget | null): boolean {
  if (typeof HTMLTextAreaElement !== 'undefined' && el instanceof HTMLTextAreaElement) {
    return true;
  }
  if (typeof HTMLInputElement !== 'undefined' && el instanceof HTMLInputElement) {
    return !NON_TEXT_FOCUS_INPUT_TYPES.has((el.type || 'text').toLowerCase());
  }
  return false;
}
