import type { ArchElement } from '../../../api/types'
import { useFieldState } from '../useFieldState'
import { useFormContext } from '../useFormContext'
import { FieldWidget } from '../widgets/FieldWidget'
import { StatusbarWidget } from '../widgets/StatusbarWidget'

export function FormFieldNode({ element }: { element: ArchElement }) {
  const fieldState = useFieldState(element)
  const { busy } = useFormContext()
  if (!fieldState || fieldState.modifiers.invisible) {
    return null
  }
  const widgetProps = {
    inputId: fieldState.inputId,
    fieldName: fieldState.name,
    field: fieldState.field,
    value: fieldState.value,
    readonly: fieldState.modifiers.readonly,
    required: fieldState.modifiers.required,
    invalid: fieldState.invalid,
    placeholder: element.attrs.placeholder,
    onChange: fieldState.onChange,
  }
  if (element.attrs.widget === 'statusbar') {
    const clickable = (element.attrs.options ?? '').includes('clickable')
    return <StatusbarWidget {...widgetProps} readonly={widgetProps.readonly || busy} clickable={clickable} />
  }
  return <FieldWidget {...widgetProps} />
}
