// The token rules of the file editor's syntax highlighter (file-preview-editor
// T8): one ordered list of [kind, regex-source] per language the drawer can
// edit. Compact on purpose — a small hand-written highlighter instead of a
// grammar package keeps the desktop bundle light and every rule is testable.

export type SyntaxLanguage =
  | 'plain'
  | 'js'
  | 'ts'
  | 'json'
  | 'css'
  | 'html'
  | 'markdown'
  | 'rust'
  | 'python'
  | 'shell'
  | 'config'
  | 'sql'

export type SyntaxTokenKind =
  | 'com'
  | 'str'
  | 'num'
  | 'kw'
  | 'fn'
  | 'type'
  | 'var'
  | 'prop'
  | 'tag'
  | 'attr'
  | 'head'
  | 'link'
  | 'code'
  | 'em'
  | 'op'

export type SyntaxRule = readonly [SyntaxTokenKind, string]

const words = (list: string): string => String.raw`\b(?:${list})\b`

const JS_FN = String.raw`\b[A-Za-z_$][\w$]*(?=\s*\()`
const JS_TYPE = String.raw`\b[A-Z][A-Za-z0-9_]*\b`
const JS_CONST = String.raw`\b[A-Z][A-Z0-9_]{2,}\b`
const JS_KEY = String.raw`\b[A-Za-z_$][\w$]*(?=\s*:)`
const JS_PROP = String.raw`(?<=\.)[A-Za-z_$][\w$]*`
const JS_STR = [
  String.raw`\x60(?:\\[\s\S]|[^\x60\\])*\x60`,
  String.raw`"(?:\\.|[^"\\\n])*"`,
  String.raw`'(?:\\.|[^'\\\n])*'`,
]
const C_COM: SyntaxRule[] = [
  ['com', String.raw`\/\*[\s\S]*?\*\/`],
  ['com', String.raw`\/\/[^\n]*`],
]
const NUM = String.raw`\b(?:0[xX][\da-fA-F]+|0[bB][01]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?n?)\b`
const JS_BUILTIN = words('console|window|document|globalThis|process|module|exports|require')

const JS_KW = words(
  'const|let|var|function|return|if|else|for|while|do|switch|case|break|continue|new|class|extends|super|this|import|export|from|default|async|await|try|catch|finally|throw|typeof|instanceof|in|of|delete|void|yield|static|interface|type|enum|implements|public|private|protected|readonly|declare|namespace',
)

const js: SyntaxRule[] = [
  ...C_COM,
  ['str', JS_STR[0]],
  ['str', JS_STR[1]],
  ['str', JS_STR[2]],
  ['fn', String.raw`@[A-Za-z_$][\w$]*`],
  ['num', words('true|false|null|undefined|NaN|Infinity')],
  ['kw', JS_KW],
  ['num', NUM],
  ['fn', JS_FN],
  ['var', JS_BUILTIN],
  ['num', JS_CONST],
  ['type', JS_TYPE],
  ['prop', JS_PROP],
  ['prop', JS_KEY],
]

const ts: SyntaxRule[] = js

const json: SyntaxRule[] = [
  ['prop', String.raw`"(?:\\.|[^"\\])*"(?=\s*:)`],
  ['str', String.raw`"(?:\\.|[^"\\])*"`],
  ['num', String.raw`-?\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b`],
  ['num', words('true|false|null')],
]

const css: SyntaxRule[] = [
  ['com', String.raw`\/\*[\s\S]*?\*\/`],
  ['str', String.raw`"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'`],
  ['kw', String.raw`@[a-zA-Z-]+|!important`],
  ['tag', String.raw`^[ \t]*[A-Za-z][\w-]*(?=[^{}\n]*\{)`],
  ['prop', String.raw`[a-zA-Z-]+(?=\s*:)`],
  ['num', String.raw`#[0-9a-fA-F]{3,8}\b|-?\d+(?:\.\d+)?(?:px|em|rem|%|vh|vw|s|ms|deg|fr|ch|ex|pt)?`],
  ['fn', String.raw`[a-zA-Z-]+(?=\()`],
  ['tag', String.raw`#[A-Za-z][\w-]*|\.[A-Za-z_][\w.-]*`],
]

const html: SyntaxRule[] = [
  ['kw', String.raw`<!DOCTYPE[^>]*>`],
  ['com', String.raw`<!--[\s\S]*?-->`],
  ['tag', String.raw`<\/?[A-Za-z][\w:-]*`],
  ['attr', String.raw`[A-Za-z_:][\w:.-]*(?=\s*=)`],
  ['str', String.raw`"[^"]*"|'[^']*'`],
  ['num', String.raw`&[a-zA-Z#\d]+;`],
]

