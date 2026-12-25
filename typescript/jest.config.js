import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const rootDir = path.dirname(fileURLToPath(import.meta.url))
const localCore = path.resolve(rootDir, '../../joai--pwa/packages/core/src/index.ts')
const localWarps = path.resolve(rootDir, '../../joai--pwa/node_modules/@joai/warps/dist/index.js')
const moduleNameMapper = {}
if (fs.existsSync(localCore)) moduleNameMapper['^@joai/core$'] = localCore
if (fs.existsSync(localWarps)) moduleNameMapper['^@joai/warps$'] = localWarps

/** @type {import('jest').Config} */
export default {
  preset: 'ts-jest',
  testEnvironment: 'node',
  roots: ['<rootDir>/src'],
  testMatch: ['**/*.test.ts'],
  transform: {
    '^.+\\.tsx?$': ['ts-jest', { tsconfig: '<rootDir>/tsconfig.test.json' }],
  },
  moduleNameMapper,
}
