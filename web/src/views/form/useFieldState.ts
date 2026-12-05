import type { ArchElement } from '../../api/types'
import { fieldModifiers } from './fieldModifiers'
import { useFormContext } from './useFormContext'

/** Everything a `<field>` node needs to render; null when the field is unknown or not readable. */
export function useFieldState(element: ArchElement) {
  const formContext = useFormContext()
  const name = element.attrs.name
  const field = name ? formContext.fields[name] : undefined
  if (!name || !field) {
    return null
  }
  const modifiers = fieldModifiers(element, field, formContext.values)
  return {
    name,
    field,
    modifiers,
    label: element.attrs.string ?? field.string,
    inputId: `form-field-${name}`,
    value: formContext.values[name],
    invalid: formContext.invalidFieldNames.has(name),
    onChange: (value: Parameters<typeof formContext.setFieldValue>[1]) => formContext.setFieldValue(name, value),
  }
}
