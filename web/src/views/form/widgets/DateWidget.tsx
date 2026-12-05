import { TextInput } from '../../../ui/TextInput'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function DateWidget({ inputId, value, required, invalid, onChange }: FieldWidgetProps) {
  return (
    <TextInput
      id={inputId}
      type="date"
      value={typeof value === 'string' ? value : ''}
      onChange={(event) => onChange(event.target.value === '' ? false : event.target.value)}
      aria-required={required}
      invalid={invalid}
      className="sm:max-w-48"
    />
  )
}
