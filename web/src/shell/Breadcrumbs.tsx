import { useTranslation } from 'react-i18next'
import { Link } from 'react-router-dom'

export interface Breadcrumb {
  label: string
  to?: string
  state?: unknown
}

export function Breadcrumbs({ items }: { items: Breadcrumb[] }) {
  const { t } = useTranslation()
  return (
    <nav aria-label={t('shell.breadcrumbs')} className="min-w-0">
      <ol className="flex min-w-0 items-center gap-1.5 text-lg">
        {items.map((item, index) => {
          const isLast = index === items.length - 1
          return (
            <li key={`${index}-${item.label}`} className="flex min-w-0 items-center gap-1.5">
              {index > 0 && <span className="text-ink-subtle" aria-hidden="true">/</span>}
              {item.to && !isLast ? (
                <Link to={item.to} state={item.state} className="truncate text-accent hover:underline">
                  {item.label}
                </Link>
              ) : (
                <span
                  className={isLast ? 'truncate font-semibold text-ink' : 'truncate text-ink-muted'}
                  aria-current={isLast ? 'page' : undefined}
                >
                  {item.label}
                </span>
              )}
            </li>
          )
        })}
      </ol>
    </nav>
  )
}
