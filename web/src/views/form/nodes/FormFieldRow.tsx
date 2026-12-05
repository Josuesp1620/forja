import type { ArchElement } from '../../../api/types'
import { classNames } from '../../../ui/classNames'
import { useFieldState } from '../useFieldState'
import { FormFieldNode } from './FormFieldNode'

/** A field inside a group: its label in the first column, the input in the second. */
export function FormFieldRow({ element }: { element: ArchElement }) {
  const fieldState = useFieldState(element)
  if (!fieldState || fieldState.modifiers.invisible) {
    return null
  }
  if (element.attrs.nolabel === '1' || fieldState.field.type === 'one2many') {
    return (
      <div className="pt-1 sm:col-span-2">
        <FormFieldNode element={element} />
      </div>
    )
  }
  return (
    <>
      <label
        htmlFor={fieldState.inputId}
        title={fieldState.field.help}
        className={classNames(
          'pt-2 font-medium sm:pt-1.5',
          fieldState.invalid ? 'text-danger' : 'text-ink',
          fieldState.modifiers.required && !fieldState.modifiers.readonly && 'after:ml-0.5 after:text-danger after:content-["*"]',
        )}
      >
        {fieldState.label}
      </label>
      <div className="min-w-0">
        <FormFieldNode element={element} />
      </div>
    </>
  )
}
