import { useTranslation } from 'react-i18next'
import type { ServerRecord } from '../../api/types'
import { useLocaleTag } from '../../hooks/useLocaleTag'
import { formatFieldText } from '../format/formatFieldText'
import type { KanbanCardField } from './KanbanCardField'

export function KanbanCard({
  record,
  cardFields,
  onOpen,
}: {
  record: ServerRecord
  cardFields: KanbanCardField[]
  onOpen: () => void
}) {
  const { t } = useTranslation()
  const localeTag = useLocaleTag()
  const [titleField, ...detailFields] = cardFields
  const title = titleField ? formatFieldText(record[titleField.name], titleField.field, localeTag, t) : ''

  const detailLines = detailFields
    .map((cardField) => {
      if (cardField.field.type === 'boolean') {
        return record[cardField.name] ? cardField.field.string : ''
      }
      return formatFieldText(record[cardField.name], cardField.field, localeTag, t)
    })
    .filter((line) => line !== '')

  return (
    <button
      type="button"
      onClick={onOpen}
      className="flex min-h-20 flex-col items-start gap-1 rounded-lg border border-border bg-surface p-3 text-left hover:border-border-strong hover:shadow-raised"
    >
      <span className="w-full truncate font-semibold text-ink">{title || `#${record.id}`}</span>
      {detailLines.map((line, index) => (
        <span key={index} className="w-full truncate text-sm text-ink-muted">
          {line}
        </span>
      ))}
    </button>
  )
}
