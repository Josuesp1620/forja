import { apiPost, apiRequest } from './apiRequest'
import type { SessionInfo } from './types'

export function fetchSession(): Promise<SessionInfo> {
  return apiRequest<SessionInfo>('/session')
}

export function login(credentials: { login: string; password: string }): Promise<SessionInfo> {
  return apiPost<SessionInfo>('/session/login', credentials)
}

export function logout(): Promise<void> {
  return apiPost<undefined>('/session/logout', {})
}
