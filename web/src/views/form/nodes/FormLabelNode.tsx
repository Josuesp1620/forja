import type { ArchElement } from '../../../api/types'
import { useFormContext } from '../useFormContext'

export function FormLabelNode({ element }: { element: ArchElement }) {
  const { fields } = useFormContext()
  const targetName = element.attrs.for
  const text = element.attrs.string ?? (targetName ? fields[targetName]?.string : undefined) ?? ''
  return (
    <label htmlFor={targetName ? `form-field-${targetName}` : undefined} className="font-medium text-ink">
      {text}
    </label>
  )
}
