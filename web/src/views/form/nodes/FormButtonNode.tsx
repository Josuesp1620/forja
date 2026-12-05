import type { ArchElement } from '../../../api/types'
import { Button } from '../../../ui/Button'
import { useFormContext } from '../useFormContext'

export function FormButtonNode({ element }: { element: ArchElement }) {
  const { busy, runObjectButton } = useFormContext()
  const methodName = element.attrs.name
  const classList = (element.attrs.class ?? '').split(/\s+/)
  const primary = classList.includes('oe_highlight') || classList.includes('btn-primary')
  const callable = element.attrs.type === 'object' && Boolean(methodName)

  return (
    <Button
      variant={primary ? 'primary' : 'secondary'}
      disabled={busy || !callable}
      title={element.attrs.help}
      onClick={() => {
        if (methodName) {
          runObjectButton(methodName)
        }
      }}
    >
      {element.attrs.string ?? methodName}
    </Button>
  )
}
