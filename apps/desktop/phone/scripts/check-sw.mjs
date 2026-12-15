// Guard for the phone's service worker build (web-push fix): a classic worker
// cannot use `import`/`export` or fetch a shared chunk, so `dist/sw.js` must be
// ONE self-contained classic script with the push behavior it promises.
// Usage: node phone/scripts/check-sw.mjs [path-to-sw.js]
import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import process from 'node:process'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const target = process.argv[2] ?? resolve(here, '../dist/sw.js')

let source
try {
  source = readFileSync(target, 'utf8')
} catch (error) {
  process.stderr.write(`check-sw: cannot read ${target}: ${error.message}\n`)
  process.exit(1)
}

const rules = readFileSync(resolve(here, '../src/sw-rules.ts'), 'utf8')
const cacheMatch = rules.match(/export const CACHE = '([^']+)'/)
if (cacheMatch === null) {
  process.stderr.write('check-sw: cannot find CACHE in src/sw-rules.ts\n')
  process.exit(1)
}
const cache = cacheMatch[1]

const problems = []
if (/^\s*import\b/m.test(source)) problems.push('top-level `import` statement')
if (/^\s*export\b/m.test(source)) problems.push('top-level `export` statement')
if (/\bimport\s*\(/.test(source)) problems.push('dynamic `import(...)` of a chunk')
if (!/addEventListener\(\s*['"]push['"]\s*,/.test(source)) {
  problems.push('missing push listener')
}
if (!/addEventListener\(\s*['"]notificationclick['"]\s*,/.test(source)) {
  problems.push('missing notificationclick listener')
}
if (!/\brenotify\s*:/.test(source)) problems.push('missing renotify option')
if (!source.includes(cache)) problems.push(`missing current cache version ${cache}`)
if (source.trim() === '') problems.push('empty build output')

if (problems.length > 0) {
  process.stderr.write(`check-sw: ${target} is not a self-contained classic service worker:\n`)
  for (const problem of problems) process.stderr.write(`  - ${problem}\n`)
  process.exit(1)
}

process.stdout.write(`check-sw: ${target} ok (classic worker, cache ${cache})\n`)
