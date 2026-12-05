export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = 'ApiError';
  }

  get isUnauthorized(): boolean {
    return this.status === 401;
  }

  get isNotFound(): boolean {
    return this.status === 404;
  }

  get isValidation(): boolean {
    return this.status === 422 || this.status === 400;
  }

  /** The operation waits for an approver (`docs/08-permissions.md`). */
  get isApprovalRequired(): boolean {
    return this.code === 'approval_required';
  }

  get isNetwork(): boolean {
    return this.code === 'network';
  }
}
