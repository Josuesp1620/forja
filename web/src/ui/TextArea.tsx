import type { TextareaHTMLAttributes } from 'react'
import { inputClassName } from './inputClassName'

interface TextAreaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  invalid?: boolean
}

export function TextArea({ invalid = false, className, ...textAreaAttributes }: TextAreaProps) {
  return (
    <textarea
      rows={3}
      aria-invalid={invalid || undefined}
      className={inputClassName(invalid, className)}
      {...textAreaAttributes}
    />
  )
}
