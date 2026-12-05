import type { ArchNode } from '../../../api/types'
import { evaluateModifier } from '../../../expressions/evaluateExpression'
import { isArchElement } from '../../common/archQueries'
import { useFormContext } from '../useFormContext'
import { FormButtonNode } from './FormButtonNode'
import { FormContainerNode } from './FormContainerNode'
import { FormFieldNode } from './FormFieldNode'
import { FormGroupNode } from './FormGroupNode'
import { FormHeaderNode } from './FormHeaderNode'
import { FormHeadingNode } from './FormHeadingNode'
import { FormLabelNode } from './FormLabelNode'
import { FormNotebookNode } from './FormNotebookNode'
import { FormSeparatorNode } from './FormSeparatorNode'
import { FormSheetNode } from './FormSheetNode'

/** Renders one node of a form arch, dispatching on its tag. */
export function FormNode({ node }: { node: ArchNode }) {
  const { values } = useFormContext()

  if (!isArchElement(node)) {
    return node.text.trim() === '' ? null : <>{node.text}</>
  }
  if (evaluateModifier(node.attrs.invisible, values)) {
    return null
  }
  switch (node.tag) {
    case 'header':
      return <FormHeaderNode element={node} />
    case 'sheet':
      return <FormSheetNode element={node} />
    case 'group':
      return <FormGroupNode element={node} />
    case 'notebook':
      return <FormNotebookNode element={node} />
    case 'field':
      return <FormFieldNode element={node} />
    case 'button':
      return <FormButtonNode element={node} />
    case 'separator':
      return <FormSeparatorNode element={node} />
    case 'label':
      return <FormLabelNode element={node} />
    case 'h1':
    case 'h2':
    case 'h3':
      return <FormHeadingNode element={node} />
    default:
      return <FormContainerNode element={node} />
  }
}
