import type { InputHTMLAttributes } from 'react'
import { classNames } from './classNames'

export function Checkbox({ className, ...inputAttributes }: Omit<InputHTMLAttributes<HTMLInputElement>, 'type'>) {
  return (
    <input
      type="checkbox"
      className={classNames('size-4 shrink-0 cursor-pointer accent-accent disabled:cursor-default', className)}
      {...inputAttributes}
    />
  )
}
