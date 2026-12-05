import { RecordAutocomplete } from './RecordAutocomplete'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function Many2oneWidget({ inputId, field, value, required, invalid, placeholder, onChange }: FieldWidgetProps) {
  const displayText = Array.isArray(value) && typeof value[1] === 'string' ? value[1] : ''
  if (!field.relation) {
    return <span className="text-ink">{displayText}</span>
  }
  return (
    <RecordAutocomplete
      inputId={inputId}
      relation={field.relation}
      displayText={displayText}
      required={required}
      invalid={invalid}
      placeholder={placeholder}
      onSelect={(record) => onChange(record)}
      onClear={() => onChange(false)}
    />
  )
}
