export function InlineAlert({ message }: { message: string }) {
  return (
    <p role="alert" className="rounded-md border border-danger-soft bg-danger-soft px-3 py-2 text-danger">
      {message}
    </p>
  )
}
