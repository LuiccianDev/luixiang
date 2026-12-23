import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { PerimeterTimerSvg } from './TimerRing';

describe('PerimeterTimerSvg', () => {
  it('hides timer SVG and emits idle status when timerMs is 0', () => {
    const onStatusChange = vi.fn();

    render(
      <PerimeterTimerSvg
        width={420}
        height={110}
        radius={24}
        timerMs={0}
        view="home"
        isHovering={false}
        forceHover={false}
        replaySignal={0}
        onStatusChange={onStatusChange}
      />
    );

    const svg = screen.getByTestId('perimeter-timer-svg');
    expect(svg.style.opacity).toBe('0');
    expect(onStatusChange).toHaveBeenCalledWith({ text: 'Timer: —', closed: false });
  });

  it('renders symmetric perimeter paths and emits countdown status when timerMs > 0', () => {
    const onStatusChange = vi.fn();

    const { rerender } = render(
      <PerimeterTimerSvg
        width={420}
        height={110}
        radius={24}
        isIsland={false}
        timerMs={4000}
        view="music"
        isHovering={false}
        forceHover={false}
        replaySignal={0}
        onStatusChange={onStatusChange}
      />
    );

    const svg = screen.getByTestId('perimeter-timer-svg');
    expect(svg.style.opacity).toBe('1');
    expect(svg.querySelectorAll('path')).toHaveLength(2);
    expect(onStatusChange).toHaveBeenCalledWith({ text: 'Timer: 4.0s', closed: false });

    // Switching to Island mode updates geometry without errors
    rerender(
      <PerimeterTimerSvg
        width={440}
        height={120}
        radius={26}
        isIsland={true}
        timerMs={4000}
        view="music"
        isHovering={true}
        forceHover={false}
        replaySignal={1}
        onStatusChange={onStatusChange}
      />
    );
    expect(svg.getAttribute('viewBox')).toBe('0 0 440.00 120.00');
  });
});
