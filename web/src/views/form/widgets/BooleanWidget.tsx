import { Checkbox } from '../../../ui/Checkbox'
import type { FieldWidgetProps } from './FieldWidgetProps'

export function BooleanWidget({ inputId, value, readonly, onChange }: FieldWidgetProps) {
  return (
    <span className="flex h-8 items-center">
      <Checkbox id={inputId} checked={Boolean(value)} disabled={readonly} onChange={(event) => onChange(event.target.checked)} />
    </span>
  )
}
