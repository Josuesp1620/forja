import { Skeleton } from '../../ui/Skeleton'

export function FormSkeleton() {
  return (
    <div className="flex flex-col gap-3 p-3 sm:p-4" aria-busy="true">
      <Skeleton className="h-6 w-56" />
      <div className="flex gap-2">
        <Skeleton className="h-8 w-20" />
        <Skeleton className="h-8 w-20" />
      </div>
      <div className="mx-auto flex w-full max-w-5xl flex-col gap-5 rounded-lg border border-border bg-surface p-4 sm:p-6">
        <Skeleton className="h-8 w-2/3" />
        <div className="grid gap-x-8 gap-y-3 lg:grid-cols-2">
          {Array.from({ length: 8 }, (_, index) => (
            <div key={index} className="flex items-center gap-3">
              <Skeleton className="h-4 w-28" />
              <Skeleton className="h-8 flex-1" />
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
