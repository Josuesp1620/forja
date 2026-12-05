import { useTranslation } from 'react-i18next'
import { useParams } from 'react-router-dom'
import { describeError } from '../api/describeError'
import { useRouteAction } from '../hooks/useRouteAction'
import { Button } from '../ui/Button'
import { StatusMessage } from '../ui/StatusMessage'
import { FormSkeleton } from '../views/form/FormSkeleton'
import { FormView } from '../views/form/FormView'

export function FormPage() {
  const { t } = useTranslation()
  const { recordId } = useParams()
  const { action, rootMenuName, isPending, error, refetch } = useRouteAction()
  const numericRecordId = recordId === undefined ? null : Number(recordId)

  if (isPending) {
    return <FormSkeleton />
  }
  if (error) {
    return (
      <div className="p-4">
        <StatusMessage
          tone="danger"
          title={t('errors.menusTitle')}
          description={describeError(error, t)}
          action={<Button onClick={() => void refetch()}>{t('common.retry')}</Button>}
        />
      </div>
    )
  }
  if (!action || (numericRecordId !== null && !Number.isInteger(numericRecordId))) {
    return (
      <div className="p-4">
        <StatusMessage title={t('action.notFound')} description={t('action.notFoundHint')} />
      </div>
    )
  }
  return <FormView key={recordId ?? 'new'} action={action} recordId={numericRecordId} rootMenuName={rootMenuName} />
}
