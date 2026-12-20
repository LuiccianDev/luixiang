import { useEffect, useMemo, useState } from 'react';

export interface ClockState {
  nowDate: Date;
  todayLocalDateKey: string;
  dateStr: string;
  clockStr: string;
}

export function useClock(intlLocale: string): ClockState {
  const [nowDate, setNowDate] = useState(() => new Date());

  useEffect(() => {
    const id = window.setInterval(() => setNowDate(new Date()), 15000);
    return () => window.clearInterval(id);
  }, []);

  return useMemo(() => {
    const todayLocalDateKey = `${nowDate.getFullYear()}-${String(nowDate.getMonth() + 1).padStart(2, '0')}-${String(nowDate.getDate()).padStart(2, '0')}`;
    const dateStr = nowDate.toLocaleDateString(intlLocale, {
      weekday: 'short',
      day: 'numeric',
      month: 'short',
      year: 'numeric',
    });
    const clockStr = nowDate.toLocaleTimeString(intlLocale, {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    });
    return { nowDate, todayLocalDateKey, dateStr, clockStr };
  }, [nowDate, intlLocale]);
}
