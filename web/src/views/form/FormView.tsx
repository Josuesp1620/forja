import { useTranslation } from 'react-i18next'
import { describeError } from '../../api/describeError'
import type { WindowAction } from '../../api/types'
import { useFields } from '../../hooks/useFields'
import { useView } from '../../hooks/useView'
import { Button } from '../../ui/Button'
import { StatusMessage } from '../../ui/StatusMessage'
import { FormEditor } from './FormEditor'
import { FormSkeleton } from './FormSkeleton'

/** Loads the model's fields and form arch, then hands over to the editor. */
export function FormView({ action, recordId, rootMenuName }: { action: WindowAction; recordId: number | null; rootMenuName: string | null }) {
  const { t } = useTranslation()
  const fieldsQuery = useFields(action.model)
  const formViewQuery = useView(action.model, 'form')

  const error = fieldsQuery.error ?? formViewQuery.error
  if (error) {
    return (
      <div className="p-4">
        <StatusMessage
          tone="danger"
          title={t('errors.viewTitle')}
          description={describeError(error, t)}
          action={
            <Button
              onClick={() => {
                void fieldsQuery.refetch()
                void formViewQuery.refetch()
              }}
            >
              {t('common.retry')}
            </Button>
          }
        />
      </div>
    )
  }
  if (!fieldsQuery.data || !formViewQuery.data) {
    return <FormSkeleton />
  }
  return (
    <FormEditor
      action={action}
      recordId={recordId}
      rootMenuName={rootMenuName}
      fields={fieldsQuery.data}
      arch={formViewQuery.data.arch}
    />
  )
}
