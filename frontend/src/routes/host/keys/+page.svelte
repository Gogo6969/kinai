<script lang="ts">
  // API keys for scripts — their own page since 0.2.165.
  //
  // They used to be the second box on "Invite the family", reached through
  // Manage family → "+ Invite": nothing on the way said "API key", so the
  // host had to know where to look. And in Manage family itself they were
  // rows among the family's devices, with Pause (which a key ignores — only
  // Revoke stops it) and Show code (which showed the key again). Here they
  // are a list of their own, with the two things a key can have done to it:
  // a new name and Revoke.
  import { api, type Invite } from '$lib/api';
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { Check, Copy, Pencil, Trash2, X } from '@lucide/svelte';

  /** Mirrors `invite::MAX_LABEL_CHARS` on the host. */
  const MAX_LABEL = 60;

  let invites = $state<Invite[]>([]);
  let loadError = $state('');

  function isKey(inv: Invite): boolean {
    return inv.scope === 'automation';
  }

  function expiryOf(inv: Invite): number | null {
    const t = Date.parse(inv.expires_at);
    return Number.isNaN(t) ? null : t;
  }

  /** The ~100-year sentinel the host writes for "never expires". */
  function isNeverExpiring(iso: string): boolean {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return false;
    return d.getFullYear() - new Date().getFullYear() > 50;
  }

  function isExpired(inv: Invite): boolean {
    if (isNeverExpiring(inv.expires_at)) return false;
    const t = expiryOf(inv);
    return t !== null && t < Date.now();
  }

  const keys = $derived(invites.filter(isKey));
  let showRevoked = $state(false);
  const shown = $derived(showRevoked ? keys : keys.filter((k) => !k.revoked));
  const revokedCount = $derived(keys.filter((k) => k.revoked).length);

  async function refresh() {
    try {
      invites = await api.listInvites();
      loadError = '';
    } catch (e) {
      loadError = `Could not load the keys: ${e}`;
    }
  }

  onMount(refresh);

  // ---- Creating a key ----
  let keyLabel = $state('Automation');
  let keyBusy = $state(false);
  let keyError = $state('');
  let newKey = $state<Invite | null>(null);
  let copiedKey = $state(false);
  /** The name an active key already has, after one click on Create: the
   *  next click with the same name goes ahead. */
  let keyDuplicate = $state<string | null>(null);
  let keyPanel = $state<HTMLElement | null>(null);

  function activeKeyNamed(name: string): Invite | undefined {
    const want = name.toLowerCase();
    return keys.find((k) => !k.revoked && !isExpired(k) && k.label.trim().toLowerCase() === want);
  }

  async function createKey() {
    if (keyBusy) return;
    const label = keyLabel.trim();
    if (!label) {
      keyError = 'Give the key a name so you can tell them apart later.';
      return;
    }
    if (keyDuplicate !== label && activeKeyNamed(label)) {
      keyDuplicate = label;
      keyError = '';
      return;
    }
    keyBusy = true;
    keyError = '';
    try {
      // 0 = never expires, matching the invite form's sentinel.
      newKey = await api.createApiKey({ label, ttl_days: 0 });
      keyDuplicate = null;
      copiedKey = false;
    } catch (e) {
      keyError = `Could not create the key: ${e}`;
      return;
    } finally {
      keyBusy = false;
    }
    // The key exists from here on. A failed list refresh must not be
    // reported as a failed creation, or the host makes another one.
    await refresh();
    await tick();
    keyPanel?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }

  /** Close the one-time view. The key keeps working; only its text is gone. */
  function doneWithKey() {
    newKey = null;
    copiedKey = false;
  }

  function copyKey() {
    if (!newKey) return;
    navigator.clipboard.writeText(newKey.jwt);
    copiedKey = true;
    setTimeout(() => (copiedKey = false), 1500);
  }

  // ---- Renaming ----
  // Only the name moves; the key itself stays exactly as it was, so a
  // script already using it keeps working.
  let editingId = $state<string | null>(null);
  let editLabel = $state('');
  let renaming = $state(false);
  let renameError = $state('');

  function takeFocus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }

  function startRename(k: Invite) {
    editingId = k.id;
    editLabel = [...k.label].slice(0, MAX_LABEL).join('');
    renameError = '';
  }

  function cancelRename() {
    editingId = null;
    editLabel = '';
    renameError = '';
  }

  async function commitRename(k: Invite) {
    if (renaming) return;
    const next = editLabel.trim();
    if (next === k.label) {
      cancelRename();
      return;
    }
    if (!next) {
      renameError = 'Give the key a name so you can tell it apart later.';
      return;
    }
    renaming = true;
    renameError = '';
    try {
      await api.renameInvite(k.id, next);
    } catch (e) {
      renameError = `Couldn't rename: ${String(e).replace(/^Error:\s*/, '')}`;
      return;
    } finally {
      renaming = false;
    }
    cancelRename();
    await refresh();
  }

  async function revoke(k: Invite) {
    const ok = confirm(
      `Revoke the API key “${k.label}”?\n\n` +
        `Every script or Shortcut using it stops working at once. ` +
        `There is no undo — to carry on, create a new key and put it in the script.`
    );
    if (!ok) return;
    if (editingId === k.id) cancelRename();
    await api.revokeInvite(k.id);
    await refresh();
  }

  function apiBase(k: Invite): string {
    return k.host_url.replace('ws://', 'http://').replace('wss://', 'https://').replace(/\/kin$/, '');
  }
