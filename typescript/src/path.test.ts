import { encodePathSegment } from './path.ts'

describe('encodePathSegment', () => {
  it('encodes path delimiters', () => {
    expect(encodePathSegment('agent/../../secret')).toBe('agent%2F..%2F..%2Fsecret')
  })

  it('rejects empty and dot segments', () => {
    expect(() => encodePathSegment('..')).toThrow('Invalid path segment')
    expect(() => encodePathSegment('.')).toThrow('Invalid path segment')
    expect(() => encodePathSegment('')).toThrow('Invalid path segment')
  })
})
