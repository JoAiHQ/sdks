import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const rootDir = path.dirname(fileURLToPath(import.meta.url))
const localCore = path.resolve(rootDir, '../../joai--pwa/packages/core/src/index.ts')
const localWarps = path.resolve(rootDir, '../../joai--pwa/node_modules/@joai/warps/dist/index.js')
const moduleNameMapper = {}
const publishedCore = path.resolve(rootDir, 'node_modules/@joai/core/dist/index.mjs')
if (fs.existsSync(localCore)) moduleNameMapper['^@joai/core$'] = localCore
else if (fs.existsSync(publishedCore)) moduleNameMapper['^@joai/core$'] = publishedCore
if (fs.existsSync(localWarps)) moduleNameMapper['^@joai/warps$'] = localWarps

/** @type {import('jest').Config} */
export default {
  preset: 'ts-jest',
  testEnvironment: 'node',
  roots: ['<rootDir>/src'],
  testMatch: ['**/*.test.ts'],
  transform: {
    '^.+\\.m?[jt]sx?$': ['ts-jest', { tsconfig: '<rootDir>/tsconfig.test.json', diagnostics: false }],
  },
  transformIgnorePatterns: ['/node_modules/(?!@joai/core/)'],
  moduleNameMapper,
}
