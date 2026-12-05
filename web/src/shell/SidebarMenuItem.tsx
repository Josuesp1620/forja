import { NavLink } from 'react-router-dom'
import type { MenuItem } from '../api/types'
import { classNames } from '../ui/classNames'
import { sortedMenus } from './menuTree'

export function SidebarMenuItem({ menu, depth, onNavigate }: { menu: MenuItem; depth: number; onNavigate: () => void }) {
  if (menu.action && menu.children.length === 0) {
    return (
      <li>
        <NavLink
          to={`/action/${menu.action.id}`}
          onClick={onNavigate}
          className={({ isActive }) =>
            classNames(
              'block truncate rounded-md px-2 py-1.5',
              isActive ? 'bg-accent-soft font-medium text-accent' : 'text-ink hover:bg-surface-muted',
            )
          }
        >
          {menu.name}
        </NavLink>
      </li>
    )
  }

  return (
    <li>
      <p
        className={classNames(
          'truncate px-2 pb-1',
          depth === 0 ? 'text-xs font-semibold tracking-wide text-ink-subtle uppercase' : 'pt-1 text-sm font-medium text-ink-muted',
        )}
      >
        {menu.name}
      </p>
      <ul className={classNames('flex flex-col gap-0.5', depth > 0 && 'pl-2')}>
        {sortedMenus(menu.children).map((childMenu) => (
          <SidebarMenuItem key={childMenu.id} menu={childMenu} depth={depth + 1} onNavigate={onNavigate} />
        ))}
      </ul>
    </li>
  )
}
