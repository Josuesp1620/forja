import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Navigate, Outlet, useLocation } from 'react-router-dom'
import { ApiError } from '../api/ApiError'
import { describeError } from '../api/describeError'
import { useSession } from '../hooks/useSession'
import { uiLanguageFor } from '../i18n/i18n'
import { Button } from '../ui/Button'
import { StatusMessage } from '../ui/StatusMessage'
import { ShellSkeleton } from './ShellSkeleton'

export function RequireSession() {
  const { t, i18n } = useTranslation()
  const location = useLocation()
  const sessionQuery = useSession()
  const serverLanguage = sessionQuery.data?.user.lang

  useEffect(() => {
    if (serverLanguage) {
      void i18n.changeLanguage(uiLanguageFor(serverLanguage))
    }
  }, [serverLanguage, i18n])

  if (sessionQuery.isPending) {
    return <ShellSkeleton />
  }
  if (sessionQuery.isError) {
    if (sessionQuery.error instanceof ApiError && sessionQuery.error.isUnauthorized) {
      return <Navigate to="/login" replace state={{ from: location.pathname + location.search }} />
    }
    return (
      <div className="mx-auto max-w-lg p-6">
        <StatusMessage
          tone="danger"
          title={t('errors.sessionTitle')}
          description={describeError(sessionQuery.error, t)}
          action={<Button onClick={() => void sessionQuery.refetch()}>{t('common.retry')}</Button>}
        />
      </div>
    )
  }
  return <Outlet />
}
