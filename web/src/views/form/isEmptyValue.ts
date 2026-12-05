import type { FieldValue } from '../../api/types'

export function isEmptyValue(value: FieldValue | undefined): boolean {
  return value === undefined || value === null || value === false || value === '' || (Array.isArray(value) && value.length === 0)
}
