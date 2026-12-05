import { useEffect, useRef } from 'react'
import { useBlocker } from 'react-router-dom'

/** Asks before leaving a dirty form, except for navigations the form starts itself after saving. */
export function useUnsavedChangesGuard(dirty: boolean) {
  const bypassNextNavigation = useRef(false)

  const blocker = useBlocker(({ currentLocation, nextLocation }) => {
    if (bypassNextNavigation.current) {
      bypassNextNavigation.current = false
      return false
    }
    return dirty && currentLocation.pathname !== nextLocation.pathname
  })

  useEffect(() => {
    if (!dirty) {
      return
    }
    const warnBeforeUnload = (event: BeforeUnloadEvent) => event.preventDefault()
    window.addEventListener('beforeunload', warnBeforeUnload)
    return () => window.removeEventListener('beforeunload', warnBeforeUnload)
  }, [dirty])

  return {
    blocker,
    allowNextNavigation: () => {
      bypassNextNavigation.current = true
    },
  }
}
