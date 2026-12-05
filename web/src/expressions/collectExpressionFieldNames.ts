import type { ArchElement } from '../api/types'

const modifierAttributes = ['invisible', 'readonly', 'required', 'column_invisible']

function fieldNamesIn(expression: unknown, names: Set<string>): void {
  if (typeof expression !== 'object' || expression === null) {
    return
  }
  if ('field' in expression && typeof expression.field === 'string') {
    names.add(expression.field)
  }
  for (const nested of Object.values(expression)) {
    fieldNamesIn(nested, names)
  }
}

/** Fields that modifiers read, so they can be fetched even when the view does not show them. */
export function collectExpressionFieldNames(element: ArchElement, names = new Set<string>()): Set<string> {
  for (const attribute of modifierAttributes) {
    const source = element.attrs[attribute]
    if (source) {
      try {
        fieldNamesIn(JSON.parse(source), names)
      } catch {
        // An unreadable modifier evaluates to false and needs no field.
      }
    }
  }
  for (const child of element.children) {
    if ('tag' in child) {
      collectExpressionFieldNames(child, names)
    }
  }
  return names
}
