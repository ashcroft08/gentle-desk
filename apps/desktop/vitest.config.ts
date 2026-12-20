import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  plugins: [svelte()],
  test: {
    // Vitest turns a stylesheet into an EMPTY module unless it is listed here,
    // and that includes a `?raw` import: the style tests read the area sheets
    // under src/styles and theme.css as text, and an empty one would pass every
    // check they make. Listing only these keeps every other stylesheet cheap.
    css: { include: [/\/styles\/[^/]+\.css/, /\/(theme|app|phone)\.css/] },
    environment: 'jsdom',
    include: ['src/**/*.{test,spec}.{js,ts}', 'phone/src/**/*.{test,spec}.{js,ts}']
  },
  // Run Svelte components in the browser build even under Vitest,
  // otherwise `mount(...)` resolves to the server variant.
  resolve: process.env.VITEST ? { conditions: ['browser'] } : undefined
})
