// The phone's entry point (phone-access S5).
//
// The window's stylesheet comes first, on purpose: the components this build
// reuses (a tool card, a reasoning row, the markdown of a reply, a mark) are drawn
// by ITS rules, so the phone draws a row exactly as the desktop does. What follows
// is the phone's own frame (`phone.css`, every class of it this build's own), so
// the only rules that can reach a phone screen are the ones written for it.
import '../../src/app.css'
import './phone.css'

import { mount } from 'svelte'
import App from './App.svelte'

/** The phone's service worker: the shell offline, never the API (S5). */
function installWorker(): void {
  if (!('serviceWorker' in navigator)) return
  // A RELATIVE url, like every other one of this page: the worker's scope is the
  // secret prefix the phone opened, which the build cannot know.
  void navigator.serviceWorker.register('./sw.js').catch(() => {
    // A page served over plain http (a local experiment) has no service worker,
    // and that costs the phone nothing but the offline shell.
  })
}

mount(App, { target: document.getElementById('app')! })
installWorker()
