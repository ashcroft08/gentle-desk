import { fileURLToPath, URL } from 'node:url'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// The phone's build: a SECOND web build of this app (phone-access S5), with an
// entry of its own, so the window's page and the phone's page never share a
// bundle. It reuses the desktop's components (the thread's rows and marks) by
// importing them from `../src`, and adds nothing to `package.json`: everything
// here is already a dependency of the desktop build.
//
// `base: './'` is the rule the whole slice follows: the page is served under a
// secret prefix that changes when the user rotates it, and the build cannot know
// it. So no URL this build emits is absolute - the browser resolves every one of
// them against the address the phone opened.
const root = fileURLToPath(new URL('.', import.meta.url))

export default defineConfig({
  root,
  base: './',
  plugins: [svelte()],
  resolve: {
    // A reply's d2 blocks arrive as source on the phone: the desktop's diagram
    // renderer loads the D2 WASM worker, which the phone's CSP forbids and the
    // phone never draws (it only reads). Swap it for the source-code block so
    // the D2 runtime never enters the phone bundle.
    alias: [
      {
        find: /^\.\.\/diagrams\/DiagramBlock\.svelte$/,
        replacement: fileURLToPath(new URL('./src/diagrams/DiagramBlock.svelte', import.meta.url)),
      },
    ],
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
    rollupOptions: {
      // ONE entry, the page. The service worker is built by its own pass
      // (`vite.sw.config.ts`, chained after this one in `build:phone`) and keeps
      // its own FIXED name (`sw.js`, served `no-store`): a browser compares the
      // bytes it already installed with the bytes it fetches, so a hashed name
      // would only hide an update. A separate pass is what guarantees the worker
      // is one self-contained classic script: as a second entry here, Rollup
      // would hoist any module the page also imports into a shared chunk, and a
      // classic worker cannot `import` it.
      input: {
        index: fileURLToPath(new URL('./index.html', import.meta.url)),
      },
      output: {
        entryFileNames: 'assets/[name]-[hash].js',
        chunkFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
      },
    },
  },
})
