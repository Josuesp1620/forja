import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { useLocation, useNavigate } from 'react-router-dom'
import { ApiError } from '../api/ApiError'
import { describeError } from '../api/describeError'
import { queryKeys } from '../api/queryKeys'
import { login } from '../api/sessionApi'
import { Button } from '../ui/Button'
import { TextInput } from '../ui/TextInput'

function redirectTarget(state: unknown): string {
  if (typeof state === 'object' && state !== null && 'from' in state && typeof state.from === 'string' && state.from.startsWith('/')) {
    return state.from
  }
  return '/'
}

export function LoginPage() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const location = useLocation()
  const queryClient = useQueryClient()
  const [loginName, setLoginName] = useState('')
  const [password, setPassword] = useState('')

  const loginMutation = useMutation({
    mutationFn: login,
    onSuccess: (session) => {
      // Cached data may belong to the previous user.
      queryClient.clear()
      queryClient.setQueryData(queryKeys.session, session)
      void navigate(redirectTarget(location.state), { replace: true })
    },
  })

  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    loginMutation.mutate({ login: loginName.trim(), password })
  }

  const error = loginMutation.error
  const errorMessage =
    error instanceof ApiError && error.isUnauthorized ? t('login.wrongCredentials') : error ? describeError(error, t) : null

  return (
    <main className="flex min-h-dvh items-center justify-center p-4">
      <form onSubmit={submit} className="flex w-full max-w-sm flex-col gap-4 rounded-lg border border-border bg-surface p-6 shadow-raised">
        <div className="flex flex-col gap-1">
          <p className="text-2xl font-semibold tracking-tight text-ink">Forja</p>
          <h1 className="text-ink-muted">{t('login.title')}</h1>
        </div>
        {errorMessage && (
          <p role="alert" className="rounded-md border border-danger-soft bg-danger-soft px-3 py-2 text-danger">
            {errorMessage}
          </p>
        )}
        <label className="flex flex-col gap-1">
          <span className="font-medium text-ink">{t('login.login')}</span>
          <TextInput
            value={loginName}
            onChange={(event) => setLoginName(event.target.value)}
            autoComplete="username"
            autoFocus
            required
          />
        </label>
        <label className="flex flex-col gap-1">
          <span className="font-medium text-ink">{t('login.password')}</span>
          <TextInput
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="current-password"
            required
          />
        </label>
        <Button type="submit" variant="primary" disabled={loginMutation.isPending} className="w-full">
          {loginMutation.isPending ? t('login.submitting') : t('login.submit')}
        </Button>
      </form>
    </main>
  )
}
