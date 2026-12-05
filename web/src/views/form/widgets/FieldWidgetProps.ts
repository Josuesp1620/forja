import type { FieldDescription, FieldValue } from '../../../api/types'

export interface FieldWidgetProps {
  inputId: string
  fieldName: string
  field: FieldDescription
  value: FieldValue | undefined
  readonly: boolean
  required: boolean
  invalid: boolean
  placeholder?: string
  onChange: (value: FieldValue) => void
}
