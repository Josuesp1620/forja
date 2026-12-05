import type { RecordValues } from '../api/types'
import type { ComparisonOperator, Expression } from './Expression'
import { isTruthy } from './isTruthy'

const parsedExpressions = new Map<string, Expression | null>()

function parseExpression(source: string): Expression | null {
  if (!parsedExpressions.has(source)) {
    try {
      const parsed: unknown = JSON.parse(source)
      const isObject = typeof parsed === 'object' && parsed !== null && !Array.isArray(parsed)
      parsedExpressions.set(source, isObject ? (parsed as Expression) : { value: isTruthy(parsed) })
    } catch {
      parsedExpressions.set(source, null)
    }
  }
  return parsedExpressions.get(source) ?? null
}

function isMany2oneValue(value: unknown): value is [number, string] {
  return Array.isArray(value) && value.length === 2 && typeof value[0] === 'number' && typeof value[1] === 'string'
}

/** A many2one counts by its id and a missing value reads as false, like an empty Odoo field. */
function fieldValue(values: RecordValues, fieldName: string): unknown {
  const value = values[fieldName]
  if (value === undefined || value === null) {
    return false
  }
  return isMany2oneValue(value) ? value[0] : value
}

function valuesEqual(left: unknown, right: unknown): boolean {
  if (Array.isArray(left) && Array.isArray(right)) {
    return left.length === right.length && left.every((item, index) => valuesEqual(item, right[index]))
  }
  return left === right
}

function contains(container: unknown, item: unknown): boolean {
  if (Array.isArray(container)) {
    return container.some((element) => valuesEqual(element, item))
  }
  if (typeof container === 'string' && typeof item === 'string') {
    return container.includes(item)
  }
  return false
}

function compare(operator: ComparisonOperator, left: unknown, right: unknown): boolean {
  switch (operator) {
    case '==':
      return valuesEqual(left, right)
    case '!=':
      return !valuesEqual(left, right)
    case 'in':
      return contains(right, left)
    case 'not in':
      return !contains(right, left)
    default:
      break
  }
  if (left === null || right === null || left === false || right === false) {
    return false
  }
  const leftValue = left as number | string
  const rightValue = right as number | string
  switch (operator) {
    case '<':
      return leftValue < rightValue
    case '<=':
      return leftValue <= rightValue
    case '>':
      return leftValue > rightValue
    case '>=':
      return leftValue >= rightValue
  }
}

function evaluate(expression: Expression, values: RecordValues): unknown {
  if ('field' in expression) {
    return fieldValue(values, expression.field)
  }
  if ('value' in expression) {
    return expression.value
  }
  if ('list' in expression) {
    return expression.list
  }
  switch (expression.op) {
    case 'not':
      return !isTruthy(evaluate(expression.operand, values))
    case 'and':
      return isTruthy(evaluate(expression.left, values)) && isTruthy(evaluate(expression.right, values))
    case 'or':
      return isTruthy(evaluate(expression.left, values)) || isTruthy(evaluate(expression.right, values))
    default:
      return compare(expression.op, evaluate(expression.left, values), evaluate(expression.right, values))
  }
}

/**
 * Evaluates a compiled modifier (`invisible`, `readonly`, `required`, `column_invisible`).
 * An absent attribute is false; an unreadable one is treated as false so the UI stays usable.
 */
export function evaluateModifier(source: string | undefined, values: RecordValues): boolean {
  if (source === undefined || source === '') {
    return false
  }
  const expression = parseExpression(source)
  if (expression === null) {
    return false
  }
  return isTruthy(evaluate(expression, values))
}
