// Unit and CLI tests of the project-owned documentation gate (docs-system T1,
// S1-S4). Pure parsing/matching logic is exercised directly; filesystem and
// git behavior runs against throwaway repositories in the system temp dir and
// never reaches the network. D2 compilation tests skip only when the local d2
// CLI is absent.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

import {
  GENERATED_MARKER,
  checkProject,
  extractD2Blocks,
  findBrokenLinks,
  matchGlob,
  parseFrontMatter,
  validateFrontMatter,
} from './check.mjs'

const SCRIPT = fileURLToPath(new URL('./check.mjs', import.meta.url))
const REPO_ROOT = fileURLToPath(new URL('../..', import.meta.url))

function scratch() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'gentle-docs-test-'))
}

function remove(dir) {
  fs.rmSync(dir, { recursive: true, force: true })
}

function write(root, rel, content) {
  const target = path.join(root, rel)
  fs.mkdirSync(path.dirname(target), { recursive: true })
  fs.writeFileSync(target, content)
  return target
}

function git(root, args) {
  const result = spawnSync('git', args, { cwd: root, encoding: 'utf8' })
  assert.equal(result.status, 0, `git ${args.join(' ')} failed: ${result.stderr}`)
  return result.stdout.trim()
}

function initRepo(root) {
  git(root, ['init', '-b', 'main'])
  git(root, ['config', 'user.email', 'test@example.com'])
  git(root, ['config', 'user.name', 'Test'])
}

function commit(root, message) {
  git(root, ['add', '-A'])
  git(root, ['commit', '-m', message])
  return git(root, ['rev-parse', 'HEAD'])
}

function frontMatter(fields) {
  return [
    '---',
    `title: ${fields.title ?? 'Document'}`,
    `owner: ${fields.owner ?? 'docs'}`,
    'sources:',
    ...(fields.sources ?? ['src/**']).map((source) => `  - ${source}`),
    `verified: ${fields.verified ?? '0000000'}`,
    `status: ${fields.status ?? 'current'}`,
    '---',
    '',
    `# ${fields.title ?? 'Document'}`,
    '',
  ].join('\n')
}

const D2_AVAILABLE = spawnSync('d2', ['--version'], { encoding: 'utf8' }).status === 0

test('parseFrontMatter reads block and flow lists, quotes and comments, and reports a missing block', () => {
  const block = parseFrontMatter(
    [
      '---',
      'title: "Architecture"',
      'owner: docs',
      'sources:',
      '  - apps/**',
      '  - "crates/*.rs" # comment',
      'verified: abc1234',
      'status: current',
      '---',
      '# Body',
      '',
    ].join('\n'),
  )
  assert.equal(block.hasFrontMatter, true)
  assert.deepEqual(block.data, {
    title: 'Architecture',
    owner: 'docs',
    sources: ['apps/**', 'crates/*.rs'],
    verified: 'abc1234',
    status: 'current',
  })
  assert.deepEqual(validateFrontMatter(block.data, { parseErrors: block.errors }), [])

  const flow = parseFrontMatter(
    [
      '---',
      'title: x',
      'owner: y',
      'sources: [a/**, "b/**"]',
      'verified: 1234567',
      'status: draft',
      '---',
      '',
    ].join('\n'),
  )
  assert.deepEqual(flow.data.sources, ['a/**', 'b/**'])

  const missing = parseFrontMatter('# No front matter\n')
  assert.equal(missing.hasFrontMatter, false)
  assert.ok(missing.errors.length > 0)

  const invalid = validateFrontMatter({
    title: '',
    owner: 'docs',
    sources: [],
    verified: 'nope',
    status: 'done',
  })
  assert.equal(invalid.length, 4)
  assert.ok(invalid.some((message) => message.includes('title')))
  assert.ok(invalid.some((message) => message.includes('sources')))
  assert.ok(invalid.some((message) => message.includes('verified')))
  assert.ok(invalid.some((message) => message.includes('status')))
})

