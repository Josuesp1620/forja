import type { TFunction } from 'i18next'
import { ApiError } from './ApiError'

/** Server messages already come translated; only transport failures need our own text. */
export function describeError(error: unknown, t: TFunction): string {
  if (error instanceof ApiError) {
    if (error.code === 'network') {
      return t('errors.network')
    }
    if (error.status >= 500) {
      return t('errors.server')
    }
    return error.message || t('errors.unknown')
  }
  return t('errors.unknown')
}
