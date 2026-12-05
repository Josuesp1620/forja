import { classNames } from './classNames'

export function Skeleton({ className }: { className?: string }) {
  return <span aria-hidden="true" className={classNames('block animate-pulse rounded-sm bg-surface-muted', className)} />
}
