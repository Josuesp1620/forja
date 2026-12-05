import { useTranslation } from 'react-i18next'
import { Button } from '../../ui/Button'

export function RecordPager({
  position,
  count,
  disabled,
  onMove,
}: {
  position: number
  count: number
  disabled: boolean
  onMove: (step: number) => void
}) {
  const { t } = useTranslation()
  return (
    <div className="flex items-center gap-1">
      <span className="px-1 whitespace-nowrap text-ink-muted tabular-nums">{t('pager.position', { position: position + 1, count })}</span>
      <Button variant="ghost" icon="chevronLeft" iconOnly disabled={disabled || position === 0} onClick={() => onMove(-1)}>
        {t('pager.previousRecord')}
      </Button>
      <Button variant="ghost" icon="chevronRight" iconOnly disabled={disabled || position >= count - 1} onClick={() => onMove(1)}>
        {t('pager.nextRecord')}
      </Button>
    </div>
  )
}