test('matchGlob handles **, *, ?, literal paths and directory boundaries', () => {
  assert.equal(matchGlob('docs/**/*.md', 'docs/a.md'), true)
  assert.equal(matchGlob('docs/**/*.md', 'docs/x/y/a.md'), true)
  assert.equal(matchGlob('docs/**/*.md', 'docs/a.txt'), false)
  assert.equal(matchGlob('src/*.ts', 'src/a.ts'), true)
  assert.equal(matchGlob('src/*.ts', 'src/nested/a.ts'), false)
  assert.equal(matchGlob('src/**', 'src/a.ts'), true)
  assert.equal(matchGlob('src/**', 'src/nested/a.ts'), true)
  assert.equal(matchGlob('src/?at.ts', 'src/cat.ts'), true)
  assert.equal(matchGlob('src/?at.ts', 'src/coat.ts'), false)
  assert.equal(matchGlob('README.md', 'README.md'), true)
  assert.equal(matchGlob('README.md', 'docs/README.md'), false)
  assert.equal(matchGlob('docs/**', 'docs'), false)
  assert.equal(matchGlob('src\\**\\*.rs', 'src/a/b.rs'), true)
})

test('findBrokenLinks flags missing relative targets and ignores external links, anchors and code', () => {
  const dir = scratch()
  try {
    write(dir, 'docs/README.md', '# Docs\n')
    write(dir, 'docs/guide/README.md', '# Guide\n')
    const markdown = [
      '[ok](../README.md)',
      '[with anchor](../README.md#section)',
      '[with query](../README.md?x=1)',
      '[dir](../../docs/guide/)',
      '[missing](./nope.md)',
      '[web](https://example.com/x.md)',
      '[mail](mailto:a@b.c)',
      '[anchor](#local)',
      '[root](/absolute/path)',
      '`[inline](./nope2.md)`',
      '```md',
      '[fenced](./nope3.md)',
      '```',
      '![image](./missing.png)',
    ].join('\n')

    const findings = findBrokenLinks(dir, 'docs/guide/page.md', markdown)
    assert.equal(findings.length, 2)
    assert.ok(
      findings.every(
        (finding) =>
          finding.doc === 'docs/guide/page.md' && finding.kind === 'broken-link',
      ),
    )
    assert.ok(findings.some((finding) => finding.message.includes('./nope.md')))
    assert.ok(
      findings.some((finding) => finding.message.includes('./missing.png')),
    )
    assert.ok(
      !findings.some(
        (finding) =>
          finding.message.includes('nope2') ||
          finding.message.includes('nope3'),
      ),
    )
  } finally {
    remove(dir)
  }
})

test('extractD2Blocks finds fenced d2 blocks and ignores non-d2 fences', () => {
  const markdown = [
    '---',
    'title: x',
    '---',
    '',
    '```d2',
    'a -> b',
    '```',
    '',
    '```md',
    'example',
    '```',
    '',
    '~~~d2',
    'c -> d',
    '~~~',
    '',
  ].join('\n')

  const blocks = extractD2Blocks(markdown)
  assert.equal(blocks.length, 2)
  assert.equal(blocks[0].line, 5)
  assert.equal(blocks[0].source, 'a -> b')
  assert.equal(blocks[1].line, 13)
  assert.equal(blocks[1].source, 'c -> d')
})

test('checkProject skips templates and generated docs, checks front matter, links and uncommitted staleness', () => {
  const dir = scratch()
  try {
    initRepo(dir)
    write(dir, 'src/app.ts', 'export const a = 1\n')
    const sha = commit(dir, 'init')

    write(dir, 'docs/generated.md', `${GENERATED_MARKER}\n# Generated\n`)
    write(dir, 'docs/_templates/adr.md', '---\ntitle: <placeholder>\n---\n')
    write(
      dir,
      'docs/missing.md',
      '# No front matter\n\n[broken](./absent.md)\n',
    )
    write(
      dir,
      'docs/guide.md',
      `${frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] })}[broken](./absent.md)\n`,
    )

    let result = checkProject({ root: dir, base: 'main' })
    assert.equal(
      result.findings.filter(
        (finding) =>
          finding.doc === 'docs/missing.md' && finding.kind === 'front-matter',
      ).length,
      1,
    )
    assert.equal(
      result.findings.filter((finding) => finding.doc === 'docs/generated.md')
        .length,
      0,
    )
    assert.equal(
      result.findings.filter(
        (finding) => finding.doc === 'docs/_templates/adr.md',
      ).length,
      0,
    )
    assert.ok(
      result.findings.some(
        (finding) =>
          finding.doc === 'docs/guide.md' && finding.kind === 'broken-link',
      ),
    )
    assert.ok(
      result.findings.some(
        (finding) =>
          finding.doc === 'docs/missing.md' && finding.kind === 'broken-link',
      ),
    )
    assert.equal(
      result.findings.some((finding) => finding.kind === 'stale'),
      false,
    )

    write(dir, 'src/app.ts', 'export const a = 2\n')
    result = checkProject({ root: dir, base: 'main' })
    assert.ok(
      result.findings.some(
        (finding) =>
          finding.doc === 'docs/guide.md' && finding.kind === 'stale',
      ),
    )

    write(
      dir,
      'docs/guide.md',
      frontMatter({ title: 'Guide', verified: 'deadbeef', sources: ['src/**'] }),
    )
    result = checkProject({ root: dir, base: 'main' })
    assert.ok(
      result.findings.some(
        (finding) =>
          finding.doc === 'docs/guide.md' &&
          finding.kind === 'front-matter' &&
          finding.message.includes('deadbeef'),
      ),
    )
  } finally {
    remove(dir)
  }
})

