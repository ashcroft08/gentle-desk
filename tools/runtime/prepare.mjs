#!/usr/bin/env node
// Build/release-time preparation of the bundled Windows Node runtime (gentle-
// shell-only T2, S2; gentle-shell-machine). It downloads a pinned Node LTS
// win-x64 archive, verifies its sha256 against the constant below, and extracts
// it to `apps/desktop/src-tauri/runtime/shell/node/` (the npm version pinned
// inside that Node archive; print it with `--dry-run`).
//
// The bundle ships portable Node only, never a private gentle-pi copy: this
// Node/npm is the tool that installs and updates the machine's global
// `gentle-shell` (`npm install -g gentle-pi --prefix <global npm prefix>`).
//
// Installed layout (shipped by `bundle.resources` in tauri.conf.json and placed
// beside the app executable by NSIS):
//
//   <install dir>/runtime/shell/
//     node/node.exe
//     node/npm.cmd
//     node/node_modules/npm/...
//
// `crates/backend/src/launcher.rs` resolves the machine's global `gentle-shell`
// (`GENTLE_SHELL_BIN`, then `PATH`, then `%APPDATA%\npm`) and only uses this
// runtime for the Node/npm environment of its children.
//
// The download is cached under `tools/runtime/.cache/` so CI can cache the zip;
// the script is idempotent and re-runnable. `--dry-run` prints the pinned plan
// without touching the network or the filesystem.

import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const NODE_VERSION = 'v24.11.1'
export const NODE_ZIP_NAME = `node-${NODE_VERSION}-win-x64.zip`
export const NODE_ZIP_SHA256 =
  '5355ae6d7c49eddcfde7d34ac3486820600a831bf81dc3bdca5c8db6a9bb0e76'
export const NODE_DIST_BASE = `https://nodejs.org/dist/${NODE_VERSION}`
export const NODE_ZIP_URL = `${NODE_DIST_BASE}/${NODE_ZIP_NAME}`
// npm ships inside the pinned Node distribution; this is its version there
// (measured with `node --version` / `npm --version` from the same release).
export const BUNDLED_NPM_VERSION = '11.6.2'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const REPO_ROOT = path.resolve(HERE, '..', '..')
export const DEFAULT_RUNTIME_ROOT = path.join(
  REPO_ROOT,
  'apps',
  'desktop',
  'src-tauri',
  'runtime',
  'shell',
)
export const DEFAULT_CACHE_DIR = path.join(HERE, '.cache')

const NODE_MARKER = '.gentle-node-version'

export function runtimeLayout(runtimeRoot = DEFAULT_RUNTIME_ROOT) {
  const root = path.resolve(runtimeRoot)
  const node = path.join(root, 'node')
  return {
    root,
    node,
    nodeExe: path.join(node, 'node.exe'),
    npmCli: path.join(node, 'node_modules', 'npm', 'bin', 'npm-cli.js'),
    nodeUrl: NODE_ZIP_URL,
    zipName: NODE_ZIP_NAME,
  }
}

export function sha256File(file) {
  return createHash('sha256').update(fs.readFileSync(file)).digest('hex')
}

export function verifySha256(file, expected) {
  const want = String(expected).trim().toLowerCase()
  const actual = sha256File(file).toLowerCase()
  if (actual !== want) {
    throw new Error(`sha256 mismatch for ${file}: expected ${want}, got ${actual}`)
  }
  return actual
}

function findNodeRoot(dir) {
  if (fs.existsSync(path.join(dir, 'node.exe'))) return dir
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (!entry.isDirectory()) continue
    const candidate = path.join(dir, entry.name)
    if (fs.existsSync(path.join(candidate, 'node.exe'))) return candidate
  }
  return null
}

export function promoteNodeExtraction(extractDir, nodeDir) {
  const source = findNodeRoot(extractDir)
  if (!source) {
    throw new Error(`the extracted Node archive at ${extractDir} has no node.exe`)
  }
  fs.mkdirSync(path.dirname(nodeDir), { recursive: true })
  // The tracked `node/.keep` placeholder keeps the directory present on a
  // clean checkout; replacing the tree must not turn it into a deletion.
  const keep = path.join(nodeDir, '.keep')
  const placeholder = fs.existsSync(keep) ? fs.readFileSync(keep) : null
  fs.rmSync(nodeDir, { recursive: true, force: true })
  try {
    fs.renameSync(source, nodeDir)
  } catch {
    fs.cpSync(source, nodeDir, { recursive: true })
    fs.rmSync(source, { recursive: true, force: true })
  }
  fs.writeFileSync(path.join(nodeDir, NODE_MARKER), `${NODE_VERSION}\n`)
  if (placeholder !== null) fs.writeFileSync(keep, placeholder)
  return nodeDir
}

function nodePrepared(layout) {
  try {
    return (
      fs.statSync(layout.nodeExe).isFile() &&
      fs.readFileSync(path.join(layout.node, NODE_MARKER), 'utf8').trim() === NODE_VERSION
    )
  } catch {
    return false
  }
}

export function parseArgs(argv) {
  const options = {
    dryRun: false,
    help: false,
    force: false,
    runtimeRoot: undefined,
    cacheDir: undefined,
  }
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]
    if (arg === '--dry-run') options.dryRun = true
    else if (arg === '--help' || arg === '-h') options.help = true
    else if (arg === '--force') options.force = true
    else if (arg === '--runtime-dir' || arg === '--cache-dir') {
      const value = argv[i + 1]
      if (!value) throw new Error(`${arg} needs a directory`)
      i += 1
      if (arg === '--runtime-dir') options.runtimeRoot = value
      else options.cacheDir = value
    } else if (arg.startsWith('--runtime-dir=')) {
      options.runtimeRoot = arg.slice('--runtime-dir='.length)
    } else if (arg.startsWith('--cache-dir=')) {
      options.cacheDir = arg.slice('--cache-dir='.length)
    } else {
      throw new Error(`unknown option: ${arg}`)
    }
  }
  return options
}

