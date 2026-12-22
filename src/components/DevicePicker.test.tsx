import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { AudioDeviceSelector } from './DevicePicker';
import { I18nProvider } from '../i18n/I18nContext';
import type { MediaInputDeviceOption } from '../config/types';

const SAMPLE_DEVICES: MediaInputDeviceOption[] = [
  {
    deviceId: 'default',
    label: 'System Default Microphone',
    kind: 'audioinput',
    formFactor: 'system',
    hasPermissionLabel: true,
  },
  {
    deviceId: 'mic-int-1',
    label: 'Realtek Array Mic',
    kind: 'audioinput',
    formFactor: 'integrated',
    hasPermissionLabel: true,
  },
  {
    deviceId: 'mic-ext-1',
    label: 'Shure MV7 USB',
    kind: 'audioinput',
    formFactor: 'external',
    hasPermissionLabel: true,
  },
];

describe('AudioDeviceSelector', () => {
  it('filters devices by category, selects hardware device, and toggles mic test & DSP controls', async () => {
    const user = userEvent.setup();
    const onSelectDevice = vi.fn();
    const onToggleMic = vi.fn();
    const onRefreshDevices = vi.fn();
    const onChangeDsp = vi.fn();

    render(
      <I18nProvider language="en">
        <AudioDeviceSelector
          devices={SAMPLE_DEVICES}
          selectedDeviceId="default"
          micActive={false}
          refreshing={false}
          dsp={{
            noiseSuppression: true,
            echoCancellation: false,
            autoGainControl: true,
          }}
          readMicRmsRef={{ current: () => 0.25 }}
          onSelectDevice={onSelectDevice}
          onToggleMic={onToggleMic}
          onRefreshDevices={onRefreshDevices}
          onChangeDsp={onChangeDsp}
        />
      </I18nProvider>
    );

    expect(screen.getByTestId('advanced-audio-selector')).toBeTruthy();

    // Switch filter to external only
    await user.click(screen.getByTestId('audio-filter-external'));
    expect(screen.getByTestId('audio-device-option-mic-ext-1')).toBeTruthy();
    expect(screen.queryByTestId('audio-device-option-mic-int-1')).toBeNull();

    // Select external mic
    await user.click(screen.getByTestId('audio-device-option-mic-ext-1'));
    expect(onSelectDevice).toHaveBeenCalledWith('mic-ext-1');

    // Toggle mic test button
    await user.click(screen.getByTestId('audio-selector-test-mic'));
    expect(onToggleMic).toHaveBeenCalledTimes(1);

    // Toggle DSP echoCancellation switch
    await user.click(screen.getByTestId('audio-dsp-echoCancellation'));
    expect(onChangeDsp).toHaveBeenCalledWith({ echoCancellation: true });
  });

  it('shows empty state and triggers refresh when a category has no matching devices', async () => {
    const user = userEvent.setup();
    const onRefreshDevices = vi.fn();

    render(
      <I18nProvider language="en">
        <AudioDeviceSelector
          devices={[SAMPLE_DEVICES[0]]}
          selectedDeviceId="default"
          micActive={false}
          refreshing={false}
          dsp={{
            noiseSuppression: true,
            echoCancellation: true,
            autoGainControl: true,
          }}
          readMicRmsRef={{ current: () => 0 }}
          onSelectDevice={vi.fn()}
          onToggleMic={vi.fn()}
          onRefreshDevices={onRefreshDevices}
          onChangeDsp={vi.fn()}
        />
      </I18nProvider>
    );

    await user.click(screen.getByTestId('audio-filter-external'));
    expect(screen.getByTestId('audio-selector-empty')).toBeTruthy();

    await user.click(screen.getByTestId('audio-selector-empty').querySelector('button')!);
    expect(onRefreshDevices).toHaveBeenCalledTimes(1);
  });
});
