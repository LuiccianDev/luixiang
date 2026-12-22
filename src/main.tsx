import { createRoot } from 'react-dom/client';
import '@fontsource-variable/plus-jakarta-sans';
import '@fontsource-variable/jetbrains-mono';
import { isNativeDesktop } from './engine/nativeIpc.ts';
import { parseSettingsWindowParams } from './engine/settingsBridge.ts';
import { loadLocaleMessages, resolveInitialLanguage } from './i18n/index.ts';
import './index.css';

if (isNativeDesktop()) {
  document.documentElement.dataset.nativeDesktop = 'true';
}

const { isStandalone } = parseSettingsWindowParams(window.location.search);
const root = createRoot(document.getElementById('root')!);
const initialLanguage = resolveInitialLanguage();

if (isStandalone) {
  void Promise.all([
    loadLocaleMessages(initialLanguage),
    import('./SettingsWindowRoot.tsx'),
  ]).then(([, { SettingsWindowRoot }]) => {
    root.render(<SettingsWindowRoot />);
  });
} else {
  void Promise.all([
    loadLocaleMessages(initialLanguage),
    import('./App.tsx'),
  ]).then(([, { default: App }]) => {
    root.render(<App />);
  });
}
