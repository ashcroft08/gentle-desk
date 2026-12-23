// Tests for the generated docs generator (docs-system T3, S2-S4). They parse
// the real repository sources, check the rendered documents and exercise the
// write/--check CLI in a temporary repository copy so the working tree is
// never modified.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

import {
  GENERATED_MARKER,
  SOURCE_PATHS,
  buildGeneratedDocs,
  extractExportedTypes,
  main,
  parseBindings,
  parsePhoneAccess,
} from './gen.mjs'

const REPO_ROOT = fileURLToPath(new URL('../../', import.meta.url))
const SCRIPT = fileURLToPath(new URL('./gen.mjs', import.meta.url))
const BINDINGS = path.join(REPO_ROOT, SOURCE_PATHS.bindings)
const ACCESS = path.join(REPO_ROOT, SOURCE_PATHS.phoneAccess)
const CONTRACT = path.join(REPO_ROOT, SOURCE_PATHS.phoneContract)

function makeTempRoot() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gentle-docs-gen-test-'))
  for (const relative of Object.values(SOURCE_PATHS)) {
    const target = path.join(root, relative)
    fs.mkdirSync(path.dirname(target), { recursive: true })
    fs.copyFileSync(path.join(REPO_ROOT, relative), target)
  }
  return root
}

function runCli(root, args = []) {
  return spawnSync(process.execPath, [SCRIPT, ...args], {
    cwd: root,
    encoding: 'utf8',
  })
}

