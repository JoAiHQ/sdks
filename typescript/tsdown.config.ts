import { defineConfig } from 'tsdown'

export default defineConfig({
  entry: ['src/index.ts', 'src/server.ts', 'src/bff.ts'],
  format: ['esm'],
  clean: true,
  dts: true,
  // Keep @joai/core external so shops share one Order/Cart type surface
  // instead of a second inlined copy inside the SDK .d.ts bundle.
  deps: {
    neverBundle: ['@joai/core', '@joai/warps'],
  },
})