function escapePowerShell(value) {
  return value.replace(/'/g, "''")
}

function extractZip(zip, dest) {
  fs.mkdirSync(dest, { recursive: true })
  if (process.platform === 'win32') {
    // Call the .NET extractor directly: Expand-Archive -Force asks for a
    // three-argument ExtractToDirectory overload that the runner's PowerShell
    // (.NET Framework/Windows PowerShell archive module) does not have, and the
    // destination is always a fresh scratch directory that needs no overwrite.
    const script =
      `Add-Type -AssemblyName System.IO.Compression.FileSystem; ` +
      `[System.IO.Compression.ZipFile]::ExtractToDirectory(` +
      `'${escapePowerShell(zip)}', '${escapePowerShell(dest)}')`
    const result = spawnSync(
      'powershell.exe',
      ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command', script],
      { stdio: 'inherit' },
    )
    if (result.status !== 0) {
      throw new Error(`zip extraction failed with status ${result.status}`)
    }
    return
  }
  const result = spawnSync('unzip', ['-q', '-o', zip, '-d', dest], { stdio: 'inherit' })
  if (result.status !== 0) {
    throw new Error(`unzip failed with status ${result.status}`)
  }
}

async function downloadFile(url, dest) {
  const response = await fetch(url)
  if (!response.ok) {
    throw new Error(`download failed (${response.status} ${response.statusText}): ${url}`)
  }
  const bytes = Buffer.from(await response.arrayBuffer())
  fs.writeFileSync(dest, bytes)
}

export async function prepare(options = {}, deps = {}) {
  const opts = { ...parseArgs([]), ...options }
  const layout = runtimeLayout(opts.runtimeRoot ?? DEFAULT_RUNTIME_ROOT)
  const cacheDir = path.resolve(opts.cacheDir ?? DEFAULT_CACHE_DIR)
  const cacheZip = path.join(cacheDir, NODE_ZIP_NAME)
  const log = deps.log ?? ((line) => console.log(line))
  const download = deps.download ?? downloadFile
  const extract = deps.extract ?? extractZip

  log(`prepare: shell runtime layout runtime/shell (${layout.root})`)
  log(
    `prepare: Node ${NODE_VERSION} (win-x64) sha256 ${NODE_ZIP_SHA256}; ` +
      `npm ${BUNDLED_NPM_VERSION} bundled`,
  )
  log(`prepare: node -> ${layout.nodeExe}`)

  if (opts.dryRun) {
    log('prepare: dry-run: no download, no extraction was performed')
    return {
      dryRun: true,
      layout,
      nodeVersion: NODE_VERSION,
      sha256: NODE_ZIP_SHA256,
      npmVersion: BUNDLED_NPM_VERSION,
    }
  }

  let cached = false
  if (!opts.force && fs.existsSync(cacheZip)) {
    try {
      verifySha256(cacheZip, NODE_ZIP_SHA256)
      cached = true
      log(`prepare: reusing verified download ${cacheZip}`)
    } catch (error) {
      log(`prepare: cached archive rejected: ${error.message}`)
    }
  }
  if (!cached) {
    fs.mkdirSync(cacheDir, { recursive: true })
    log(`prepare: downloading ${NODE_ZIP_URL}`)
    await download(NODE_ZIP_URL, cacheZip)
    const digest = verifySha256(cacheZip, NODE_ZIP_SHA256)
    log(`prepare: verified sha256 ${digest}`)
  }

  if (!opts.force && nodePrepared(layout)) {
    log(`prepare: reusing Node ${NODE_VERSION} at ${layout.node}`)
  } else {
    const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'gentle-runtime-'))
    try {
      log(`prepare: extracting ${NODE_ZIP_NAME} -> ${layout.node}`)
      extract(cacheZip, scratch)
      promoteNodeExtraction(scratch, layout.node)
    } finally {
      fs.rmSync(scratch, { recursive: true, force: true })
    }
  }

  const npmVersion = BUNDLED_NPM_VERSION
  log(
    `prepare: prepared Node ${NODE_VERSION} ` +
      `(npm ${npmVersion}) at runtime/shell/node`,
  )
  return {
    dryRun: false,
    layout,
    nodeVersion: NODE_VERSION,
    sha256: NODE_ZIP_SHA256,
    npmVersion,
  }
}

const HELP = `Prepare the bundled Windows Node runtime (gentle-shell-machine).

Usage: node tools/runtime/prepare.mjs [options]

Options:
  --dry-run                 print the pinned plan and write nothing
  --runtime-dir <dir>       runtime/shell directory to populate (default: apps/desktop/src-tauri/runtime/shell)
  --cache-dir <dir>         download cache directory (default: tools/runtime/.cache)
  --force                   redownload and replace Node even when already prepared
  -h, --help                show this help
`

export async function main(argv = process.argv.slice(2)) {
  const options = parseArgs(argv)
  if (options.help) {
    process.stdout.write(HELP)
    return
  }
  await prepare(options)
}

const invoked = process.argv[1] ? path.resolve(process.argv[1]) : ''
const self = fileURLToPath(import.meta.url)
if (invoked && invoked.toLowerCase() === self.toLowerCase()) {
  main().catch((error) => {
    console.error(`prepare: ${error.message}`)
    process.exitCode = 1
  })
}