const markdown: SyntaxRule[] = [
  ['head', String.raw`^#{1,6}[ \t][^\n]*`],
  ['str', String.raw`^\x60{3,}[^\n]*\n[\s\S]*?^\x60{3,}[ \t]*$`],
  ['com', String.raw`^>[^\n]*`],
  ['kw', String.raw`^[ \t]*(?:[-*+]|\d+\.)[ \t]`],
  ['link', String.raw`!?\[[^\]\n]*\]\([^)\n]*\)`],
  ['str', String.raw`\x60[^\x60\n]+\x60`],
  ['kw', String.raw`\*\*[^*\n]+\*\*|__[^_\n]+__`],
  ['em', String.raw`(?<![A-Za-z0-9_])_[^_\n]+_(?![A-Za-z0-9_])|\*(?!\s)[^*\n]+(?<!\s)\*`],
  ['tag', String.raw`<\/?[A-Za-z][\w:-]*`],
  ['op', String.raw`^[ \t]*(?:[-*_][ \t]*){3,}$`],
]

const rust: SyntaxRule[] = [
  ...C_COM,
  ['str', String.raw`"(?:\\.|[^"\\])*"`],
  ['str', String.raw`'(?:\\.|[^'\\])'`],
  ['kw', words('as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|Self|static|struct|super|trait|true|type|unsafe|use|where|while')],
  ['fn', String.raw`\b[a-z_]\w*!`],
  ['fn', String.raw`\b[A-Za-z_]\w*(?=\s*\()`],
  ['num', String.raw`\b(?:0x[\da-fA-F_]+|\d[\d_]*(?:\.\d+)?(?:[iu](?:8|16|32|64|128|size))?)\b`],
  ['num', JS_CONST],
  ['type', String.raw`\b[A-Z][A-Za-z0-9_]*\b`],
  ['attr', String.raw`#!?\[[^\]\n]*\]`],
]

const PY_BUILTIN = words(
  'print|len|range|str|int|float|bool|list|dict|set|tuple|open|isinstance|issubclass|enumerate|zip|map|filter|sum|min|max|sorted|any|all|type|super|id|repr|abs|round|input|Exception|ValueError|KeyError|TypeError|IndexError|RuntimeError',
)

const python: SyntaxRule[] = [
  ['com', String.raw`#[^\n]*`],
  ['str', String.raw`"""[\s\S]*?"""|'''[\s\S]*?'''`],
  ['str', String.raw`(?:[rRbBfFuU]{0,2})(?:"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')`],
  ['kw', words('and|as|assert|async|await|break|class|continue|def|del|elif|else|except|False|finally|for|from|global|if|import|in|is|lambda|None|nonlocal|not|or|pass|raise|return|True|try|while|with|yield|match|case|self|cls')],
  ['fn', String.raw`@[\w.]+`],
  ['type', PY_BUILTIN],
  ['fn', String.raw`\b[A-Za-z_]\w*(?=\s*\()`],
  ['type', String.raw`\b[A-Z][A-Za-z0-9_]*\b`],
  ['num', String.raw`\b(?:0[xXbBoO][\da-fA-F_]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)\b`],
]

const shell: SyntaxRule[] = [
  ['com', String.raw`#[^\n]*`],
  ['str', String.raw`"(?:\\.|[^"\\])*"|'[^']*'`],
  ['var', String.raw`\$\{[^}\n]*\}|\$[A-Za-z_]\w*|\$[@*#?$!\d-]`],
  ['var', String.raw`(?:^|[ \t])--?[A-Za-z][\w-]*`],
  ['kw', words('if|then|else|elif|fi|for|in|do|done|while|until|case|esac|function|local|export|return|echo|cd|exit|set|unset|source|test|read|printf')],
  ['num', String.raw`\b\d+\b`],
]

const config: SyntaxRule[] = [
  ['com', String.raw`#[^\n]*|;[^\n]*`],
  ['tag', String.raw`^[ \t]*\[[^\]\n]+\]`],
  ['prop', String.raw`^[ \t]*[\w."-]+(?=\s*[:=])`],
  ['str', String.raw`"(?:\\.|[^"\\])*"|'[^']*'`],
  ['kw', words('true|false|null|yes|no|on|off')],
  ['num', String.raw`\b\d+(?:\.\d+)?\b`],
]

const sql: SyntaxRule[] = [
  ['com', String.raw`--[^\n]*|\/\*[\s\S]*?\*\/`],
  ['str', String.raw`'(?:''|[^'])*'`],
  ['kw', words('SELECT|FROM|WHERE|INSERT|INTO|VALUES|UPDATE|SET|DELETE|CREATE|TABLE|ALTER|DROP|JOIN|LEFT|RIGHT|INNER|OUTER|ON|AS|AND|OR|NOT|NULL|IS|IN|ORDER|BY|GROUP|HAVING|LIMIT|OFFSET|DISTINCT|UNION|ALL|CASE|WHEN|THEN|ELSE|END|PRIMARY|KEY|FOREIGN|REFERENCES|INDEX|IF|EXISTS')],
  ['num', String.raw`\b\d+(?:\.\d+)?\b`],
]

/** The ordered token rules of each language the editor highlights. */
export const SYNTAX_RULES: Record<SyntaxLanguage, readonly SyntaxRule[]> = {
  plain: [],
  js,
  ts,
  json,
  css,
  html,
  markdown,
  rust,
  python,
  shell,
  config,
  sql,
}
