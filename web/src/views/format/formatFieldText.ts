import type { TFunction } from 'i18next'
import type { FieldDescription, FieldValue } from '../../api/types'

function formatDecimal(value: FieldValue, localeTag: string): string {
  const number = typeof value === 'number' ? value : Number(value)
  if (Number.isNaN(number)) {
    return String(value)
  }
  return number.toLocaleString(localeTag, { minimumFractionDigits: 2, maximumFractionDigits: 2 })
}

/** Text of a stored value as lists, cards and read-only form fields show it. Empty values give "". */
export function formatFieldText(value: FieldValue | undefined, field: FieldDescription, localeTag: string, t: TFunction): string {
  if (field.type === 'boolean') {
    return value ? t('common.yes') : t('common.no')
  }
  if (field.type === 'one2many' || field.type === 'many2many') {
    return Array.isArray(value) && value.length > 0 ? t('values.recordCount', { count: value.length }) : ''
  }
  if (value === undefined || value === null || value === false || value === '') {
    return ''
  }
  switch (field.type) {
    case 'many2one':
      return Array.isArray(value) ? String(value[1]) : String(value)
    case 'selection':
      return field.selection?.find(([key]) => key === value)?.[1] ?? String(value)
    case 'float':
    case 'monetary':
      return formatDecimal(value, localeTag)
    case 'integer':
      return typeof value === 'number' ? value.toLocaleString(localeTag) : String(value)
    case 'date':
      return new Date(`${String(value)}T00:00:00Z`).toLocaleDateString(localeTag, { timeZone: 'UTC' })
    case 'datetime':
      return new Date(String(value)).toLocaleString(localeTag, { dateStyle: 'short', timeStyle: 'short' })
    default:
      return String(value)
  }
}
