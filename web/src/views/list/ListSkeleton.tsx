import { Skeleton } from '../../ui/Skeleton'

export function ListSkeleton({ columnCount = 4 }: { columnCount?: number }) {
  return (
    <div className="overflow-hidden rounded-lg border border-border bg-surface" aria-busy="true">
      <div className="flex gap-6 border-b border-border px-3 py-2.5">
        {Array.from({ length: columnCount }, (_, index) => (
          <Skeleton key={index} className="h-4 flex-1" />
        ))}
      </div>
      {Array.from({ length: 10 }, (_, rowIndex) => (
        <div key={rowIndex} className="flex gap-6 border-b border-border px-3 py-2.5 last:border-b-0">
          {Array.from({ length: columnCount }, (_, index) => (
            <Skeleton key={index} className="h-4 flex-1" />
          ))}
        </div>
      ))}
    </div>
  )
}
