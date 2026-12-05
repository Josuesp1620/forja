import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query'
import { ApiError } from './api/ApiError'
import { router } from './router'

function redirectToLoginOnUnauthorized(error: unknown): void {
  if (!(error instanceof ApiError) || !error.isUnauthorized) {
    return
  }
  const currentPath = router.state.location.pathname
  if (currentPath === '/login') {
    return
  }
  void router.navigate('/login', { state: { from: currentPath + router.state.location.search } })
}

export const queryClient: QueryClient = new QueryClient({
  queryCache: new QueryCache({ onError: redirectToLoginOnUnauthorized }),
  mutationCache: new MutationCache({ onError: redirectToLoginOnUnauthorized }),
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      refetchOnWindowFocus: false,
      retry: (failureCount, error) => !(error instanceof ApiError && error.isClientError) && failureCount < 2,
    },
  },
})
