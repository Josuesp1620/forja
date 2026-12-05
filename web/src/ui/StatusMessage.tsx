import type { ReactNode } from 'react'
import { classNames } from './classNames'

type StatusTone = 'neutral' | 'danger'

/** Empty and error states: a quiet panel that sits where the content would be. */
export function StatusMessage({
  title,
  description,
  tone = 'neutral',
  action,
}: {
  title: string
  description?: string
  tone?: StatusTone
  action?: ReactNode
}) {
  return (
    <div
      role={tone === 'danger' ? 'alert' : 'status'}
      className={classNames(
        'flex flex-col items-start gap-2 rounded-lg border px-5 py-6',
        tone === 'danger' ? 'border-danger-soft bg-danger-soft' : 'border-border bg-surface',
      )}
    >
      <p className={classNames('text-lg font-semibold', tone === 'danger' ? 'text-danger' : 'text-ink')}>{title}</p>
      {description && <p className="text-ink-muted">{description}</p>}
      {action}
    </div>
  )
}
