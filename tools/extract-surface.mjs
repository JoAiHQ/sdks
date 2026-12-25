import fs from 'node:fs'
import path from 'node:path'
import { createRequire } from 'node:module'

const require = createRequire(import.meta.url)
const localTs = path.resolve(import.meta.dirname, '..', 'typescript', 'node_modules', 'typescript')
const ts = require(process.env.TYPESCRIPT_PATH || (fs.existsSync(localTs) ? localTs : 'typescript'))

const root = path.resolve(import.meta.dirname, '..')
const sdkRoot = path.join(root, 'typescript', 'src')
const outPath = process.argv[2] || path.join(root, 'contract', 'parity.json')

const read = (file) => fs.readFileSync(file, 'utf8')

function parse(file) {
  return ts.createSourceFile(file, read(file), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS)
}

function classMethods(source, className) {
  let methods = []
  const visit = (node) => {
    if (ts.isClassDeclaration(node) && node.name?.text === className) {
      for (const member of node.members) {
        if (ts.isMethodDeclaration(member) && member.name && ts.isIdentifier(member.name)) {
          const flags = ts.getCombinedModifierFlags(member)
          if (flags & (ts.ModifierFlags.Private | ts.ModifierFlags.Protected)) continue
          methods.push(member.name.text)
        }
        if (ts.isGetAccessorDeclaration(member) && member.name && ts.isIdentifier(member.name)) {
          const flags = ts.getCombinedModifierFlags(member)
          if (!(flags & (ts.ModifierFlags.Private | ts.ModifierFlags.Protected))) methods.push(`get:${member.name.text}`)
        }
      }
    }
    ts.forEachChild(node, visit)
  }
  visit(source)
  return methods.sort()
}

function resolveImport(fromFile, spec) {
  if (!spec.startsWith('.')) return null
  const base = path.resolve(path.dirname(fromFile), spec)
  for (const candidate of [base, `${base}.ts`, path.join(base, 'index.ts')]) {
    if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) return candidate
  }
  return null
}

const clientFile = path.join(sdkRoot, 'client.ts')
const clientSource = parse(clientFile)
const imports = new Map()
let resources = {}

for (const stmt of clientSource.statements) {
  if (ts.isImportDeclaration(stmt) && stmt.importClause && ts.isStringLiteral(stmt.moduleSpecifier)) {
    const clause = stmt.importClause
    if (!clause.isTypeOnly && clause.namedBindings && ts.isNamedImports(clause.namedBindings)) {
      const resolved = resolveImport(clientFile, stmt.moduleSpecifier.text)
      for (const el of clause.namedBindings.elements) {
        const local = el.name.text
        const original = el.propertyName?.text ?? local
        imports.set(local, { original, file: resolved })
      }
    }
  }
}

function visitClient(node) {
  if (ts.isClassDeclaration(node) && node.name?.text === 'JoAiClient') {
    for (const member of node.members) {
      if (!ts.isPropertyDeclaration(member)) continue
      if (!member.name || !ts.isIdentifier(member.name)) continue
      if (!member.type || !ts.isTypeReferenceNode(member.type)) continue
      const typeName = member.type.typeName
      if (!ts.isIdentifier(typeName)) continue
      const imported = imports.get(typeName.text)
      if (!imported?.file) continue
      const source = parse(imported.file)
      const methods = classMethods(source, imported.original)
      if (!methods.length) continue
      resources[member.name.text] = {
        class: imported.original,
        file: path.relative(root, imported.file),
        methods,
      }
    }
  }
  ts.forEachChild(node, visitClient)
}
visitClient(clientSource)

// Additional standalone helpers exported from sdk entry (auth/commerce/etc.)
const indexFile = path.join(sdkRoot, 'index.ts')
const indexSource = parse(indexFile)
const exportedFunctions = []
for (const stmt of indexSource.statements) {
  if (!ts.isExportDeclaration(stmt)) continue
  if (!stmt.moduleSpecifier || !ts.isStringLiteral(stmt.moduleSpecifier)) continue
  const resolved = resolveImport(indexFile, stmt.moduleSpecifier.text)
  if (!resolved) continue
  const sourceForFile = parse(resolved)
  for (const s of sourceForFile.statements) {
    if (ts.isFunctionDeclaration(s) && s.name && s.modifiers?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword)) {
      exportedFunctions.push({ name: s.name.text, file: path.relative(root, resolved) })
    }
  }
}

const sortedResources = Object.fromEntries(Object.entries(resources).sort(([a], [b]) => a.localeCompare(b)))
const pkg = JSON.parse(fs.readFileSync(path.join(root, 'typescript', 'package.json'), 'utf8'))
const manifest = {
  contractVersion: 1,
  sdk: `@joai/sdk@${pkg.version}`,
  source: 'typescript/src',
  summary: {
    resources: Object.keys(sortedResources).length,
    methods: Object.values(sortedResources).reduce((sum, r) => sum + r.methods.length, 0),
  },
  resources: sortedResources,
  exportedFunctions: exportedFunctions.sort((a, b) => a.name.localeCompare(b.name)),
}
fs.mkdirSync(path.dirname(outPath), { recursive: true })
fs.writeFileSync(outPath, JSON.stringify(manifest, null, 2) + '\n')
console.log(JSON.stringify(manifest.summary))
