import type { ServerRecord } from '../../core/api/types/recordValues';

export type FieldAccessLevel = 'hidden' | 'readonly' | 'editable';

/** A `crisol.field.access` as the field matrix reads it. */
export interface FieldAccessEntry {
  id: number;
  field: string;
  groupId: number | null;
  userId: number | null;
  level: FieldAccessLevel;
}

export function toFieldAccessEntry(record: ServerRecord): FieldAccessEntry {
  const link = (value: unknown): number | null =>
    Array.isArray(value) && typeof value[0] === 'number' ? value[0] : null;
  const level = record['level'];
  return {
    id: record.id,
    field: typeof record['field'] === 'string' ? record['field'] : '',
    groupId: link(record['group_id']),
    userId: link(record['user_id']),
    level: level === 'readonly' || level === 'editable' ? level : 'hidden',
  };
}
