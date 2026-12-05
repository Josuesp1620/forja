import type { HistoryEntry } from '../../core/api/types/historyEntry';

export interface HistoryDay {
  key: string;
  label: string;
  entries: HistoryEntry[];
}

/** Entries arrive newest first; consecutive entries of the same local day share a separator. */
export function groupHistoryByDay(entries: HistoryEntry[], dayLabel: (date: Date) => string): HistoryDay[] {
  const days: HistoryDay[] = [];
  for (const entry of entries) {
    const date = new Date(entry.date);
    const key = date.toDateString();
    const last = days.at(-1);
    if (last?.key === key) {
      last.entries.push(entry);
    } else {
      days.push({ key, label: dayLabel(date), entries: [entry] });
    }
  }
  return days;
}
