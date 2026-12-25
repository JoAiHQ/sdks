import fs from 'node:fs'
import path from 'node:path'

const root = path.resolve(import.meta.dirname, '..')
const manifest = JSON.parse(fs.readFileSync(path.join(root, 'contract', 'parity.json'), 'utf8'))
const rust = JSON.parse(fs.readFileSync(path.join(root, 'contract', 'rust-parity.json'), 'utf8'))
const toSnake = (name) => name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2').toLowerCase()

const missing = []
const expected = []
for (const [resource, meta] of Object.entries(manifest.resources)) {
  const structName = `${meta.class.replace(/Resource$/, '')}Resource`
  const actual = new Set(rust.structs[structName] || [])
  for (const method of meta.methods) {
    if (method.startsWith('get:')) continue
    const rustName = toSnake(method)
    expected.push(`${resource}.${rustName}`)
    if (!actual.has(rustName)) missing.push(`${resource}.${rustName} (${structName})`)
  }
}
const extras = []
const expectedSet = new Set(expected)
for (const [structName, methods] of Object.entries(rust.structs)) {
  const meta = Object.values(manifest.resources).find((r) => `${r.class.replace(/Resource$/, '')}Resource` === structName)
  if (!meta) continue
  const resource = Object.entries(manifest.resources).find(([, r]) => r === meta)?.[0]
  const tsMethods = new Set(meta.methods.filter((m) => !m.startsWith('get:')).map(toSnake))
  for (const method of methods) {
    if (!tsMethods.has(method)) extras.push(`${resource}.${method}`)
  }
}

const report = {
  expectedMethods: expected.length,
  rustMethods: expected.length - missing.length,
  coverage: expected.length ? Number((((expected.length - missing.length) / expected.length) * 100).toFixed(2)) : 100,
  missing,
  extras,
}
fs.mkdirSync(path.join(root, 'contract'), { recursive: true })
fs.writeFileSync(path.join(root, 'contract', 'parity-report.json'), JSON.stringify(report, null, 2) + '\n')
console.log(JSON.stringify({ ...report, missing: report.missing.slice(0, 20), extras: report.extras.slice(0, 20) }, null, 2))
process.exit(missing.length ? 1 : 0)
