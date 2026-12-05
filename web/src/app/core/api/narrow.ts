/**
 * The only type assertions of the client. The server is the contract (docs/03-api.md), so its JSON is trusted
 * to match the declared response types instead of being validated field by field.
 */
export function trustServerJson<Result>(json: unknown): Result {
  return json as Result;
}

export function isRecordObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}
