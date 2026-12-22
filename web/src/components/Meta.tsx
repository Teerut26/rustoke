/** "a • b • c" */
export function Meta({ parts }: { parts: string[] }) {
  return (
    <div className="meta">
      {parts.map((part, i) => (
        <span key={i}>{part}</span>
      ))}
    </div>
  )
}
