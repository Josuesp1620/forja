import { useTranslation } from 'react-i18next'
import { classNames } from '../../ui/classNames'
import { Icon } from '../../ui/Icon'

export function ViewSwitcher({
  viewTypes,
  activeViewType,
  onChange,
}: {
  viewTypes: string[]
  activeViewType: string
  onChange: (viewType: string) => void
}) {
  const { t } = useTranslation()
  if (viewTypes.length < 2) {
    return null
  }
  return (
    <div role="group" aria-label={t('views.switcher')} className="flex rounded-md border border-border-strong bg-surface">
      {viewTypes.map((viewType) => (
        <button
          key={viewType}
          type="button"
          onClick={() => onChange(viewType)}
          aria-pressed={viewType === activeViewType}
          title={t(`views.${viewType}`)}
          className={classNames(
            'flex size-8 items-center justify-center first:rounded-l-md last:rounded-r-md',
            viewType === activeViewType ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-surface-muted',
          )}
        >
          <Icon name={viewType === 'kanban' ? 'kanban' : 'list'} />
          <span className="sr-only">{t(`views.${viewType}`)}</span>
        </button>
      ))}
    </div>
  )
}
