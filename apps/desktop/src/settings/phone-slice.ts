// The phone slice a run draws before its first push arrives (phone-access T1b):
// the switch off, nothing listening and nothing read, which is the honest state
// of a window that has not been told yet - and of a bridge that predates the
// field.
//
// It lives beside the pane rather than inside the dialog so the dialog keeps its
// own line budget (eslint's 200), and it is the ONE fallback: a pane and a test
// that need "the app has not answered" spell it the same way.
import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'

/** The slice of a run whose phone section was never pushed. */
export const OFF_PHONE: PhoneView = {
  on: false,
  running: false,
  port: 47480,
  prefix: null,
  command: null,
  address: null,
  listening: [],
  tailnet: { type: 'Unread' },
  published: false,
  notice: null,
  push: false,
  push_devices: [],
}
