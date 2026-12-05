import { useState } from 'react'
import { TextInput } from '../../../ui/TextInput'
import type { FieldWidgetProps } from './FieldWidgetProps'

const integerPattern = /^-?\d+$/
const decimalPattern = /^-?\d*(\.\d*)?$/

function storedText(value: FieldWidgetProps['value']): string {
  return typeof value === 'number' || typeof value === 'string' ? String(value) : ''
}

/**
 * Integer, float and monetary input. The typed text is kept while the input has focus so that
 * partial numbers such as "-" or "12." are not rewritten; monetary values stay decimal strings.
 */
export function NumberWidget({ inputId, field, value, required, invalid, placeholder, onChange }: FieldWidgetProps) {
  const [draft, setDraft] = useState<string | null>(null)
  const integer = field.type === 'integer'

  const handleChange = (text: string) => {
    const normalized = text.replace(',', '.').trim()
    setDraft(text)
    if (normalized === '') {
      onChange(false)
      return
    }
    if (!(integer ? integerPattern : decimalPattern).test(normalized) || normalized === '-' || normalized === '.') {
      return
    }
    if (field.type === 'monetary') {
      onChange(normalized)
    } else {
      onChange(integer ? Number.parseInt(normalized, 10) : Number.parseFloat(normalized))
    }
  }

  return (
    <TextInput
      id={inputId}
      inputMode={integer ? 'numeric' : 'decimal'}
      value={draft ?? storedText(value)}
      onChange={(event) => handleChange(event.target.value)}
      onBlur={() => setDraft(null)}
      aria-required={required}
      invalid={invalid}
      placeholder={placeholder}
      className="text-right tabular-nums"
    />
  )
}
