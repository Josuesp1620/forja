import { TextInput } from '../../../ui/TextInput'
import type { FieldWidgetProps } from './FieldWidgetProps'

function twoDigits(number: number): string {
  return String(number).padStart(2, '0')
}

/** The server speaks RFC 3339 UTC; the input edits in the browser's local time. */
function toLocalInputValue(value: FieldWidgetProps['value']): string {
  if (typeof value !== 'string' || value === '') {
    return ''
  }
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) {
    return ''
  }
  return `${date.getFullYear()}-${twoDigits(date.getMonth() + 1)}-${twoDigits(date.getDate())}T${twoDigits(date.getHours())}:${twoDigits(date.getMinutes())}`
}

function toUtcValue(localValue: string): string | false {
  const date = new Date(localValue)
  return Number.isNaN(date.getTime()) ? false : date.toISOString().replace(/\.\d{3}Z$/, 'Z')
}

export function DatetimeWidget({ inputId, value, required, invalid, onChange }: FieldWidgetProps) {
  return (
    <TextInput
      id={inputId}
      type="datetime-local"
      value={toLocalInputValue(value)}
      onChange={(event) => onChange(event.target.value === '' ? false : toUtcValue(event.target.value))}
      aria-required={required}
      invalid={invalid}
      className="sm:max-w-60"
    />
  )
}
