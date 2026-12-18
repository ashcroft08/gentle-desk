---
name: d2-diagrams
description: Create well-presented architecture, flow, sequence, class, ER, state and mind-map diagrams with D2. Use whenever the user asks for a diagrama, diagram, flowchart, architecture diagram, sequence diagram, ER diagram, state diagram or any visual diagram in a reply.
---

# D2 diagrams

When the user asks for a diagram, draw it with **D2** in a single top-level fenced
code block whose language is `d2`:

````markdown
```d2
direction: right
client -> api: HTTPS
api -> db: SQL
```
````

Gentle Desk renders that block natively in the chat and offers an expandable
viewer, so the user sees the diagram immediately. Do not use Mermaid, PlantUML,
Graphviz, SVG or ASCII art unless the user explicitly asks for a different tool.

## Rules of a good reply

- One diagram per `d2` block, with a short sentence before it. Several diagrams
  are several blocks, each with its own sentence.
- Never nest a `d2` block inside a list or a blockquote: write it at the top level
  of the reply.
- Do not set `theme-id`, `dark-theme-id` or the diagram background: the app
  renders the diagram in the window's light or dark theme. Keep custom `style`
  minimal and semantic (highlight one critical node or error path, not every box).
- Prefer a readable diagram over an exhaustive one: around 20 nodes or fewer per
  block, short labels, one idea per container. Split a large architecture into
  several focused diagrams instead of one dense one.
- If the user asks to save the diagram, also write the same source to a `.d2`
  file in the workspace and mention its path.

## Choosing the layout

- Flows and architectures: `direction: right` (or `down` for pipelines/CI).
  Group related nodes in labelled containers, and use `near` when the automatic
  layout puts two related nodes far apart.
- Sequence of calls over time: a `shape: sequence_diagram` block with actors and
  `a -> b: message` lines.
- Data models: D2 containers with typed fields and labelled edges (`1 -> n`,
  `places`).
- State machines: containers per state, with edge labels for the events.
- Keep edge labels verb-first and short (`reads`, `writes`, `publishes`).

## Quick syntax

````d2
direction: right

user: User {shape: person}
web: Web app
api: API {shape: hexagon}
db: PostgreSQL {shape: cylinder}
queue: Events {shape: queue}

user -> web: opens
web -> api: requests
api -> db: reads/writes
api -> queue: publishes
````

- Container with a label: `backend: Backend { api -> db }`.
- Labelled edge: `a -> b: label`; bidirectional `a <-> b`.
- Shape: `name: Label {shape: cylinder}` — useful shapes: `person`, `cylinder`,
  `queue`, `cloud`, `document`, `hexagon`, `diamond`, `parallelogram`.
- Styling sparingly: `x.style.fill: "#ffd7d7"` or `x.style.stroke: "#ff5c5c"`
  for the one node that matters (an error path, the new component).
- Quotes are required for labels with punctuation, parentheses, colons or
  non-ASCII characters: `api: "API (v2)"`.

## Quality check before replying

1. Every node name and every container is closed properly.
2. Edge targets exist and the direction reads naturally from left to right or
   top to bottom.
3. Labels are human words, not code identifiers, unless the diagram is about code.
4. If the diagram describes this repository or a workspace, read the relevant
   files first and name the real modules, endpoints and stores; never invent
   components.
5. Do not wrap the block in extra markup: the opening line is exactly
   ```` ```d2 ```` and the closing line is ```` ``` ````.
