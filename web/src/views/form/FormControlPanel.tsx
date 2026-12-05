import { useTranslation } from 'react-i18next'
import { Breadcrumbs, type Breadcrumb } from '../../shell/Breadcrumbs'
import { Button } from '../../ui/Button'
import { RecordPager } from './RecordPager'

export function FormControlPanel({
  breadcrumbs,
  isNew,
  dirty,
  busy,
  pager,
  onSave,
  onDiscard,
  onDelete,
}: {
  breadcrumbs: Breadcrumb[]
  isNew: boolean
  dirty: boolean
  busy: boolean
  pager: { position: number; count: number; onMove: (step: number) => void } | null
  onSave: () => void
  onDiscard: () => void
  onDelete: () => void
}) {
  const { t } = useTranslation()
  return (
    <div className="flex flex-col gap-2">
      <div className="flex min-w-0 items-center gap-2">
        <Breadcrumbs items={breadcrumbs} />
        {(dirty || isNew) && (
          <span className="shrink-0 rounded-full bg-warning-soft px-2 py-0.5 text-xs font-medium text-warning">
            {isNew ? t('form.newBadge') : t('form.unsavedBadge')}
          </span>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="primary" onClick={onSave} disabled={busy || (!dirty && !isNew)} title={t('form.saveShortcut')}>
          {t('form.save')}
        </Button>
        <Button onClick={onDiscard} disabled={busy || (!dirty && !isNew)}>
          {t('form.discard')}
        </Button>
        <span className="flex-1" />
        {pager && <RecordPager position={pager.position} count={pager.count} disabled={busy} onMove={pager.onMove} />}
        {!isNew && (
          <Button variant="ghost" icon="trash" onClick={onDelete} disabled={busy} className="text-danger hover:text-danger">
            {t('form.delete')}
          </Button>
        )}
      </div>
    </div>
  )
}
