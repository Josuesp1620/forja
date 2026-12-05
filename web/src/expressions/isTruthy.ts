/** Python truthiness: false, null, 0, "" and [] are false. */
export function isTruthy(value: unknown): boolean {
  if (Array.isArray(value)) {
    return value.length > 0
  }
  return Boolean(value)
}
