import { Mic, Play, RotateCcw } from 'lucide-react';
import {
  DEFAULT_QUICK_ACTION_SHORTCUTS,
  formatCameraVoiceShortcutLabel,
  QUICK_ACTION_SHORTCUT_DEFINITIONS,
  splitCameraVoiceShortcutKeys,
  type NotchQuickActionId,
} from '../../engine/shortcuts';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { SYSTEM_NAVIGATION_SHORTCUTS } from './types';
import { SectionGroup, SettingRow } from './ui';

interface ShortcutsRingTabProps {
  cameraVoiceShortcutKey: string;
  cameraVoiceListening: boolean;
  quickActionShortcuts?: Record<NotchQuickActionId, string>;
  recordingShortcutTarget: NotchQuickActionId | null;
  cameraShortcutLivePreview: string | null;
  onSetRecordingShortcutTarget: (
    next:
      | NotchQuickActionId
      | null
      | ((prev: NotchQuickActionId | null) => NotchQuickActionId | null)
  ) => void;
  onSetCameraShortcutLivePreview: (val: string | null) => void;
  onChangeCameraVoiceShortcutKey: (letter: string) => void;
  onTriggerCameraVoiceCommand: () => void;
  onChangeQuickActionShortcut?: (actionId: NotchQuickActionId, shortcut: string) => void;
  onResetQuickActionShortcuts?: () => void;
  onExecuteQuickAction?: (actionId: NotchQuickActionId) => void;
}

