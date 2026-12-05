import type { ServerRecord } from '../../core/api/types/recordValues';

/** A `crisol.grant` as the permission screens read it. */
export interface GrantRecord {
  id: number;
  name: string;
  model: string;
  effect: 'allow' | 'restrict' | 'deny';
  groupId: number | null;
  userId: number | null;
  operations: string[];
  scope: string;
  hasDomain: boolean;
  dateTo: string | null;
}

export const grantFields = [
  'name',
  'model',
  'effect',
  'group_id',
  'user_id',
  'operations',
  'scope',
  'domain',
  'date_to',
];

export function toGrantRecord(record: ServerRecord): GrantRecord {
  const link = (value: unknown): number | null =>
    Array.isArray(value) && typeof value[0] === 'number' ? value[0] : null;
  const text = (value: unknown): string => (typeof value === 'string' ? value : '');
  const effect = text(record['effect']);
  return {
    id: record.id,
    name: text(record['name']),
    model: text(record['model']),
    effect: effect === 'restrict' || effect === 'deny' ? effect : 'allow',
    groupId: link(record['group_id']),
    userId: link(record['user_id']),
    operations: text(record['operations'])
      .split(',')
      .map((operation) => operation.trim())
      .filter((operation) => operation !== ''),
    scope: text(record['scope']) || 'all',
    hasDomain: !['', '[]'].includes(text(record['domain']).trim()),
    dateTo: text(record['date_to']) || null,
  };
}

export function grantCovers(grant: GrantRecord, operation: string): boolean {
  return grant.operations.includes(operation) || grant.operations.includes('*');
}
