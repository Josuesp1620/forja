import type { ArchElement, FieldDescriptions, RecordValues } from '../../api/types'
import { evaluateModifier } from '../../expressions/evaluateExpression'
import { childElements } from '../common/archQueries'
import { fieldModifiers } from './fieldModifiers'
import { isEmptyValue } from './isEmptyValue'

/** Names of visible, editable, required fields that are still empty; hidden branches are skipped. */
export function collectMissingRequiredFields(element: ArchElement, fields: FieldDescriptions, values: RecordValues): string[] {
  if (evaluateModifier(element.attrs.invisible, values)) {
    return []
  }
  if (element.tag === 'field') {
    const name = element.attrs.name
    const field = name ? fields[name] : undefined
    if (!name || !field || field.type === 'boolean') {
      return []
    }
    const modifiers = fieldModifiers(element, field, values)
    return modifiers.required && !modifiers.readonly && isEmptyValue(values[name]) ? [name] : []
  }
  return childElements(element).flatMap((child) => collectMissingRequiredFields(child, fields, values))
}
