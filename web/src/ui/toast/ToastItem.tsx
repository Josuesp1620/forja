import { useTranslation } from 'react-i18next'
import { classNames } from '../classNames'
import { Icon } from '../Icon'
import type { Toast } from './ToastContext'

export function ToastItem({ toast, onDismiss }: { toast: Toast; onDismiss: (id: number) => void }) {
  const { t } = useTranslation()
  return (
    <div
      role={toast.tone === 'danger' ? 'alert' : 'status'}
      className={classNames(
        'pointer-events-auto flex w-full items-start gap-3 rounded-md border border-l-4 bg-surface-raised px-3 py-2.5 shadow-raised',
        toast.tone === 'danger' ? 'border-border border-l-danger' : 'border-border border-l-success',
      )}
    >
      <p className="flex-1 text-ink">{toast.message}</p>
      <button
        type="button"
        onClick={() => onDismiss(toast.id)}
        className="rounded-sm text-ink-subtle hover:text-ink"
        aria-label={t('common.dismiss')}
      >
        <Icon name="close" />
      </button>
    </div>
  )
}
