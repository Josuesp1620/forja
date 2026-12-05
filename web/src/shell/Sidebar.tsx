import { useTranslation } from 'react-i18next'
import { useMenus } from '../hooks/useMenus'
import { classNames } from '../ui/classNames'
import { Skeleton } from '../ui/Skeleton'
import { sortedMenus } from './menuTree'
import { SidebarMenuItem } from './SidebarMenuItem'

export function Sidebar({ drawerOpen, onCloseDrawer }: { drawerOpen: boolean; onCloseDrawer: () => void }) {
  const { t } = useTranslation()
  const menusQuery = useMenus()

  return (
    <>
      {drawerOpen && (
        <button
          type="button"
          aria-label={t('shell.closeMenu')}
          onClick={onCloseDrawer}
          className="absolute inset-0 z-20 bg-overlay md:hidden"
        />
      )}
      <nav
        id="app-sidebar"
        aria-label={t('shell.mainMenu')}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            onCloseDrawer()
          }
        }}
        className={classNames(
          'w-60 shrink-0 overflow-y-auto border-r border-border bg-surface px-2 py-3',
          'absolute inset-y-0 left-0 z-30 md:static md:block',
          drawerOpen ? 'block shadow-overlay' : 'hidden',
        )}
      >
        {menusQuery.isPending && (
          <div className="flex flex-col gap-3 px-2" aria-busy="true">
            <Skeleton className="h-3 w-20" />
            <Skeleton className="h-6 w-full" />
            <Skeleton className="h-6 w-full" />
            <Skeleton className="mt-3 h-3 w-24" />
            <Skeleton className="h-6 w-full" />
          </div>
        )}
        {menusQuery.isError && <p className="px-2 text-danger">{t('shell.menusError')}</p>}
        {menusQuery.data?.length === 0 && <p className="px-2 text-ink-muted">{t('shell.noMenus')}</p>}
        {menusQuery.data && (
          <ul className="flex flex-col gap-4">
            {sortedMenus(menusQuery.data).map((rootMenu) => (
              <SidebarMenuItem key={rootMenu.id} menu={rootMenu} depth={0} onNavigate={onCloseDrawer} />
            ))}
          </ul>
        )}
      </nav>
    </>
  )
}
