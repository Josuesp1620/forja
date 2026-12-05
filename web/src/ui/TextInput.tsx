import type { InputHTMLAttributes } from 'react'
import { inputClassName } from './inputClassName'

interface TextInputProps extends InputHTMLAttributes<HTMLInputElement> {
  invalid?: boolean
}

export function TextInput({ invalid = false, className, ...inputAttributes }: TextInputProps) {
  return <input aria-invalid={invalid || undefined} className={inputClassName(invalid, className)} {...inputAttributes} />
}
