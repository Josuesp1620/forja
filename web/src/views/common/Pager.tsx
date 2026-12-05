import { useTranslation } from 'react-i18next'
import { Button } from '../../ui/Button'

export function Pager({
  offset,
  limit,
  total,
  onChange,
}: {
  offset: number
  limit: number
  total: number
  onChange: (offset: number) => void
}) {
  const { t } = useTranslation()
  if (total === 0) {
    return null
  }
  const lastShown = Math.min(offset + limit, total)

  return (
    <div className="flex items-center gap-1">
      <span className="px-1 whitespace-nowrap text-ink-muted tabular-nums">
        {t('pager.range', { first: offset + 1, last: lastShown, total })}
      </span>
      <Button variant="ghost" icon="chevronLeft" iconOnly disabled={offset === 0} onClick={() => onChange(Math.max(0, offset - limit))}>
        {t('pager.previous')}
      </Button>
      <Button variant="ghost" icon="chevronRight" iconOnly disabled={lastShown >= total} onClick={() => onChange(offset + limit)}>
        {t('pager.next')}
      </Button>
    </div>
  )
}
