import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import ContextMenuHost from './context-menu/ContextMenuHost.svelte'
import { startFont } from './theme/font'
import { startPanelWidths } from './layout/widths.svelte'
import { startTheme } from './theme/paint'

// The theme and the typography are painted BEFORE the app mounts: the first read
// of the state names the theme, the family and the base size of this run, and
// nothing of the UI exists while it is in flight, so the window never draws
// another theme's colors - or the default letters and size - first. `index.html`
// needs nothing beyond what it already carries: the first frame is the stylesheet's
// own default (the dark surface, the System family, 14px), which is exactly the
// typography of a run that chose none. Neither starter rejects: a bridge that
// cannot answer leaves those defaults.
void Promise.all([startTheme(), startFont(), startPanelWidths()]).then(() => {
  mount(App, { target: document.getElementById('app')! })
  const menuRoot = document.createElement('div')
  menuRoot.id = 'context-menu-root'
  document.body.appendChild(menuRoot)
  mount(ContextMenuHost, { target: menuRoot })
})
