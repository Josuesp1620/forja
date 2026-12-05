import { useTranslation } from 'react-i18next'
import { classNames } from '../../ui/classNames'
import { Icon } from '../../ui/Icon'
import { isMultiRelationFieldType, isNumericFieldType } from '../format/fieldTypes'
import type { ListColumn } from './buildListColumns'

export function ListHeaderCell({
  column,
  order,
  onSort,
}: {
  column: ListColumn
  order: string
  onSort: (order: string) => void
}) {
  const { t } = useTranslation()
  const [orderField, orderDirection] = order.split(' ')
  const sortedHere = orderField === column.name
  const descending = sortedHere && orderDirection?.toLowerCase() === 'desc'
  const numeric = isNumericFieldType(column.field.type)
  const sortable = !isMultiRelationFieldType(column.field.type)

  return (
    <th
      scope="col"
      aria-sort={sortedHere ? (descending ? 'descending' : 'ascending') : undefined}
      className={classNames('border-b border-border px-3 py-2 font-semibold text-ink-muted whitespace-nowrap', numeric ? 'text-right' : 'text-left')}
    >
      {sortable ? (
        <button
          type="button"
          onClick={() => onSort(sortedHere && !descending ? `${column.name} desc` : column.name)}
          title={t('list.sortBy', { column: column.label })}
          className={classNames('inline-flex items-center gap-1 rounded-sm hover:text-ink', numeric && 'flex-row-reverse')}
        >
          {column.label}
          {sortedHere && <Icon name={descending ? 'arrowDown' : 'arrowUp'} className="size-3.5 text-accent" />}
        </button>
      ) : (
        column.label
      )}
    </th>
  )
}
