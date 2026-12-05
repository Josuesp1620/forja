import type { ServerRecord } from '../../api/types'
import { classNames } from '../../ui/classNames'
import { KanbanCard } from './KanbanCard'
import type { KanbanCardField } from './KanbanCardField'

export function KanbanView({
  cardFields,
  records,
  stale,
  onOpenRecord,
}: {
  cardFields: KanbanCardField[]
  records: ServerRecord[]
  stale: boolean
  onOpenRecord: (recordId: number) => void
}) {
  return (
    <div className={classNames('grid grid-cols-[repeat(auto-fill,minmax(16rem,1fr))] gap-3 transition-opacity', stale && 'opacity-60')}>
      {records.map((record) => (
        <KanbanCard key={record.id} record={record} cardFields={cardFields} onOpen={() => onOpenRecord(record.id)} />
      ))}
    </div>
  )
}
