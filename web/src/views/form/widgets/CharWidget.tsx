import { TextInput } from '../../../ui/TextInput'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function CharWidget({ inputId, value, required, invalid, placeholder, onChange }: FieldWidgetProps) {
  return (
    <TextInput
      id={inputId}
      value={typeof value === 'string' ? value : ''}
      onChange={(event) => onChange(event.target.value === '' ? false : event.target.value)}
      aria-required={required}
      invalid={invalid}
      placeholder={placeholder}
    />
  )
}
