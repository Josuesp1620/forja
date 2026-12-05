import { useTranslation } from 'react-i18next'
import { Link } from 'react-router-dom'
import { useSession } from '../hooks/useSession'
import { Button } from '../ui/Button'
import { UserMenu } from './UserMenu'

export function TopBar({ onToggleMenu, drawerOpen }: { onToggleMenu: () => void; drawerOpen: boolean }) {
  const { t } = useTranslation()
  const session = useSession().data

  return (
    <header className="flex h-12 shrink-0 items-center gap-2 border-b border-border bg-surface px-2 sm:px-4">
      <Button
        variant="ghost"
        icon={drawerOpen ? 'close' : 'menu'}
        iconOnly
        onClick={onToggleMenu}
        aria-expanded={drawerOpen}
        aria-controls="app-sidebar"
        className="md:hidden"
      >
        {t('shell.toggleMenu')}
      </Button>
      <Link to="/" className="rounded-sm px-1 text-lg font-semibold tracking-tight text-ink">
        Forja
      </Link>
      <span className="flex-1" />
      {session && (
        <span className="hidden truncate text-ink-muted sm:block" title={t('shell.currentCompany')}>
          {session.company.name}
        </span>
      )}
      {session && <UserMenu session={session} />}
    </header>
  )
}
