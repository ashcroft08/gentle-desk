// Unit tests of the bundled Node runtime preparation script (gentle-shell-only
// T2, S2; gentle-shell-machine). They never reach the network: download and
// extraction are the real script's job at build/release time, while the
// checksum rule, the layout rule and the dry-run plan are pure and exercised
// here against temp directories.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

import {
  BUNDLED_NPM_VERSION,
  NODE_VERSION,
  NODE_ZIP_SHA256,
  parseArgs,
  prepare,
  promoteNodeExtraction,
  runtimeLayout,
  sha256File,
  verifySha256,
} from './prepare.mjs'

const SCRIPT = fileURLToPath(new URL('./prepare.mjs', import.meta.url))

function scratch() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'gentle-runtime-test-'))
}

function remove(dir) {
  fs.rmSync(dir, { recursive: true, force: true })
}

test('the pinned Node archive has a version, a win-x64 URL and a 64-hex sha256', () => {
  assert.match(NODE_VERSION, /^v\d+\.\d+\.\d+$/)
  assert.match(NODE_ZIP_SHA256, /^[0-9a-f]{64}$/)
  const plan = runtimeLayout('/tmp/runtime-shell')
  assert.match(
    new URL(plan.nodeUrl).href,
    new RegExp(`/dist/${NODE_VERSION}/node-${NODE_VERSION}-win-x64\\.zip$`),
  )
})

test('runtimeLayout puts only the portable Node tree under runtime/shell', () => {
  const root = path.resolve('/tmp/runtime/shell')
  const layout = runtimeLayout(root)

  assert.equal(layout.root, root)
  assert.equal(layout.node, path.join(root, 'node'))
  assert.equal(layout.nodeExe, path.join(root, 'node', 'node.exe'))
  assert.equal(
    layout.npmCli,
    path.join(root, 'node', 'node_modules', 'npm', 'bin', 'npm-cli.js'),
  )
  assert.equal(layout.app, undefined, 'the bundle carries no local npm prefix')
  assert.equal(layout.gentlePackage, undefined, 'gentle-pi is not bundled in the app folder')
  assert.equal(layout.packageJson, undefined)
})

test('sha256File and verifySha256 accept the matching inventory and refuse a mismatch', () => {
  const dir = scratch()
  try {
    const file = path.join(dir, 'archive.zip')
    const bytes = Buffer.from('a pinned archive')
    fs.writeFileSync(file, bytes)
    const digest = createHash('sha256').update(bytes).digest('hex')

    assert.equal(sha256File(file), digest)
    assert.equal(verifySha256(file, digest), digest)

    assert.throws(
      () => verifySha256(file, '0'.repeat(64)),
      (error) =>
        error instanceof Error &&
        error.message.includes('sha256 mismatch') &&
        error.message.includes('0'.repeat(64)) &&
        error.message.includes(digest),
    )
  } finally {
    remove(dir)
  }
})

test('promoteNodeExtraction moves the zip top-level folder to node/ and is re-runnable', () => {
  const dir = scratch()
  try {
    const extract = path.join(dir, 'extract')
    const top = path.join(extract, `node-${NODE_VERSION}-win-x64`)
    const npmBin = path.join(top, 'node_modules', 'npm', 'bin')
    fs.mkdirSync(npmBin, { recursive: true })
    fs.writeFileSync(path.join(top, 'node.exe'), 'node binary')
    fs.writeFileSync(path.join(top, 'npm.cmd'), 'npm shim')
    fs.writeFileSync(path.join(npmBin, 'npm-cli.js'), 'npm cli')
    const nodeDir = path.join(dir, 'runtime', 'shell', 'node')

    promoteNodeExtraction(extract, nodeDir)

    assert.equal(fs.readFileSync(path.join(nodeDir, 'node.exe'), 'utf8'), 'node binary')
    assert.equal(
      fs.readFileSync(path.join(nodeDir, 'node_modules', 'npm', 'bin', 'npm-cli.js'), 'utf8'),
      'npm cli',
    )
    assert.equal(fs.existsSync(path.join(nodeDir, `node-${NODE_VERSION}-win-x64`)), false)

    // A second run replaces the tree with the new extraction, never nests it.
    const again = path.join(dir, 'extract-again')
    const againTop = path.join(again, `node-${NODE_VERSION}-win-x64`)
    fs.mkdirSync(againTop, { recursive: true })
    fs.writeFileSync(path.join(againTop, 'node.exe'), 'updated node binary')
    promoteNodeExtraction(again, nodeDir)
    assert.equal(fs.readFileSync(path.join(nodeDir, 'node.exe'), 'utf8'), 'updated node binary')
    assert.equal(fs.existsSync(path.join(nodeDir, 'npm.cmd')), false)
  } finally {
    remove(dir)
  }
})

