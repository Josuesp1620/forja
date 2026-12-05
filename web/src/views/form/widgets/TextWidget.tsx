import { TextArea } from '../../../ui/TextArea'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function TextWidget({ inputId, value, required, invalid, placeholder, onChange }: FieldWidgetProps) {
  return (
    <TextArea
      id={inputId}
      value={typeof value === 'string' ? value : ''}
      onChange={(event) => onChange(event.target.value === '' ? false : event.target.value)}
      aria-required={required}
      invalid={invalid}
      placeholder={placeholder}
    />
  )
}
