#!/usr/bin/env node
// Build/release-time preparation of the bundled Windows shell runtime (gentle-
// shell-only T2, S2). It downloads a pinned Node LTS win-x64 archive, verifies
// its sha256 against the constant below, extracts it to
// `apps/desktop/src-tauri/runtime/shell/node/`, and installs the `gentle-pi`
// package into the local npm prefix `apps/desktop/src-tauri/runtime/shell/app/`
// with the bundled npm (the npm version pinned inside that Node archive; print
// it with `--dry-run`).
//
// Installed layout (shipped by `bundle.resources` in tauri.conf.json and placed
// beside the app executable by NSIS):
//
//   <install dir>/runtime/shell/
//     node/node.exe
//     node/npm.cmd
//     node/node_modules/npm/...
//     app/node_modules/gentle-pi/...
//     app/gentle-shell.cmd (+ other npm bin shims)
//
// `crates/backend/src/launcher.rs` resolves `<exe dir>/runtime/shell` first and
// falls back to PATH / GENTLE_SHELL_BIN for development builds without it.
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
export const GENTLE_PI_PACKAGE = 'gentle-pi'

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
  const app = path.join(root, 'app')
  return {
    root,
    node,
    app,
    nodeExe: path.join(node, 'node.exe'),
    npmCli: path.join(node, 'node_modules', 'npm', 'bin', 'npm-cli.js'),
    gentlePackage: path.join(app, 'node_modules', GENTLE_PI_PACKAGE),
    packageJson: path.join(app, 'node_modules', GENTLE_PI_PACKAGE, 'package.json'),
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
  fs.rmSync(nodeDir, { recursive: true, force: true })
  try {
    fs.renameSync(source, nodeDir)
  } catch {
    fs.cpSync(source, nodeDir, { recursive: true })
    fs.rmSync(source, { recursive: true, force: true })
  }
  fs.writeFileSync(path.join(nodeDir, NODE_MARKER), `${NODE_VERSION}\n`)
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

function npmEnv(layout) {
  const sep = path.delimiter
  const pathParts = [layout.node, layout.app]
  if (process.env.PATH) pathParts.push(process.env.PATH)
  return {
    ...process.env,
    PATH: pathParts.join(sep),
    npm_config_prefix: layout.app,
  }
}

function readJsonVersion(file) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8')).version ?? null
  } catch {
    return null
  }
}

function installGentlePi(layout, packageSpec, log, run = spawnSync) {
  const result = run(
    layout.nodeExe,
    [layout.npmCli, 'install', '-g', packageSpec, '--prefix', layout.app],
    { env: npmEnv(layout), stdio: 'inherit' },
  )
  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(`npm install -g ${packageSpec} failed with status ${result.status}`)
  }
  if (!fs.existsSync(layout.packageJson)) {
    throw new Error(`npm finished but ${layout.packageJson} is missing`)
  }
  return readJsonVersion(layout.packageJson)
}

export async function prepare(options = {}, deps = {}) {
  const opts = { ...parseArgs([]), ...options }
  const layout = runtimeLayout(opts.runtimeRoot ?? DEFAULT_RUNTIME_ROOT)
  const cacheDir = path.resolve(opts.cacheDir ?? DEFAULT_CACHE_DIR)
  const cacheZip = path.join(cacheDir, NODE_ZIP_NAME)
  const packageVersion = process.env.GENTLE_PI_VERSION?.trim()
  const packageSpec = opts.packageSpec ?? (packageVersion ? `${GENTLE_PI_PACKAGE}@${packageVersion}` : GENTLE_PI_PACKAGE)
  const log = deps.log ?? ((line) => console.log(line))
  const download = deps.download ?? downloadFile
  const extract = deps.extract ?? extractZip
  const runNpm =
    deps.runNpm ?? ((target, spec, say) => installGentlePi(target, spec, say))

  log(`prepare: shell runtime layout runtime/shell (${layout.root})`)
  log(
    `prepare: Node ${NODE_VERSION} (win-x64) sha256 ${NODE_ZIP_SHA256}; ` +
      `npm ${BUNDLED_NPM_VERSION} bundled`,
  )
  log(`prepare: node -> ${layout.nodeExe}`)
  log(`prepare: npm prefix -> ${layout.app}`)
  log(`prepare: package -> ${packageSpec}`)

  if (opts.dryRun) {
    log('prepare: dry-run: no download, no extraction, no install was performed')
    return {
      dryRun: true,
      layout,
      nodeVersion: NODE_VERSION,
      sha256: NODE_ZIP_SHA256,
      packageSpec,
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

  fs.mkdirSync(layout.app, { recursive: true })
  log(`prepare: installing ${packageSpec} into ${layout.app}`)
  const gentleVersion = runNpm(layout, packageSpec, log)
  const npmVersion = BUNDLED_NPM_VERSION
  log(
    `prepare: prepared gentle-pi ${gentleVersion ?? '(version unknown)'} ` +
      `(npm ${npmVersion}) at runtime/shell`,
  )
  return {
    dryRun: false,
    layout,
    nodeVersion: NODE_VERSION,
    sha256: NODE_ZIP_SHA256,
    packageSpec,
    npmVersion,
    gentleVersion,
  }
}

const HELP = `Prepare the bundled Windows shell runtime (gentle-shell-only T2).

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