test('uncommitted sources count for staleness whether staged or untracked', () => {
  const dir = scratch()
  try {
    initRepo(dir)
    write(dir, 'src/app.ts', 'export const a = 1\n')
    const sha = commit(dir, 'init')
    write(
      dir,
      'docs/guide.md',
      frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] }),
    )

    // A staged new source file (not committed yet) is a real change.
    write(dir, 'src/staged.ts', 'export const b = 2\n')
    git(dir, ['add', 'src/staged.ts'])
    let result = checkProject({ root: dir, base: 'main' })
    assert.ok(
      result.findings.some(
        (finding) => finding.doc === 'docs/guide.md' && finding.kind === 'stale',
      ),
    )
    git(dir, ['reset', '-q', 'HEAD', '--', 'src/staged.ts'])
    fs.rmSync(path.join(dir, 'src/staged.ts'))

    // An untracked source file is a change too.
    write(dir, 'src/loose.ts', 'export const c = 3\n')
    result = checkProject({ root: dir, base: 'main' })
    assert.ok(
      result.findings.some(
        (finding) => finding.doc === 'docs/guide.md' && finding.kind === 'stale',
      ),
    )
    fs.rmSync(path.join(dir, 'src/loose.ts'))

    result = checkProject({ root: dir, base: 'main' })
    assert.equal(
      result.findings.some((finding) => finding.kind === 'stale'),
      false,
    )
  } finally {
    remove(dir)
  }
})

test('checkProject detects sources changed on a branch since merge-base with base', () => {
  const dir = scratch()
  try {
    initRepo(dir)
    write(dir, 'src/app.ts', 'export const a = 1\n')
    const sha = commit(dir, 'init')
    write(
      dir,
      'docs/guide.md',
      frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] }),
    )
    commit(dir, 'add guide')

    git(dir, ['checkout', '-b', 'feature'])
    write(dir, 'src/app.ts', 'export const a = 2\n')
    commit(dir, 'change source without updating docs')

    const staleResult = checkProject({ root: dir, base: 'main' })
    assert.ok(
      staleResult.findings.some(
        (finding) =>
          finding.doc === 'docs/guide.md' &&
          finding.kind === 'stale' &&
          finding.message.includes('src/app.ts'),
      ),
    )

    // Re-verifying the document at the commit that changed the source clears
    // the finding even though the PR still contains the source change.
    const sourceCommit = git(dir, ['rev-parse', 'HEAD'])
    write(
      dir,
      'docs/guide.md',
      frontMatter({
        title: 'Guide',
        verified: sourceCommit,
        sources: ['src/**'],
      }),
    )
    commit(dir, 'update guide for source change')
    const verifiedResult = checkProject({ root: dir, base: 'main' })
    assert.equal(
      verifiedResult.findings.some((finding) => finding.kind === 'stale'),
      false,
    )
  } finally {
    remove(dir)
  }
})

