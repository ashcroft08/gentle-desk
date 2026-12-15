import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vite'

// The phone's service worker build: a SECOND pass, separate from the page, that
// bundles `src/sw.ts` alone as ONE classic IIFE script under the fixed name
// `sw.js`.
//
// A service worker is evaluated as a classic script, so it cannot contain a
// top-level `import` or `export`, nor load a shared chunk. Building it as a
// second entry of the page's build lets Rollup hoist modules both entries import
// into a shared chunk (T5/T10 imported `push/copy` and `sw-rules` into both),
// which makes the browser reject the worker. A pass of its own has only this
// entry, so everything it imports is inlined regardless of what the page uses.
//
// `emptyOutDir: false` because the page build (run first) already cleaned `dist`
// and owns the page assets; this pass only adds `sw.js`. `copyPublicDir: false`
// avoids copying the public shell twice.
const root = fileURLToPath(new URL('.', import.meta.url))

export default defineConfig({
  root,
  base: './',
  build: {
    outDir: 'dist',
    emptyOutDir: false,
    copyPublicDir: false,
    target: 'es2022',
    rollupOptions: {
      input: fileURLToPath(new URL('./src/sw.ts', import.meta.url)),
      output: {
        format: 'iife',
        entryFileNames: 'sw.js',
        inlineDynamicImports: true,
      },
    },
  },
})