</script>

<main class="h-screen w-screen bg-ink-950 overflow-y-auto">
  <div class="max-w-3xl mx-auto px-8 py-10 space-y-6">
    <header class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button class="kin-btn" onclick={() => goto('/host/family')} title="Back to Manage family">←</button>
        <h1 class="text-2xl font-bold tracking-tight">API keys</h1>
      </div>
      <button class="kin-btn" onclick={() => goto('/')}>Back to chat</button>
    </header>

    <p class="text-sm text-white/50">
      A key lets a script, a cron job or a Shortcut talk to KinAI without a
      conversation: add reminders to <em>your</em> calendar, or announce that a
      model server is being serviced so KinAI answers from the backup model
      meanwhile. A key cannot open a chat, read anyone's messages, or write to
      another family member's calendar. Family devices are not here — they are
      on <button class="underline hover:text-white/70" onclick={() => goto('/host/family')}>Manage family</button>.
    </p>

    {#if loadError}
      <div class="kin-card text-sm text-red-300/90">{loadError}</div>
    {/if}

    <div class="kin-card space-y-4">
      <h2 class="font-semibold">New API key</h2>
      {#if newKey}
        <div
          bind:this={keyPanel}
          class="rounded-lg border border-emerald-400/40 bg-emerald-400/10 p-4 space-y-3"
          role="status"
        >
          <div class="flex items-center gap-2 font-semibold text-emerald-200">
            <Check size={16} /> API key “{newKey.label}” created
          </div>
          <p class="text-sm text-white/70">
            This is the only time KinAI shows it. Copy it now and keep it somewhere
            private — it is the key itself, not a code someone types. If you lose it,
            create a new one and revoke this one.
          </p>
          <div class="flex gap-2">
            <input class="kin-field font-mono text-xs flex-1" readonly value={newKey.jwt} aria-label="The new API key" />
            <button class="kin-btn" onclick={copyKey}>
              {#if copiedKey}<Check size={14} /> Copied{:else}<Copy size={14} /> Copy{/if}
            </button>
          </div>
          <details class="text-xs text-white/50">
            <summary class="cursor-pointer hover:text-white/70">How to use it</summary>
            <pre class="mt-2 whitespace-pre-wrap break-all bg-black/30 rounded p-2">curl -X POST {apiBase(newKey)}/v1/reminders \
  -H "Authorization: Bearer YOUR_KEY" \
  -H "Content-Type: application/json" \
  -d '{'{'}"text":"Bins out","in_minutes":540{'}'}'</pre>
          </details>
          <div class="flex justify-end">
            <button class="kin-btn-primary" onclick={doneWithKey}>Done</button>
          </div>
        </div>
      {:else}
        <div class="flex flex-wrap items-end gap-3">
          <label class="text-sm">
            <div class="text-white/60 mb-1">What is it for?</div>
            <input class="kin-field mt-1" bind:value={keyLabel} maxlength={MAX_LABEL} placeholder="Automation" />
          </label>
          <button class="kin-btn-primary disabled:opacity-60" onclick={createKey} disabled={keyBusy}>
            {keyBusy ? 'Creating…' : keyDuplicate === keyLabel.trim() ? 'Create another anyway' : 'Create API key'}
          </button>
        </div>

        {#if keyDuplicate !== null && keyDuplicate === keyLabel.trim()}
          <div class="rounded-lg border border-amber-300/30 bg-amber-300/10 text-amber-100 px-3 py-2 text-sm flex flex-wrap items-center gap-3">
            <span class="flex-1 min-w-0">
              You already have an active API key called “{keyDuplicate}” (in the list below).
              Use that one, or create a second one anyway.
            </span>
            <button class="kin-btn" onclick={() => (keyDuplicate = null)}>Cancel</button>
          </div>
        {/if}

        {#if keyError}
          <div class="rounded-lg border border-red-400/30 bg-red-400/10 text-red-200 px-3 py-2 text-sm">
            {keyError}
          </div>
        {/if}
      {/if}
    </div>

    <div class="space-y-3">
      <div class="flex items-center justify-between gap-3 px-1">
        <h2 class="font-semibold">
          Your keys <span class="text-white/40 font-normal">· {shown.length}</span>
        </h2>
        {#if revokedCount > 0}
          <button class="kin-btn" onclick={() => { showRevoked = !showRevoked; cancelRename(); }}>
            {showRevoked ? 'Hide revoked' : `Show revoked (${revokedCount})`}
          </button>
        {/if}
      </div>

      {#each shown as k (k.id)}
        <div class="kin-card space-y-2 {k.revoked || isExpired(k) ? 'opacity-40' : ''}">
          <div class="flex items-center justify-between gap-3">
            <div class="min-w-0">
              {#if editingId === k.id && !k.revoked}
                <div class="flex items-center gap-2">
                  <input
                    class="kin-field !py-1 min-w-0"
                    bind:value={editLabel}
                    maxlength={MAX_LABEL}
                    use:takeFocus
                    disabled={renaming}
                    aria-label="Key name"
                    onkeydown={(e) => {
                      if (e.key === 'Enter') void commitRename(k);
                      if (e.key === 'Escape') cancelRename();
                    }}
                  />
                  <button type="button" class="kin-btn-primary !px-2" disabled={renaming} onclick={() => void commitRename(k)} aria-label="Save name" title="Save">
                    <Check size={14} />
                  </button>
                  <button type="button" class="kin-btn !px-2" disabled={renaming} onclick={cancelRename} aria-label="Cancel rename" title="Cancel">
                    <X size={14} />
                  </button>
                </div>
                {#if renameError}
                  <p class="text-xs text-red-300 mt-1" role="alert">{renameError}</p>
                {/if}
              {:else}
                <div class="flex items-center gap-2 group min-w-0">
                  <span class="font-semibold truncate">{k.label || 'Untitled'}</span>
                  {#if !k.revoked}
                    <button
                      type="button"
                      class="kin-btn-ghost !px-1.5 opacity-0 group-hover:opacity-100 focus:opacity-100 transition-opacity"
                      onclick={() => startRename(k)}
                      aria-label="Rename this key"
                      title="Rename"
                    >
                      <Pencil size={13} />
                    </button>
                  {/if}
                </div>
              {/if}
              <div class="text-xs text-white/50">
                Created {new Date(k.created_at).toLocaleDateString()}
                · {#if isNeverExpiring(k.expires_at)}never expires{:else if expiryOf(k) === null}expiry unknown{:else}expires {new Date(k.expires_at).toLocaleDateString()}{/if}
                {#if k.revoked}<span class="text-red-400">· revoked</span>
                {:else if isExpired(k)}<span class="text-amber-300/80">· expired</span>{/if}
              </div>
            </div>
            {#if !k.revoked}
              <button class="kin-btn-ghost text-red-300/80 hover:text-red-300 shrink-0" onclick={() => revoke(k)}>
                <Trash2 size={14} /> Revoke
              </button>
            {/if}
          </div>
          {#if !k.revoked}
            <p class="text-xs text-white/40">
              The key itself was shown once, when it was created. Lost it? Create a
              new one above and revoke this one.
            </p>
          {/if}
        </div>
      {/each}

      {#if keys.length === 0 && !loadError}
        <div class="kin-card text-sm text-white/50 text-center">
          No API keys yet. You only need one if a script or a Shortcut should
          add reminders or announce maintenance.
        </div>
      {:else if shown.length === 0 && revokedCount > 0}
        <div class="kin-card text-sm text-white/50 text-center">
          Every key here has been revoked.
        </div>
      {/if}

      {#if revokedCount > 0}
        <p class="text-xs text-white/30 text-center pt-1">
          Revoked keys are cleared automatically about a week later.
        </p>
      {/if}
    </div>
  </div>
</main>
