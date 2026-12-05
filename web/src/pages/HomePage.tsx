import { useTranslation } from 'react-i18next'
import { Navigate } from 'react-router-dom'
import { describeError } from '../api/describeError'
import { useMenus } from '../hooks/useMenus'
import { ContentSkeleton } from '../shell/ContentSkeleton'
import { findFirstAction } from '../shell/menuTree'
import { Button } from '../ui/Button'
import { StatusMessage } from '../ui/StatusMessage'

export function HomePage() {
  const { t } = useTranslation()
  const menusQuery = useMenus()

  if (menusQuery.isPending) {
    return <ContentSkeleton />
  }
  if (menusQuery.isError) {
    return (
      <div className="p-4">
        <StatusMessage
          tone="danger"
          title={t('errors.menusTitle')}
          description={describeError(menusQuery.error, t)}
          action={<Button onClick={() => void menusQuery.refetch()}>{t('common.retry')}</Button>}
        />
      </div>
    )
  }
  const firstAction = findFirstAction(menusQuery.data)
  if (firstAction) {
    return <Navigate to={`/action/${firstAction.id}`} replace />
  }
  return (
    <div className="p-4">
      <StatusMessage title={t('home.emptyTitle')} description={t('home.emptyHint')} />
    </div>
  )
}