test('promoteNodeExtraction keeps the tracked placeholder when replacing the node tree', () => {
  const dir = scratch()
  try {
    const extract = path.join(dir, 'extract')
    const top = path.join(extract, `node-${NODE_VERSION}-win-x64`)
    fs.mkdirSync(top, { recursive: true })
    fs.writeFileSync(path.join(top, 'node.exe'), 'node binary')
    const nodeDir = path.join(dir, 'runtime', 'shell', 'node')
    fs.mkdirSync(nodeDir, { recursive: true })
    const keep = path.join(nodeDir, '.keep')
    fs.writeFileSync(keep, '# placeholder\n')

    promoteNodeExtraction(extract, nodeDir)

    assert.equal(fs.readFileSync(keep, 'utf8'), '# placeholder\n')
    assert.equal(fs.readFileSync(path.join(nodeDir, 'node.exe'), 'utf8'), 'node binary')
  } finally {
    remove(dir)
  }
})

test('parseArgs understands dry-run and custom runtime/cache directories', () => {
  assert.deepEqual(parseArgs(['--dry-run']), {
    dryRun: true,
    help: false,
    force: false,
    runtimeRoot: undefined,
    cacheDir: undefined,
  })
  const custom = parseArgs([
    '--dry-run',
    '--runtime-dir',
    'C:/tmp/runtime',
    '--cache-dir',
    'C:/tmp/cache',
    '--force',
  ])
  assert.equal(custom.dryRun, true)
  assert.equal(custom.runtimeRoot, 'C:/tmp/runtime')
  assert.equal(custom.cacheDir, 'C:/tmp/cache')
  assert.equal(custom.force, true)
})

test('dry-run prints the pinned plan and writes nothing', async () => {
  const dir = scratch()
  try {
    const root = path.join(dir, 'runtime', 'shell')
    const cache = path.join(dir, 'cache')
    const lines = []
    const result = await prepare(
      { dryRun: true, runtimeRoot: root, cacheDir: cache },
      {
        log: (line) => lines.push(line),
        download: () => assert.fail('dry-run must not download'),
        extract: () => assert.fail('dry-run must not extract'),
      },
    )

    const text = lines.join('\n')
    assert.equal(result.dryRun, true)
    assert.equal(result.npmVersion, BUNDLED_NPM_VERSION)
    assert.equal(result.packageSpec, undefined, 'no package is installed by this script')
    assert.match(text, new RegExp(`Node ${NODE_VERSION.replaceAll('.', '\\.')}`))
    assert.match(text, new RegExp(NODE_ZIP_SHA256))
    assert.ok(text.includes(path.join(root, 'node', 'node.exe')), text)
    assert.match(text, /runtime\/shell/)
    assert.doesNotMatch(text, /npm prefix|package ->/)
    assert.equal(fs.existsSync(root), false)
    assert.equal(fs.existsSync(cache), false)
  } finally {
    remove(dir)
  }
})

test('the CLI --dry-run exits 0 without touching the network or disk', () => {
  const dir = scratch()
  try {
    const root = path.join(dir, 'runtime', 'shell')
    const cache = path.join(dir, 'cache')
    const result = spawnSync(
      process.execPath,
      [SCRIPT, '--dry-run', '--runtime-dir', root, '--cache-dir', cache],
      { encoding: 'utf8' },
    )

    assert.equal(result.status, 0, result.stderr)
    assert.match(result.stdout, /dry-run/i)
    assert.match(result.stdout, /npm \d+\.\d+\.\d+ bundled/)
    assert.equal(fs.existsSync(root), false)
    assert.equal(fs.existsSync(cache), false)
  } finally {
    remove(dir)
  }
})
