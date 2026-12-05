import { ApiError } from './ApiError'

interface ErrorBody {
  error?: { code?: string; message?: string }
}

export async function apiRequest<Result>(path: string, init: { method?: string; body?: unknown } = {}): Promise<Result> {
  let response: Response
  try {
    response = await fetch(`/api/v1${path}`, {
      method: init.method ?? 'GET',
      headers: init.body === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: init.body === undefined ? undefined : JSON.stringify(init.body),
      credentials: 'same-origin',
    })
  } catch {
    throw new ApiError(0, 'network', 'network')
  }

  if (response.ok) {
    if (response.status === 204) {
      return undefined as Result
    }
    return (await response.json()) as Result
  }

  const errorBody = (await response.json().catch(() => ({}))) as ErrorBody
  throw new ApiError(response.status, errorBody.error?.code ?? 'internal', errorBody.error?.message ?? response.statusText)
}

export function apiPost<Result>(path: string, body: unknown): Promise<Result> {
  return apiRequest<Result>(path, { method: 'POST', body })
}
