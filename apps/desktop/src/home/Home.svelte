<script lang="ts">
  // View A, the resume screen (welcome-screen T2, S2, S3, R1): the rose and the
  // last workspace on the left, its recents and the other workspaces beside it
  // on the right. The workspace picker action opens the native folder dialog and
  // starts a new chat in the chosen workspace. A null slice means a chat is open
  // here, so the screen draws nothing at all.
  import Rose from '../brand/Rose.svelte'
  import Icon from '../icons/Icon.svelte'
  import { addWorkspace, dispatchIntent } from '../bridge'
  import { appCopy } from '../app-copy'
  import { language } from '../i18n/language.svelte'
  import { onMount } from 'svelte'
  import type { WelcomeView_Serialize as WelcomeView } from '../contract/bindings'
  import { homeCopy } from './copy'
  import { ago, isJustNow } from './ago'
  import { ROSE_FALLBACK, watchRoseHeight } from './rose-height'

  let { welcome }: { welcome: WelcomeView | null } = $props()

  const copy = $derived(homeCopy(language.current))
  const shell = $derived(appCopy(language.current))
  const last = $derived(welcome?.last ?? null)
  const recents = $derived(welcome?.recents ?? [])
  const others = $derived(welcome?.others ?? [])
  const nowMs = Date.now()
  let rosePx = $state(ROSE_FALLBACK)
  onMount(() => watchRoseHeight((px) => (rosePx = px)))

  function ageOf(thenMs: number | null): string {
    return thenMs === null ? '' : ago(language.current, nowMs, thenMs)
  }

  function lineOf(chatCount: number, thenMs: number | null): string {
    if (chatCount === 0 || recents.length === 0) return copy.noChats
    if (thenMs === null) return ''
    return copy.lastActivity(ageOf(thenMs), isJustNow(nowMs, thenMs))
  }

  function newChatIn(path: string): void {
    void dispatchIntent({ type: 'NewChatInWorkspace', data: { path } })
  }

  function openChat(chatId: string): void {
    void dispatchIntent({ type: 'OpenChat', data: { chat_id: chatId } })
  }
</script>

{#if welcome !== null}
  <section class="home">
    <div class="home-shell">
      <div class="home-hero">
        <div class="home-rose">
          <Rose label={copy.roseLabel} height={rosePx} />
        </div>

        {#if last === null}
          <h2 class="home-title">{copy.emptyTitle}</h2>
          <p class="home-hint">{shell.noChatHint}</p>
          <div class="home-actions">
            <button type="button" class="home-go" onclick={() => void addWorkspace()}>
              <Icon name="folder" size={14} />
              {copy.addWorkspace}
            </button>
          </div>
          <p class="home-action-why">{copy.addWorkspaceWhy}</p>
        {:else}
          {@const workspace = last}
          {@const line = lineOf(workspace.chat_count, workspace.last_activity_ms)}
          <p class="home-eyebrow">{copy.homeTitle}</p>
          <h2 class="home-title">{copy.title}</h2>
          <p class="home-where">
            <Icon name="folder" size={14} />
            <span class="home-ws">{workspace.label}</span>
            {#if line !== ''}<span class="home-dim">{line}</span>{/if}
          </p>

          <div class="home-actions">
            <button
              type="button"
              class="home-go"
              disabled={!workspace.available}
              aria-describedby={workspace.available ? undefined : 'home-why'}
              onclick={() => newChatIn(workspace.path)}
            >
              <Icon name="plus" size={14} />
              {copy.newSession(workspace.label)}
            </button>
            <button type="button" class="home-alt" onclick={() => void addWorkspace()}>
              <Icon name="folder" size={14} />
              {copy.addWorkspace}
            </button>
          </div>
          <p class="home-action-why">{copy.addWorkspaceWhy}</p>

          {#if !workspace.available}
            <p class="home-why" id="home-why">
              <span class="home-reason">{workspace.reason}</span>
              <span class="home-hint">{copy.pickAnother}</span>
            </p>
          {/if}
        {/if}
      </div>

      {#if last !== null && (recents.length > 0 || others.length > 0)}
        <aside class="home-side">
          {#if recents.length > 0}
            <section class="home-card home-recents" aria-labelledby="home-recents">
              <h3 class="home-kicker" id="home-recents">
                <Icon name="message-square" size={13} />
                <span>{copy.recentsTitle(last.label)}</span>
              </h3>
              <ul>
                {#each recents as chat (chat.chat_id)}
                  <li>
                    <button type="button" class="home-chat" onclick={() => openChat(chat.chat_id)}>
                      <span class="home-chat-dot" aria-hidden="true"></span>
                      <span class="home-chat-title">{chat.title}</span>
                      {#if chat.modified_ms !== null}
                        <span class="home-chat-age">{ageOf(chat.modified_ms)}</span>
                      {/if}
                    </button>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}

          {#if others.length > 0}
            <section class="home-card home-workspaces" aria-labelledby="home-others">
              <h3 class="home-kicker" id="home-others">
                <Icon name="files" size={13} />
                <span>{copy.othersTitle}</span>
              </h3>
              <div class="home-other-list">
                {#each others as link (link.path)}
                  <button
                    type="button"
                    class="home-quiet"
                    disabled={!link.available}
                    onclick={() => newChatIn(link.path)}
                  >
                    <Icon name="folder" size={12} />
                    <span>{link.label}</span>
                  </button>
                {/each}
              </div>
            </section>
          {/if}
        </aside>
      {/if}
    </div>
  </section>
{/if}
