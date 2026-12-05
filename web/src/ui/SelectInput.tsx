import type { SelectHTMLAttributes } from 'react'
import { inputClassName } from './inputClassName'

interface SelectInputProps extends SelectHTMLAttributes<HTMLSelectElement> {
  invalid?: boolean
}

export function SelectInput({ invalid = false, className, children, ...selectAttributes }: SelectInputProps) {
  return (
    <select aria-invalid={invalid || undefined} className={inputClassName(invalid, className)} {...selectAttributes}>
      {children}
    </select>
  )
}
