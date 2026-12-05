import { SelectInput } from '../../../ui/SelectInput'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function SelectionWidget({ inputId, field, value, required, invalid, onChange }: FieldWidgetProps) {
  return (
    <SelectInput
      id={inputId}
      value={typeof value === 'string' ? value : ''}
      onChange={(event) => onChange(event.target.value === '' ? false : event.target.value)}
      aria-required={required}
      invalid={invalid}
    >
      <option value="" />
      {(field.selection ?? []).map(([key, label]) => (
        <option key={key} value={key}>
          {label}
        </option>
      ))}
    </SelectInput>
  )
}
