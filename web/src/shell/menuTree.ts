import type { MenuItem, WindowAction } from '../api/types'

export function sortedMenus(menus: MenuItem[]): MenuItem[] {
  return [...menus].sort((left, right) => left.sequence - right.sequence || left.id - right.id)
}

/** Path of menus from a root down to the menu that opens the action. */
export function findMenuTrail(menus: MenuItem[], actionId: number): MenuItem[] {
  for (const menu of sortedMenus(menus)) {
    if (menu.action?.id === actionId) {
      return [menu]
    }
    const childTrail = findMenuTrail(menu.children, actionId)
    if (childTrail.length > 0) {
      return [menu, ...childTrail]
    }
  }
  return []
}

export function findFirstAction(menus: MenuItem[]): WindowAction | null {
  for (const menu of sortedMenus(menus)) {
    if (menu.action) {
      return menu.action
    }
    const childAction = findFirstAction(menu.children)
    if (childAction) {
      return childAction
    }
  }
  return null
}
