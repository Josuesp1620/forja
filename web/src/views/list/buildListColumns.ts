import type { ArchElement, FieldDescription, FieldDescriptions } from '../../api/types'
import { evaluateModifier } from '../../expressions/evaluateExpression'
import { childElements } from '../common/archQueries'

export interface ListColumn {
  name: string
  label: string
  field: FieldDescription
  optional: 'show' | 'hide' | null
}

export function buildListColumns(listArch: ArchElement, fields: FieldDescriptions): ListColumn[] {
  const columns: ListColumn[] = []
  for (const element of childElements(listArch)) {
    const name = element.attrs.name
    const field = name ? fields[name] : undefined
    if (element.tag !== 'field' || !name || !field) {
      continue
    }
    if (evaluateModifier(element.attrs.column_invisible, {})) {
      continue
    }
    const optional = element.attrs.optional === 'hide' || element.attrs.optional === 'show' ? element.attrs.optional : null
    columns.push({ name, label: element.attrs.string ?? field.string, field, optional })
  }
  return columns
}
