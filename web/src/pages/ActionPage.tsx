import { useTranslation } from 'react-i18next'
import { describeError } from '../api/describeError'
import { useRouteAction } from '../hooks/useRouteAction'
import { ContentSkeleton } from '../shell/ContentSkeleton'
import { Button } from '../ui/Button'
import { StatusMessage } from '../ui/StatusMessage'
import { RecordCollectionView, type CollectionViewType } from '../views/common/RecordCollectionView'

function isCollectionViewType(viewType: string): viewType is CollectionViewType {
  return viewType === 'list' || viewType === 'kanban'
}

export function ActionPage() {
  const { t } = useTranslation()
  const { action, rootMenuName, isPending, error, refetch } = useRouteAction()

  if (isPending) {
    return <ContentSkeleton />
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
  if (!action) {
    return (
      <div className="p-4">
        <StatusMessage title={t('action.notFound')} description={t('action.notFoundHint')} />
      </div>
    )
  }

  const viewTypes = action.view_modes.filter(isCollectionViewType)
  if (viewTypes.length === 0) {
    return (
      <div className="p-4">
        <StatusMessage title={action.name} description={t('action.noCollectionView')} />
      </div>
    )
  }
  return <RecordCollectionView key={action.id} action={action} viewTypes={viewTypes} rootMenuName={rootMenuName} />
}
