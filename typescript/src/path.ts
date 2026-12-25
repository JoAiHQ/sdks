export const encodePathSegment = (value: string | number): string => {
  const raw = String(value)
  const encoded = encodeURIComponent(raw)

  if (raw === '' || encoded === '.' || encoded === '..') {
    throw new Error('Invalid path segment')
  }

  return encoded
}
