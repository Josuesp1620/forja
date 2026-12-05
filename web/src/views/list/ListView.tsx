import { useState } from 'react'
import type { ServerRecord } from '../../api/types'
import { classNames } from '../../ui/classNames'
import { isNumericFieldType } from '../format/fieldTypes'
import { FormattedValue } from '../format/FormattedValue'
import type { ListColumn } from './buildListColumns'
import { ListColumnToggler } from './ListColumnToggler'
import { ListHeaderCell } from './ListHeaderCell'

export function ListView({
  columns,
  records,
  order,
  stale,
  onSort,
  onOpenRecord,
}: {
  columns: ListColumn[]
  records: ServerRecord[]
  order: string
  stale: boolean
  onSort: (order: string) => void
  onOpenRecord: (recordId: number) => void
}) {
  const optionalColumns = columns.filter((column) => column.optional !== null)
  const [shownColumnNames, setShownColumnNames] = useState(
    () => new Set(optionalColumns.filter((column) => column.optional === 'show').map((column) => column.name)),
  )
  const visibleColumns = columns.filter((column) => column.optional === null || shownColumnNames.has(column.name))

  const toggleColumn = (columnName: string) => {
    setShownColumnNames((current) => {
      const next = new Set(current)
      if (next.has(columnName)) {
        next.delete(columnName)
      } else {
        next.add(columnName)
      }
      return next
    })
  }

  return (
    <div className={classNames('overflow-x-auto rounded-lg border border-border bg-surface transition-opacity', stale && 'opacity-60')}>
      <table className="w-full border-collapse text-base">
        <thead className="bg-surface-muted">
          <tr>
            {visibleColumns.map((column) => (
              <ListHeaderCell key={column.name} column={column} order={order} onSort={onSort} />
            ))}
            {optionalColumns.length > 0 && (
              <th scope="col" className="w-10 border-b border-border px-1 py-1">
                <ListColumnToggler optionalColumns={optionalColumns} shownColumnNames={shownColumnNames} onToggle={toggleColumn} />
              </th>
            )}
          </tr>
        </thead>
        <tbody>
          {records.map((record) => (
            <tr
              key={record.id}
              tabIndex={0}
              onClick={() => onOpenRecord(record.id)}
              onKeyDown={(event) => {
                if (event.key === 'Enter') {
                  onOpenRecord(record.id)
                }
              }}
              className="cursor-pointer border-b border-border last:border-b-0 hover:bg-surface-muted focus-visible:bg-accent-soft"
            >
              {visibleColumns.map((column) => (
                <td
                  key={column.name}
                  className={classNames(
                    'max-w-80 truncate px-3 py-2 text-ink',
                    isNumericFieldType(column.field.type) && 'text-right tabular-nums',
                  )}
                >
                  <FormattedValue value={record[column.name]} field={column.field} />
                </td>
              ))}
              {optionalColumns.length > 0 && <td />}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
