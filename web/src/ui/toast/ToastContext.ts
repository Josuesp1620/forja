import { createContext } from 'react'

export type ToastTone = 'success' | 'danger'

export interface Toast {
  id: number
  tone: ToastTone
  message: string
}

export interface ToastApi {
  showToast: (tone: ToastTone, message: string) => void
}

export const ToastContext = createContext<ToastApi | null>(null)
