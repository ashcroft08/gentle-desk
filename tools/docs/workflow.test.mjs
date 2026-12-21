// The CI docs gate contract (docs-system T2, S3): the workflow must keep
// installing the pinned D2 CLI and running the three toolkit checks from the
// repository root. Pinned as text, the way the other toolkit tests pin their
// own decisions; jsdom/Node cannot run the Actions runner here.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
const ci = fs.readFileSync(path.join(root, '.github/workflows/ci.yml'), 'utf8')

test('ci docs job installs pinned D2 and runs the docs gate from the repo root', () => {
  assert.match(ci, /^  docs:\s*$/m)
  assert.match(ci, /fetch-depth:\s*0/)
  assert.match(
    ci,
    /https:\/\/github\.com\/terrastruct\/d2\/releases\/download\/v0\.11\.0\/d2-v0\.11\.0-windows-amd64\.tar\.gz/,
  )
  assert.match(ci, /GITHUB_PATH/)
  assert.match(ci, /node --test tools\/docs\//)
  assert.match(ci, /node tools\/docs\/gen\.mjs --check/)
  assert.match(ci, /node tools\/docs\/check\.mjs --base origin\/main --strict/)
})
