import { useTranslation } from 'react-i18next'
import { Link } from 'react-router-dom'
import { StatusMessage } from '../ui/StatusMessage'

export function NotFoundPage() {
  const { t } = useTranslation()
  return (
    <div className="p-4">
      <StatusMessage
        title={t('notFound.title')}
        description={t('notFound.hint')}
        action={
          <Link to="/" className="text-accent hover:underline">
            {t('notFound.home')}
          </Link>
        }
      />
    </div>
  )
}