test('check.mjs CLI emits JSON, accepts --strict, defaults --base to main and exits by findings', () => {
  const dir = scratch()
  try {
    initRepo(dir)
    write(dir, 'src/app.ts', 'x\n')
    const sha = commit(dir, 'init')
    write(
      dir,
      'docs/guide.md',
      frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] }),
    )

    let result = spawnSync(
      process.execPath,
      [SCRIPT, '--strict', '--json'],
      { cwd: dir, encoding: 'utf8' },
    )
    assert.equal(result.status, 0, result.stdout + result.stderr)
    const clean = JSON.parse(result.stdout)
    assert.deepEqual(clean.findings, [])
    assert.equal(clean.summary.findings, 0)
    assert.ok(clean.summary.documents >= 1)

    write(dir, 'docs/broken.md', '# Missing front matter\n\n[bad](./nope.md)\n')
    result = spawnSync(process.execPath, [SCRIPT, '--base', 'main', '--json'], {
      cwd: dir,
      encoding: 'utf8',
    })
    assert.equal(result.status, 1)
    const parsed = JSON.parse(result.stdout)
    assert.ok(parsed.findings.length >= 2)
    for (const finding of parsed.findings) {
      assert.deepEqual(Object.keys(finding).sort(), ['doc', 'kind', 'message'])
    }
    assert.equal(parsed.summary.findings, parsed.findings.length)
    assert.ok(parsed.summary.byKind)

    result = spawnSync(process.execPath, [SCRIPT, '--base', 'main'], {
      cwd: dir,
      encoding: 'utf8',
    })
    assert.equal(result.status, 1)
    assert.match(result.stdout, /docs\/broken\.md/)
  } finally {
    remove(dir)
  }
})

test(
  'check.mjs validates .d2 files and fenced d2 blocks with the d2 CLI',
  { skip: D2_AVAILABLE ? false : 'd2 CLI is not installed on PATH' },
  () => {
    const dir = scratch()
    try {
      initRepo(dir)
      write(dir, 'src/app.ts', 'x\n')
      const sha = commit(dir, 'init')
      write(dir, 'docs/good.d2', 'a -> b\n')
      write(
        dir,
        'docs/guide.md',
        `${frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] })}` +
          '```d2\nclient -> server\n```\n',
      )

      let result = spawnSync(
        process.execPath,
        [SCRIPT, '--base', 'main', '--json'],
        { cwd: dir, encoding: 'utf8' },
      )
      assert.equal(result.status, 0, result.stdout + result.stderr)

      write(dir, 'docs/bad.d2', 'a -> \n')
      write(
        dir,
        'docs/guide.md',
        `${frontMatter({ title: 'Guide', verified: sha, sources: ['src/**'] })}` +
          '```d2\na -> \n```\n',
      )
      result = spawnSync(process.execPath, [SCRIPT, '--base', 'main', '--json'], {
        cwd: dir,
        encoding: 'utf8',
      })
      assert.equal(result.status, 1)
      const parsed = JSON.parse(result.stdout)
      const d2Findings = parsed.findings.filter(
        (finding) => finding.kind === 'd2',
      )
      assert.equal(d2Findings.length, 2)
      assert.ok(d2Findings.some((finding) => finding.doc === 'docs/bad.d2'))
      assert.ok(
        d2Findings.some(
          (finding) =>
            finding.doc === 'docs/guide.md' &&
            /line 11/.test(finding.message),
        ),
      )
    } finally {
      remove(dir)
    }
  },
)

test('the repository ships the required templates and the UML preference file', () => {
  const templates = [
    'adr.md',
    'c4-context.md',
    'c4-containers.md',
    'c4-components.md',
    'feature.md',
    'data.md',
    'states.md',
    'flows.md',
    'deployment.md',
    'local-setup.md',
    'runbook.md',
    'config.md',
    'errors.md',
    'nfr.md',
    'auth.md',
    'data-classification.md',
    'threat-model.md',
    'glossary.md',
    'docs-readme.md',
    'uml-class.md',
  ]
  for (const name of templates) {
    const file = path.join(REPO_ROOT, 'docs', '_templates', name)
    assert.ok(fs.existsSync(file), `missing template ${name}`)
    const content = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n')
    assert.match(content, /^---\n/, `${name} must carry a front matter skeleton`)
    assert.doesNotMatch(content, /```\s*mermaid/i, `${name} must not use Mermaid`)
  }
  const prefs = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, 'docs', '.docs.json'), 'utf8'),
  )
  assert.equal(prefs.uml, false)
})
