import { Skeleton } from '../ui/Skeleton'

/** Placeholder for an action page: breadcrumb, control panel and a table body. */
export function ContentSkeleton() {
  return (
    <div className="flex flex-col gap-4 p-4" aria-busy="true">
      <Skeleton className="h-6 w-48" />
      <div className="flex gap-2">
        <Skeleton className="h-8 w-20" />
        <Skeleton className="h-8 flex-1 sm:max-w-80" />
      </div>
      <div className="flex flex-col gap-2 rounded-lg border border-border bg-surface p-3">
        {Array.from({ length: 8 }, (_, index) => (
          <Skeleton key={index} className="h-5 w-full" />
        ))}
      </div>
    </div>
  )
}
