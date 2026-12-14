import { vitePreprocess } from '@sveltejs/vite-plugin-svelte'

// The phone's build uses the same preprocessor as the window's (the components
// it reuses are written against it), stated here so the phone build does not
// depend on the folder it was started from.
export default {
  preprocess: vitePreprocess(),
}
