import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { AgentApprovalCard } from './AgentApprovalCard';
import { I18nProvider } from '../i18n/I18nContext';
import type { AgentPromptRequest } from '../engine/connections';

function createPermissionPrompt(
  overrides: Partial<AgentPromptRequest> = {}
): AgentPromptRequest {
  return {
    requestId: 'prompt-1',
    source: 'mcp_tool',
    clientName: 'Claude Desktop',
    clientExecutable: 'C:\\Program Files\\Claude\\claude.exe',
    isScriptRunner: false,
    signerLabel: 'Anthropic PBC (Verified)',
    kind: 'permission',
    title: 'clipboard_search',
    detail: 'Search recent clipboard items for project notes',
    commandPreview: 'clipboard_search --limit 5',
    remainingSec: 95,
    timeoutSec: 120,
    resolution: 'pending',
    mirroredToAndroid: true,
    ...overrides,
  };
}

describe('AgentApprovalCard', () => {
  it('renders empty state and calls onDismiss when closed', async () => {
    const user = userEvent.setup();
    const onDismiss = vi.fn();

    render(
      <I18nProvider language="en">
        <AgentApprovalCard prompt={null} onRespond={vi.fn()} onDismiss={onDismiss} />
      </I18nProvider>
    );

    expect(screen.getByTestId('notch-agent-empty')).toBeTruthy();
    await user.click(screen.getByRole('button'));
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it('renders active permission prompt and dispatches allow, always_allow, and deny actions', async () => {
    const user = userEvent.setup();
    const onRespond = vi.fn();

    render(
      <I18nProvider language="en">
        <AgentApprovalCard
          prompt={createPermissionPrompt({ remainingSec: 25 })}
          onRespond={onRespond}
          onDismiss={vi.fn()}
        />
      </I18nProvider>
    );

    expect(screen.getByTestId('notch-agent-approval-card')).toBeTruthy();
    expect(screen.getByText('Claude Desktop')).toBeTruthy();
    expect(screen.getByText('clipboard_search --limit 5')).toBeTruthy();
    expect(screen.getByTestId('notch-agent-countdown').textContent).toBe('0:25');

    await user.click(screen.getByTestId('notch-agent-allow-btn'));
    await user.click(screen.getByTestId('notch-agent-always-btn'));
    await user.click(screen.getByTestId('notch-agent-deny-btn'));

    expect(onRespond).toHaveBeenNthCalledWith(1, 'allow');
    expect(onRespond).toHaveBeenNthCalledWith(2, 'always_allow');
    expect(onRespond).toHaveBeenNthCalledWith(3, 'deny');
  });

  it('renders multi-choice options for choice prompts and reports selected choice', async () => {
    const user = userEvent.setup();
    const onRespond = vi.fn();

    render(
      <I18nProvider language="en">
        <AgentApprovalCard
          prompt={createPermissionPrompt({
            kind: 'choice',
            choices: ['Run tests', 'Lint only', 'Cancel'],
          })}
          onRespond={onRespond}
          onDismiss={vi.fn()}
        />
      </I18nProvider>
    );

    expect(screen.getByTestId('notch-agent-choice-group')).toBeTruthy();
    await user.click(screen.getByRole('button', { name: 'Lint only' }));
    expect(onRespond).toHaveBeenCalledWith('choice', 'Lint only');
  });
});
