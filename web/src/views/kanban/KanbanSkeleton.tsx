import { Skeleton } from '../../ui/Skeleton'

export function KanbanSkeleton() {
  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(16rem,1fr))] gap-3" aria-busy="true">
      {Array.from({ length: 12 }, (_, index) => (
        <div key={index} className="flex min-h-20 flex-col gap-2 rounded-lg border border-border bg-surface p-3">
          <Skeleton className="h-4 w-3/4" />
          <Skeleton className="h-3 w-1/2" />
          <Skeleton className="h-3 w-2/3" />
        </div>
      ))}
    </div>
  )
}
