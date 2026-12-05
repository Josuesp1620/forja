import type { ArchElement, FieldDescription, RecordValues } from '../../api/types'
import { evaluateModifier } from '../../expressions/evaluateExpression'

export interface FieldModifiers {
  invisible: boolean
  readonly: boolean
  required: boolean
}

/** View attributes evaluated on the edited values, combined with the field's own metadata. */
export function fieldModifiers(element: ArchElement, field: FieldDescription, values: RecordValues): FieldModifiers {
  return {
    invisible: evaluateModifier(element.attrs.invisible, values),
    readonly: Boolean(field.readonly) || evaluateModifier(element.attrs.readonly, values),
    required: Boolean(field.required) || evaluateModifier(element.attrs.required, values),
  }
}
