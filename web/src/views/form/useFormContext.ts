import { useContext } from 'react'
import { FormContext, type FormContextValue } from './FormContext'

export function useFormContext(): FormContextValue {
  const formContext = useContext(FormContext)
  if (!formContext) {
    throw new Error('useFormContext must be used inside a form')
  }
  return formContext
}
