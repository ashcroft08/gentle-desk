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
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
    rollupOptions: {
      // Two entries: the page, and the service worker. The worker keeps its own
      // FIXED name (`sw.js`) - a browser compares the bytes it already installed
      // with the bytes it fetches, so a hashed name would only ever hide an
      // update - and it imports nothing the page also imports, so it is one
      // self-contained file.
      input: {
        index: fileURLToPath(new URL('./index.html', import.meta.url)),
        sw: fileURLToPath(new URL('./src/sw.ts', import.meta.url)),
      },
      output: {
        entryFileNames: (chunk) =>
          chunk.name === 'sw' ? 'sw.js' : 'assets/[name]-[hash].js',
        chunkFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
      },
    },
  },
})
