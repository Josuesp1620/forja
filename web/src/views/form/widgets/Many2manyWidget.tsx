import { useTranslation } from 'react-i18next'
import { useReadRecords } from '../../../hooks/useReadRecords'
import { Icon } from '../../../ui/Icon'
import { Skeleton } from '../../../ui/Skeleton'
import type { FieldWidgetProps } from './FieldWidgetProps'
import { RecordAutocomplete } from './RecordAutocomplete'
import { relatedIds, relatedNames } from './relatedNames'

const nameFields = ['name']

export function Many2manyWidget({ inputId, field, value, readonly, required, invalid, onChange }: FieldWidgetProps) {
  const { t } = useTranslation()
  const ids = relatedIds(value)
  const namesQuery = useReadRecords(field.relation ?? '', ids, nameFields, Boolean(field.relation))

  return (
    <div className="flex flex-col gap-1.5">
      {ids.length > 0 && (
        <ul className="flex flex-wrap gap-1.5">
          {namesQuery.isPending
            ? ids.map((id) => (
                <li key={id}>
                  <Skeleton className="h-6 w-20 rounded-full" />
                </li>
              ))
            : relatedNames(ids, namesQuery.data).map(([id, name]) => (
                <li key={id} className="flex h-6 items-center gap-1 rounded-full bg-accent-soft px-2.5 text-sm text-accent">
                  {name}
                  {!readonly && (
                    <button
                      type="button"
                      onClick={() => onChange(ids.filter((existingId) => existingId !== id))}
                      aria-label={t('many2many.remove', { name })}
                      className="-mr-1 rounded-full p-0.5 hover:bg-surface"
                    >
                      <Icon name="close" className="size-3" />
                    </button>
                  )}
                </li>
              ))}
        </ul>
      )}
      {!readonly && field.relation && (
        <RecordAutocomplete
          inputId={inputId}
          relation={field.relation}
          displayText=""
          excludedIds={ids}
          required={required}
          invalid={invalid}
          placeholder={t('many2many.add')}
          onSelect={([id]) => onChange([...ids, id])}
        />
      )}
      {readonly && ids.length === 0 && <span className="text-ink-subtle">{t('values.none')}</span>}
    </div>
  )
}
