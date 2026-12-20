import { createRoot } from 'react-dom/client';
import '@fontsource-variable/plus-jakarta-sans';
import '@fontsource-variable/jetbrains-mono';
import { isNativeDesktop } from './engine/nativeIpc.ts';
import { parseSettingsWindowParams } from './engine/settingsBridge.ts';
import './index.css';

if (isNativeDesktop()) {
  document.documentElement.dataset.nativeDesktop = 'true';
}

const { isStandalone } = parseSettingsWindowParams(window.location.search);
const root = createRoot(document.getElementById('root')!);

if (isStandalone) {
  void import('./SettingsWindowRoot.tsx').then(({ SettingsWindowRoot }) => {
    root.render(<SettingsWindowRoot />);
  });
} else {
  void import('./App.tsx').then(({ default: App }) => {
    root.render(<App />);
  });
}
