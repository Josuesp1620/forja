import { Skeleton } from '../ui/Skeleton'
import { ContentSkeleton } from './ContentSkeleton'

export function ShellSkeleton() {
  return (
    <div className="flex h-dvh flex-col" aria-busy="true">
      <div className="flex h-12 shrink-0 items-center gap-3 border-b border-border bg-surface px-4">
        <Skeleton className="h-5 w-16" />
        <span className="flex-1" />
        <Skeleton className="h-4 w-28" />
        <Skeleton className="size-7 rounded-full" />
      </div>
      <div className="flex min-h-0 flex-1">
        <div className="hidden w-60 shrink-0 flex-col gap-3 border-r border-border bg-surface p-4 md:flex">
          <Skeleton className="h-3 w-20" />
          <Skeleton className="h-6 w-full" />
          <Skeleton className="h-6 w-full" />
          <Skeleton className="mt-3 h-3 w-24" />
          <Skeleton className="h-6 w-full" />
        </div>
        <div className="min-w-0 flex-1">
          <ContentSkeleton />
        </div>
      </div>
    </div>
  )
}
