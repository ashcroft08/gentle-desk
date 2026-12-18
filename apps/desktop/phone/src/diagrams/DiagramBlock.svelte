<script lang="ts">
  // In the phone's PWA build a D2 diagram is its source code: the phone CSP
  // forbids the worker the desktop renderer needs (`phone_static` guards it),
  // and the phone only reads replies. The desktop bundle renders the SVG.
  let { source }: { source: string } = $props()
</script>

<pre class="dg-src"><code>{source}</code></pre>
