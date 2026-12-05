import { classNames } from './classNames'

export function inputClassName(invalid = false, extra?: string): string {
  return classNames(
    'block w-full min-w-0 rounded-md border bg-surface px-2.5 py-1.5 text-ink placeholder:text-ink-subtle',
    'focus:border-accent focus:outline-none focus-visible:outline-none focus:ring-2 focus:ring-accent-soft',
    'disabled:bg-surface-muted disabled:text-ink-muted read-only:bg-surface-muted',
    invalid ? 'border-danger' : 'border-border-strong',
    extra,
  )
}