test('parseBindings extracts commands, events, intents and types from the real bindings.ts', () => {
  const source = fs.readFileSync(BINDINGS, 'utf8')
  const parsed = parseBindings(source)
  const invokeCount = [
    ...source.matchAll(/__TAURI_INVOKE(?:<[^>]*>)?\("/g),
  ].length

  assert.equal(parsed.commands.length, invokeCount)
  assert.equal(
    new Set(parsed.commands.map((command) => command.wire)).size,
    parsed.commands.length,
  )
  assert.deepEqual(
    parsed.commands.find((command) => command.name === 'getBadge'),
    {
      name: 'getBadge',
      wire: 'get_badge',
      params: 'chatId: string',
      success: 'ChatBadge',
      error: null,
    },
  )
  const dispatch = parsed.commands.find(
    (command) => command.name === 'dispatchIntent',
  )
  assert.equal(dispatch.wire, 'dispatch_intent')
  assert.equal(dispatch.params, 'intent: UiIntent_Deserialize')
  assert.equal(dispatch.success, 'ViewState_Serialize')
  assert.equal(dispatch.error, 'string')
  assert.ok(
    parsed.commands.some(
      (command) =>
        command.name === 'terminalStart' && command.wire === 'terminal_start',
    ),
  )
  assert.deepEqual(
    parsed.events.find((event) => event.name === 'stateChanged'),
    {
      name: 'stateChanged',
      wire: 'state-changed',
      listen: 'StateChanged_Serialize',
      emit: 'StateChanged_Deserialize',
    },
  )
  assert.equal(
    parsed.types.length,
    [...source.matchAll(/^export type /gm)].length,
  )
  assert.ok(parsed.types.includes('ViewState'))
  assert.ok(parsed.types.includes('ViewState_Serialize'))
  assert.ok(parsed.intents.includes('SendPrompt'))
  assert.ok(parsed.intents.includes('ShowThreadLatest'))
  assert.equal(new Set(parsed.intents).size, parsed.intents.length)
})

test('parsePhoneAccess extracts routes, admission pipeline, limits and constants from access.rs', () => {
  const source = fs.readFileSync(ACCESS, 'utf8')
  const parsed = parsePhoneAccess(source, { hubPathPrefix: '/hub/v1' })
  const readPaths = parsed.routes.reads.map((route) => route.path)

  assert.equal(parsed.hubPathPrefix, '/hub/v1')
  assert.ok(readPaths.includes('/<prefix>/api/ping'))
  assert.ok(readPaths.includes('/<prefix>/api/chat?id=<chat>'))
  assert.ok(readPaths.includes('/<prefix>/api/session?id=<opaque>&before=<n>'))
  assert.ok(readPaths.includes('/<prefix>/api/settings/export'))
  assert.ok(readPaths.includes('/<prefix>/api/push/key'))
  assert.ok(readPaths.includes('/<prefix>/api/machines'))
  assert.deepEqual(
    parsed.routes.actions.find(
      (route) => route.path === '/<prefix>/api/send',
    ),
    { method: 'POST', path: '/<prefix>/api/send', variant: 'Send' },
  )
  assert.ok(
    parsed.routes.actions.some(
      (route) =>
        route.path === '/<prefix>/api/settings/push/test' &&
        route.variant === 'SettingsAction(Kind::SettingsPushTest)',
    ),
  )
  assert.deepEqual(
    parsed.routes.pushWrites.map((route) => route.path),
    ['/<prefix>/api/push/subscribe', '/<prefix>/api/push/unsubscribe'],
  )
  assert.deepEqual(parsed.routes.proxies, [
    {
      methods: ['GET', 'HEAD', 'POST'],
      path: '/<prefix>/api/m/<machine-id>/<rest>',
      variant: 'MachineProxy',
    },
  ])
  assert.deepEqual(parsed.routes.assets, [
    { method: 'GET', path: '/<prefix>/<path>', variant: 'Asset' },
  ])
  assert.equal(
    parsed.routes.totalApi,
    parsed.routes.reads.length +
      parsed.routes.actions.length +
      parsed.routes.pushWrites.length +
      parsed.routes.proxies.length,
  )
  assert.deepEqual(parsed.admissionPipeline, [
    'admission::peer',
    'self.facts()',
    'admission::host',
    'admission::login',
    'admission::prefix_allows',
    'admission::samesite',
    'admission::content_type',
    'route()',
    'admission::route_body_length',
  ])
  assert.deepEqual(parsed.hubAdmissionPipeline, [
    'hub_agent.authorized()',
    'admission::peer',
    'self.facts()',
    'admission::host',
    'admission::login',
    'admission::samesite',
    'admission::content_type',
    'route_under(HUB_PATH_PREFIX)',
    'admission::route_body_length',
  ])
  assert.ok(
    parsed.bodyLimits.some(
      (limit) =>
        limit.route === 'Self::Upload' &&
        limit.limit === 'MAX_UPLOAD_BODY_BYTES',
    ),
  )
  assert.ok(
    parsed.bodyLimits.some(
      (limit) =>
        limit.route === 'Self::New' && limit.limit === 'MAX_NEW_BODY_BYTES',
    ),
  )
  assert.ok(
    parsed.bodyLimits.some(
      (limit) =>
        limit.route === 'Self::MachineProxy { target, .. }' &&
        limit.limit === 'proxy_body_limit(target, limits)',
    ),
  )
  assert.deepEqual(parsed.proxyBodyLimits, [
    { target: 'api/upload', limit: 'MAX_UPLOAD_BODY_BYTES' },
    { target: 'api/new', limit: 'MAX_NEW_BODY_BYTES' },
    { target: '_', limit: 'limits.max_body_bytes' },
  ])
  assert.ok(
    parsed.constants.some(
      (constant) =>
        constant.name === 'MAX_QUERY_VALUE_BYTES' && constant.value === '1024',
    ),
  )
})

test('extractExportedTypes returns every exported type name from the real phone contract', () => {
  const source = fs.readFileSync(CONTRACT, 'utf8')
  const names = extractExportedTypes(source)

  assert.equal(names.length, [...source.matchAll(/^export type /gm)].length)
  assert.equal(new Set(names).size, names.length)
  assert.ok(names.includes('PhoneChatView'))
  assert.ok(names.includes('ChatProfileAgentView'))
})

test('buildGeneratedDocs renders marker, regeneration command, sources and known entries', () => {
  const docs = buildGeneratedDocs(REPO_ROOT)
  assert.deepEqual(
    docs.map((doc) => doc.path),
    ['docs/api/ipc-contract.md', 'docs/api/phone-http.md'],
  )

  const ipc = docs[0].content
  const bindings = parseBindings(fs.readFileSync(BINDINGS, 'utf8'))
  assert.equal(ipc.split('\n')[0], GENERATED_MARKER)
  assert.ok(ipc.includes('node tools/docs/gen.mjs'))
  assert.ok(ipc.includes(SOURCE_PATHS.bindings))
  assert.ok(ipc.includes('getBadge'))
  assert.ok(ipc.includes('get_badge'))
  assert.ok(ipc.includes('dispatchIntent'))
  assert.ok(ipc.includes('dispatch_intent'))
  assert.ok(ipc.includes('state-changed'))
  assert.ok(ipc.includes('SendPrompt'))
  assert.ok(ipc.includes('ViewState'))
  assert.ok(ipc.includes('AttachmentView'))
  assert.ok(
    ipc.includes(
      '| Exported command functions (`commands`) | ' +
        bindings.commands.length +
        ' |',
    ),
  )
  assert.ok(
    ipc.includes('| Exported events (`events`) | ' + bindings.events.length + ' |'),
  )
  assert.ok(
    ipc.includes('| `UiIntent` variants | ' + bindings.intents.length + ' |'),
  )
  assert.ok(
    ipc.includes('| Exported types | ' + bindings.types.length + ' |'),
  )

  const phone = docs[1].content
  const access = parsePhoneAccess(fs.readFileSync(ACCESS, 'utf8'), {
    hubPathPrefix: '/hub/v1',
  })
  const contractTypes = extractExportedTypes(
    fs.readFileSync(CONTRACT, 'utf8'),
  )
  assert.equal(phone.split('\n')[0], GENERATED_MARKER)
  assert.ok(phone.includes('node tools/docs/gen.mjs'))
  assert.ok(phone.includes(SOURCE_PATHS.phoneAccess))
  assert.ok(phone.includes(SOURCE_PATHS.hubAgent))
  assert.ok(phone.includes(SOURCE_PATHS.phoneContract))
  assert.ok(phone.includes('`GET`'))
  assert.ok(phone.includes('/<prefix>/api/ping'))
  assert.ok(phone.includes('/<prefix>/api/chat?id=<chat>'))
  assert.ok(phone.includes('/<prefix>/api/machines'))
  assert.ok(phone.includes('/<prefix>/api/m/<machine-id>/<rest>'))
  assert.ok(phone.includes('/<prefix>/api/send'))
  assert.ok(phone.includes('/<prefix>/api/settings/push/test'))
  assert.ok(phone.includes('/<prefix>/api/push/subscribe'))
  assert.ok(phone.includes('/<prefix>/<path>'))
  assert.ok(phone.includes('/hub/v1'))
  assert.ok(phone.includes('GET /hub/v1/api/machines'))
  assert.ok(phone.includes('MachineProxy'))
  assert.ok(phone.includes('admission::route_body_length'))
  assert.ok(phone.includes('hub_agent.authorized'))
  assert.ok(phone.includes('route_under(HUB_PATH_PREFIX)'))
  assert.ok(phone.includes('MAX_UPLOAD_BODY_BYTES'))
  assert.ok(phone.includes('MAX_QUERY_VALUE_BYTES'))
  assert.ok(
    phone.includes(
      '| Total API routes (`/<prefix>/api/...`) | ' +
        access.routes.totalApi +
        ' |',
    ),
  )
  assert.ok(
    phone.includes(
      '| Exported phone contract types | ' + contractTypes.length + ' |',
    ),
  )
  assert.ok(phone.includes('PhoneChatView'))
  assert.ok(phone.includes('ChatProfileAgentView'))
})

test('buildGeneratedDocs is deterministic', () => {
  const first = buildGeneratedDocs(REPO_ROOT)
  const second = buildGeneratedDocs(REPO_ROOT)
  assert.deepEqual(second, first)
})

test('the generated docs in the repository are current (main --check exits 0)', () => {
  const stdout = []
  const stderr = []
  const code = main(['--check'], {
    root: REPO_ROOT,
    stdout: { write: (text) => stdout.push(text) },
    stderr: { write: (text) => stderr.push(text) },
  })
  assert.equal(code, 0, `${stdout.join('')}\n${stderr.join('')}`)
})

test('--check reports missing and stale files and write regenerates them in a temp root', () => {
  const root = makeTempRoot()
  try {
    let result = runCli(root, ['--check'])
    assert.equal(result.status, 1, result.stderr)
    assert.match(`${result.stdout}\n${result.stderr}`, /missing/)
    assert.equal(
      fs.existsSync(path.join(root, 'docs/api/ipc-contract.md')),
      false,
    )

    result = runCli(root)
    assert.equal(result.status, 0, result.stderr)
    for (const relative of [
      'docs/api/ipc-contract.md',
      'docs/api/phone-http.md',
    ]) {
      assert.ok(
        fs
          .readFileSync(path.join(root, relative), 'utf8')
          .startsWith(GENERATED_MARKER),
      )
    }

    result = runCli(root, ['--check'])
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`)

    const target = path.join(root, 'docs/api/ipc-contract.md')
    fs.appendFileSync(target, '\n<!-- tampered -->\n')
    result = runCli(root, ['--check'])
    assert.equal(result.status, 1, result.stdout)
    assert.match(
      `${result.stdout}\n${result.stderr}`,
      /docs\/api\/ipc-contract\.md/,
    )
    assert.match(
      `${result.stdout}\n${result.stderr}`,
      /node tools\/docs\/gen\.mjs/,
    )
    assert.ok(fs.readFileSync(target, 'utf8').includes('<!-- tampered -->'))

    result = runCli(root)
    assert.equal(result.status, 0, result.stderr)
    result = runCli(root, ['--check'])
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`)
  } finally {
    fs.rmSync(root, { recursive: true, force: true })
  }
})

test('--check accepts CRLF checkouts of the generated docs (Windows autocrlf)', () => {
  const root = makeTempRoot()
  try {
    assert.equal(runCli(root).status, 0)
    for (const relative of [
      'docs/api/ipc-contract.md',
      'docs/api/phone-http.md',
    ]) {
      const file = path.join(root, relative)
      fs.writeFileSync(
        file,
        fs.readFileSync(file, 'utf8').replace(/\n/g, '\r\n'),
        'utf8',
      )
    }
    const result = runCli(root, ['--check'])
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`)
  } finally {
    fs.rmSync(root, { recursive: true, force: true })
  }
})
