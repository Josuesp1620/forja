import type { FieldValue, ServerRecord } from '../../../api/types'

/** Display name of each related id, falling back to "#id" while unread or nameless. */
export function relatedNames(ids: number[], records: ServerRecord[] | undefined): [number, string][] {
  const namesById = new Map((records ?? []).map((record) => [record.id, typeof record.name === 'string' ? record.name : '']))
  return ids.map((id) => [id, namesById.get(id) || `#${id}`])
}

/** Ids held by a one2many or many2many value. */
export function relatedIds(value: FieldValue | undefined): number[] {
  if (!Array.isArray(value)) {
    return []
  }
  return (value as unknown[]).filter((item): item is number => typeof item === 'number')
}
