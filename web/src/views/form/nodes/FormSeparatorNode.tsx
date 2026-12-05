import type { ArchElement } from '../../../api/types'

export function FormSeparatorNode({ element }: { element: ArchElement }) {
  return (
    <div className="border-b border-border pb-1">
      {element.attrs.string && <h3 className="text-sm font-semibold tracking-wide text-ink-muted uppercase">{element.attrs.string}</h3>}
    </div>
  )
}
