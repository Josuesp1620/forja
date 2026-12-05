import { useMutation } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useNavigate } from 'react-router-dom'
import { logout } from '../api/sessionApi'
import type { SessionInfo } from '../api/types'
import { Icon } from '../ui/Icon'

export function UserMenu({ session }: { session: SessionInfo }) {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const [open, setOpen] = useState(false)
  const containerRef = useRef<HTMLDivElement>(null)

  const logoutMutation = useMutation({
    mutationFn: logout,
    // The login page clears the cache; clearing here would refetch for still-mounted screens.
    onSettled: () => void navigate('/login', { replace: true }),
  })

  useEffect(() => {
    if (!open) {
      return
    }
    const closeOnOutsideClick = (event: MouseEvent) => {
      if (!containerRef.current?.contains(event.target as Node)) {
        setOpen(false)
      }
    }
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setOpen(false)
      }
    }
    document.addEventListener('mousedown', closeOnOutsideClick)
    document.addEventListener('keydown', closeOnEscape)
    return () => {
      document.removeEventListener('mousedown', closeOnOutsideClick)
      document.removeEventListener('keydown', closeOnEscape)
    }
  }, [open])

  return (
    <div ref={containerRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((current) => !current)}
        aria-haspopup="menu"
        aria-expanded={open}
        className="flex h-8 items-center gap-2 rounded-md px-2 text-ink hover:bg-surface-muted"
      >
        <span className="flex size-6 items-center justify-center rounded-full bg-accent-soft text-accent">
          <Icon name="user" className="size-3.5" />
        </span>
        <span className="hidden max-w-40 truncate sm:block">{session.user.name}</span>
        <Icon name="chevronDown" className="size-3.5 text-ink-subtle" />
      </button>
      {open && (
        <div
          role="menu"
          className="absolute top-full right-0 z-40 mt-1 w-56 rounded-md border border-border bg-surface-raised py-1 shadow-raised"
        >
          <div className="border-b border-border px-3 py-2">
            <p className="truncate font-medium text-ink">{session.user.name}</p>
            <p className="truncate text-sm text-ink-muted">{session.user.login}</p>
            <p className="truncate text-sm text-ink-muted sm:hidden">{session.company.name}</p>
          </div>
          <button
            type="button"
            role="menuitem"
            onClick={() => logoutMutation.mutate()}
            disabled={logoutMutation.isPending}
            className="block w-full px-3 py-2 text-left text-ink hover:bg-surface-muted"
          >
            {t('shell.logout')}
          </button>
        </div>
      )}
    </div>
  )
}
