import type { ComponentType } from 'react'
import { FormattedValue } from '../../format/FormattedValue'
import { BooleanWidget } from './BooleanWidget'
import { CharWidget } from './CharWidget'
import { DatetimeWidget } from './DatetimeWidget'
import { DateWidget } from './DateWidget'
import type { FieldWidgetProps } from './FieldWidgetProps'
import { Many2manyWidget } from './Many2manyWidget'
import { Many2oneWidget } from './Many2oneWidget'
import { NumberWidget } from './NumberWidget'
import { One2manyWidget } from './One2manyWidget'
import { SelectionWidget } from './SelectionWidget'
import { TextWidget } from './TextWidget'

const widgetsByFieldType: Record<string, ComponentType<FieldWidgetProps>> = {
  char: CharWidget,
  text: TextWidget,
  html: TextWidget,
  boolean: BooleanWidget,
  integer: NumberWidget,
  float: NumberWidget,
  monetary: NumberWidget,
  date: DateWidget,
  datetime: DatetimeWidget,
  selection: SelectionWidget,
  many2one: Many2oneWidget,
  many2many: Many2manyWidget,
  one2many: One2manyWidget,
}

/** Field types whose widget renders its own read-only state. */
const selfReadonlyFieldTypes = new Set(['boolean', 'many2many', 'one2many'])

export function FieldWidget(props: FieldWidgetProps) {
  const fieldType = props.field.type
  if (props.readonly && !selfReadonlyFieldTypes.has(fieldType)) {
    return (
      <span id={props.inputId} className="flex min-h-8 items-center break-words text-ink">
        <FormattedValue value={props.value} field={props.field} />
      </span>
    )
  }
  const Widget = widgetsByFieldType[fieldType] ?? CharWidget
  return <Widget {...props} />
}
