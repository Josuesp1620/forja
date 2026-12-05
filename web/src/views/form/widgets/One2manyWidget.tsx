import { useTranslation } from 'react-i18next'
import { useReadRecords } from '../../../hooks/useReadRecords'
import { Skeleton } from '../../../ui/Skeleton'
import type { FieldWidgetProps } from './FieldWidgetProps'
import { relatedIds, relatedNames } from './relatedNames'

const nameFields = ['name']

/** Read-only for now: lines are listed by name; editing them comes with inline list editing. */
export function One2manyWidget({ field, value }: FieldWidgetProps) {
  const { t } = useTranslation()
  const ids = relatedIds(value)
  const namesQuery = useReadRecords(field.relation ?? '', ids, nameFields, Boolean(field.relation))

  return (
    <div className="overflow-hidden rounded-md border border-border">
      <div className="flex items-center justify-between border-b border-border bg-surface-muted px-3 py-1.5 text-sm text-ink-muted">
        <span className="font-medium">{field.string}</span>
        <span>{t('values.recordCount', { count: ids.length })}</span>
      </div>
      {ids.length === 0 ? (
        <p className="px-3 py-3 text-ink-subtle">{t('values.none')}</p>
      ) : (
        <table className="w-full text-base">
          <tbody>
            {namesQuery.isPending
              ? ids.slice(0, 5).map((id) => (
                  <tr key={id} className="border-b border-border last:border-b-0">
                    <td className="px-3 py-1.5">
                      <Skeleton className="h-4 w-1/2" />
                    </td>
                  </tr>
                ))
              : relatedNames(ids, namesQuery.data).map(([id, name]) => (
                  <tr key={id} className="border-b border-border last:border-b-0">
                    <td className="truncate px-3 py-1.5 text-ink">{name}</td>
                  </tr>
                ))}
          </tbody>
        </table>
      )}
    </div>
  )
}