export function ShortcutsRingTab({
  cameraVoiceShortcutKey,
  cameraVoiceListening,
  quickActionShortcuts,
  recordingShortcutTarget,
  cameraShortcutLivePreview,
  onSetRecordingShortcutTarget,
  onSetCameraShortcutLivePreview,
  onChangeCameraVoiceShortcutKey,
  onTriggerCameraVoiceCommand,
  onChangeQuickActionShortcut,
  onResetQuickActionShortcuts,
  onExecuteQuickAction,
}: ShortcutsRingTabProps) {
  const { t } = useI18n();
  const activeQuickShortcuts: Record<NotchQuickActionId, string> = {
    ...DEFAULT_QUICK_ACTION_SHORTCUTS,
    ...(quickActionShortcuts ?? {}),
    camera_voice: formatCameraVoiceShortcutLabel(
      quickActionShortcuts?.camera_voice ?? cameraVoiceShortcutKey
    ),
  };

  return (
    <>
      <SectionGroup
        title={t('settings.shortcuts.title')}
        subtitle={t('settings.shortcuts.subtitle')}
        action={
          onResetQuickActionShortcuts && (
            <button
              type="button"
              data-testid="settings-reset-quick-shortcuts"
              onClick={() => {
                onSetRecordingShortcutTarget(null);
                onSetCameraShortcutLivePreview(null);
                onResetQuickActionShortcuts();
              }}
              className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white"
            >
              <RotateCcw className="h-3 w-3" />
              <span>{t('settings.shortcuts.resetAll')}</span>
            </button>
          )
        }
      >
        {QUICK_ACTION_SHORTCUT_DEFINITIONS.map((def) => {
          const currentShortcut = activeQuickShortcuts[def.id] ?? def.defaultShortcut;
          const isRecordingThis = recordingShortcutTarget === def.id;
          const isCustom = currentShortcut !== def.defaultShortcut;
          const isCameraVoice = def.id === 'camera_voice';
          const title = t(`settings.shortcuts.action.${def.id}.title` as TranslationKey);
          const desc = t(`settings.shortcuts.action.${def.id}.desc` as TranslationKey);

          return (
            <SettingRow key={def.id} title={title} description={desc}>
              <div className="flex items-center gap-2">
                {isCustom && (
                  <button
                    type="button"
                    data-testid={`quick-shortcut-reset-${def.id}`}
                    aria-label={t('settings.shortcuts.resetOneAria', {
                      shortcut: def.defaultShortcut,
                      title,
                    })}
                    title={t('settings.shortcuts.resetOneTitle', {
                      shortcut: def.defaultShortcut,
                    })}
                    onClick={() => {
                      if (isCameraVoice) {
                        onChangeCameraVoiceShortcutKey(def.defaultShortcut);
                      }
                      onChangeQuickActionShortcut?.(def.id, def.defaultShortcut);
                    }}
                    className="flex h-[32px] w-[32px] items-center justify-center rounded-[8px] border border-white/[0.10] bg-white/[0.03] text-zinc-400 transition-colors hover:bg-white/[0.09] hover:text-white"
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                  </button>
                )}

                <button
                  type="button"
                  data-testid={`quick-shortcut-recorder-${def.id}`}
                  data-recording-shortcut={isRecordingThis ? 'true' : 'false'}
                  aria-label={t('settings.shortcuts.recordAria', { title })}
                  title={t('settings.shortcuts.recordTitle')}
                  onClick={() => {
                    onSetRecordingShortcutTarget((prev) => (prev === def.id ? null : def.id));
                    onSetCameraShortcutLivePreview(null);
                  }}
                  onBlur={() => {
                    onSetRecordingShortcutTarget((prev) => (prev === def.id ? null : prev));
                    onSetCameraShortcutLivePreview(null);
                  }}
                  className={`inline-flex h-[34px] items-center gap-1.5 rounded-[8px] px-3 text-[12px] font-medium whitespace-nowrap transition-colors outline-none ${
                    isRecordingThis
                      ? 'border border-white/45 bg-white/[0.12] text-white'
                      : 'border border-white/[0.12] bg-[#141720] text-white hover:border-white/[0.24] hover:bg-[#191D28]'
                  }`}
                >
                  {isRecordingThis ? (
                    <span className="font-mono-tech text-[11.5px] font-semibold tracking-tight text-white">
                      {cameraShortcutLivePreview ?? t('settings.shortcuts.pressKeys')}
                    </span>
                  ) : (
                    <span className="inline-flex items-center gap-1">
                      {splitCameraVoiceShortcutKeys(currentShortcut).map((token, idx, arr) => (
                        <span key={`${token}-${idx}`} className="inline-flex items-center gap-1">
                          <kbd className="font-mono-tech inline-flex h-[22px] min-w-[22px] items-center justify-center rounded-[5px] border border-white/[0.14] bg-white/[0.06] px-1.5 text-[11px] font-semibold text-white">
                            {token}
                          </kbd>
                          {idx < arr.length - 1 && (
                            <span className="font-mono-tech text-[10.5px] text-zinc-400">+</span>
                          )}
                        </span>
                      ))}
                    </span>
                  )}
                </button>

                {isCameraVoice ? (
                  <button
                    type="button"
                    data-testid="settings-camera-voice-trigger"
                    onClick={onTriggerCameraVoiceCommand}
                    className={`inline-flex h-[34px] items-center gap-1.5 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors ${
                      cameraVoiceListening
                        ? 'bg-white font-semibold text-black'
                        : 'border border-white/[0.11] bg-white/[0.04] text-zinc-200 hover:bg-white/[0.10] hover:text-white'
                    }`}
                  >
                    <Mic className="h-3.5 w-3.5" />
                    <span>
                      {cameraVoiceListening
                        ? t('settings.shortcuts.listening')
                        : t('settings.shortcuts.activateVoice')}
                    </span>
                  </button>
                ) : (
                  onExecuteQuickAction && (
                    <button
                      type="button"
                      data-testid={`quick-shortcut-execute-${def.id}`}
                      onClick={() => onExecuteQuickAction(def.id)}
                      className="inline-flex h-[34px] items-center gap-1.5 rounded-[8px] border border-white/[0.11] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white"
                    >
                      <Play className="h-3 w-3" />
                      <span>{t('settings.shortcuts.testBtn')}</span>
                    </button>
                  )
                )}
              </div>
            </SettingRow>
          );
        })}
      </SectionGroup>

      <SectionGroup
        title={t('settings.shortcuts.nav.title')}
        subtitle={t('settings.shortcuts.nav.subtitle')}
      >
        {SYSTEM_NAVIGATION_SHORTCUTS.map((sc) => (
          <div key={sc.keys} className="flex items-center justify-between gap-8 py-4.5 text-[13px]">
            <span className="text-zinc-300">{t(sc.descKey)}</span>
            <kbd className="font-mono-tech shrink-0 rounded-[6px] border border-white/[0.12] bg-white/[0.06] px-2.5 py-1 text-[11.5px] font-medium text-zinc-200">
              {sc.keys}
            </kbd>
          </div>
        ))}
      </SectionGroup>
    </>
  );
}
