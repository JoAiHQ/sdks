import fs from 'node:fs'
import path from 'node:path'

const root = path.resolve(import.meta.dirname, '..')
const rustDir = path.join(root, 'rust', 'src', 'resources')
const files = fs.readdirSync(rustDir).filter((f) => f.endsWith('.rs'))

const toSnake = (name) => name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2').toLowerCase()

// Collect struct names / impl targets and their public async fns.
const methodsByStruct = {}
for (const file of files) {
  const text = fs.readFileSync(path.join(rustDir, file), 'utf8')
  // impl <path::>?StructName { ... } (balanced braces tolerant by scanning fn lines until closing brace at column 0)
  const implRe = /impl(?:<[^>]+>)?\s+(?:[A-Za-z0-9_]+::)*([A-Za-z0-9_]+)\s*\{/g
  let m
  while ((m = implRe.exec(text))) {
    const structName = m[1]
    if (structName === 'JoAiClient' || structName === 'Resource') continue
    const start = m.index + m[0].length
    let depth = 1
    let i = start
    while (i < text.length && depth > 0) {
      if (text[i] === '{') depth++
      else if (text[i] === '}') depth--
      i++
    }
    const body = text.slice(start, i - 1)
    const set = methodsByStruct[structName] || new Set()
    const fnRe = /pub\s+async\s+fn\s+(r#)?([A-Za-z0-9_]+)\s*\(/g
    let fm
    while ((fm = fnRe.exec(body))) set.add(fm[2])
    methodsByStruct[structName] = set
  }
}
const surface = Object.fromEntries(Object.entries(methodsByStruct).sort(([a], [b]) => a.localeCompare(b)).map(([k, v]) => [k, [...v].sort()]))
fs.mkdirSync(path.join(root, 'contract'), { recursive: true })
fs.writeFileSync(path.join(root, 'contract', 'rust-parity.json'), JSON.stringify({ structs: surface }, null, 2) + '\n')
console.log(JSON.stringify({ structs: Object.keys(surface).length, methods: Object.values(surface).reduce((n, v) => n + v.length, 0) }))
