import type { Many2oneValue } from './recordValues';

export interface TrackedChange {
  field: string;
  label: string;
  old: string | false;
  new: string | false;
}

export interface HistoryEntry {
  id: number;
  date: string;
  user: Many2oneValue | false;
  operation: string;
  method: string | false;
  changes: TrackedChange[];
}
