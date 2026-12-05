import type { ButtonHTMLAttributes } from 'react'
import { classNames } from './classNames'
import { Icon, type IconName } from './Icon'

type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger'

const variantClassNames: Record<ButtonVariant, string> = {
  primary: 'bg-accent text-on-accent border-accent hover:bg-accent-hover hover:border-accent-hover',
  secondary: 'bg-surface text-ink border-border-strong hover:bg-surface-muted',
  ghost: 'bg-transparent text-ink-muted border-transparent hover:bg-surface-muted hover:text-ink',
  danger: 'bg-danger text-on-danger border-danger hover:bg-danger-hover hover:border-danger-hover',
}

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant
  icon?: IconName
  /** Hides the text visually; it stays as the accessible name. */
  iconOnly?: boolean
}

export function Button({
  variant = 'secondary',
  icon,
  iconOnly = false,
  type = 'button',
  className,
  children,
  ...buttonAttributes
}: ButtonProps) {
  return (
    <button
      type={type}
      className={classNames(
        'inline-flex h-8 shrink-0 items-center justify-center gap-1.5 rounded-md border text-base font-medium whitespace-nowrap',
        'transition-colors disabled:pointer-events-none disabled:opacity-50',
        iconOnly ? 'w-8' : 'px-3',
        variantClassNames[variant],
        className,
      )}
      {...buttonAttributes}
    >
      {icon && <Icon name={icon} />}
      {iconOnly ? <span className="sr-only">{children}</span> : children}
    </button>
  )
}
