import { useTranslation } from 'react-i18next'
import { classNames } from '../../../ui/classNames'
import type { FieldWidgetProps } from './FieldWidgetProps'

/** Selection shown as steps; clicking a step only works when the view marks it clickable. */
export function StatusbarWidget({ field, value, readonly, onChange, clickable }: FieldWidgetProps & { clickable: boolean }) {
  const { t } = useTranslation()
  const steps: [string, string][] =
    field.type === 'selection'
      ? (field.selection ?? [])
      : Array.isArray(value) && typeof value[1] === 'string'
        ? [[String(value[0]), value[1]]]
        : []
  const currentKey = Array.isArray(value) ? String(value[0]) : value

  return (
    <ol aria-label={field.string || t('form.status')} className="flex flex-wrap overflow-hidden rounded-md border border-border-strong">
      {steps.map(([key, label]) => {
        const current = key === currentKey
        const interactive = clickable && !readonly && !current && field.type === 'selection'
        return (
          <li key={key} className="border-r border-border-strong last:border-r-0">
            <button
              type="button"
              disabled={!interactive}
              aria-current={current ? 'step' : undefined}
              onClick={() => onChange(key)}
              className={classNames(
                'h-7 px-3 text-sm whitespace-nowrap',
                current ? 'bg-accent font-medium text-on-accent' : 'bg-surface text-ink-muted',
                interactive && 'hover:bg-surface-muted hover:text-ink',
              )}
            >
              {label}
            </button>
          </li>
        )
      })}
    </ol>
  )
}
