import { createContext } from 'react'
import type { FieldDescriptions, FieldValue, RecordValues } from '../../api/types'

export interface FormContextValue {
  model: string
  fields: FieldDescriptions
  values: RecordValues
  /** Required fields left empty, highlighted only after a save was attempted. */
  invalidFieldNames: Set<string>
  busy: boolean
  setFieldValue: (fieldName: string, value: FieldValue) => void
  runObjectButton: (methodName: string) => void
}

export const FormContext = createContext<FormContextValue | null>(null)
