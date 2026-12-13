<script lang="ts">
  import { api, type Invite } from '$lib/api';
  import QRCode from 'qrcode';
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { Check, Copy, Pencil, RefreshCw, Trash2, X } from '@lucide/svelte';

  /** Mirrors `invite::MAX_LABEL_CHARS` on the host, so the three fields
   *  that write this column agree with each other and with the gate
   *  that would otherwise refuse them after a round trip. */
  const MAX_LABEL = 60;

  let label = $state('Family device');
  // TTL options. `0` is the "never expires" sentinel — the backend
  // encodes it as a ~100-year JWT so any check in the host's
  // validate_token still passes for the realistic lifetime of the
  // recipient device. Render-time we detect the far-future date
  // and show "Never" in the invite-list summary.
  /** 0 = never. The default was 30 days until 0.2.150, and the form did not
   *  say what the date does: on that day the DEVICE is locked out, not just
   *  the unused code. A family computer invited in May stopped connecting in
   *  June with no reason shown on either side. A family device should stay
   *  until the host revokes it; a time limit is the choice to make on
   *  purpose, for a guest. */
  let ttl = $state<number>(0);
  let invites = $state<Invite[]>([]);
  let qrSvgs = $state<Record<string, string>>({});
  /** UI state for the Create button: blocks double-clicks while the
   *  Tauri IPC is in flight, drives the spinner. */
  let busy = $state(false);
  /** Surfaces failure modes that previously silently no-op'd:
   *  empty label, backend IPC errors (DB locked, signing key
   *  unreadable, etc.). */
  let createError = $state<string>('');
  /** The invite just created, shown in a one-time panel where the button
   *  was, so it is obvious it worked. The list card sits further down the
   *  page, out of sight, which invited a second click. */
  let newInvite = $state<Invite | null>(null);
  let newInviteQr = $state('');
  let invitePanel = $state<HTMLElement | null>(null);
  let copiedInvite = $state<'' | 'code' | 'link'>('');
  /** The name an active invite already has, after one click on Create:
   *  the next click with the same name goes ahead. */
  let inviteDuplicate = $state<string | null>(null);

  /** The expiry as a number, or null when the stored value is not a
   *  date at all. Parsed in one place so the readers below cannot
   *  disagree about a row they cannot read. */
  function expiryOf(inv: Invite): number | null {
    const t = Date.parse(inv.expires_at);
    return Number.isNaN(t) ? null : t;
  }

  /** Heuristic: an invite issued with the "never" sentinel comes back
   *  with expires_at well past any human lifetime. If the year is
   *  more than 50 years out from now, treat it as never-expiring for
   *  display purposes. */
  function isNeverExpiring(iso: string): boolean {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return false;
    return d.getFullYear() - new Date().getFullYear() > 50;
  }

  function isExpired(inv: Invite): boolean {
    if (isNeverExpiring(inv.expires_at)) return false;
    const t = expiryOf(inv);
    // A date the page cannot read is NOT quietly filed as expired — it
    // is shown, with the expiry line saying it is unknown, because a
    // working credential hidden by a parse failure is the worse half of
    // the trade.
    return t !== null && t < Date.now();
  }

  /** An API key, not somebody's device. Same table, own page
   *  (/host/keys) since 0.2.165 — this page filters them out. */
  function isKey(inv: Invite): boolean {
    return inv.scope === 'automation';
  }

  /** What the filter hides: revoked, and nothing else.
   *
   *  It used to hide expired invites too, on the reasoning that neither
   *  can let a device in. But hiding a row takes its QR, its code, its
   *  link and its expiry date with it, and those are worth keeping in
   *  reach — an expired invite is still a record of who had what, and
   *  its details may be wanted again. Revoking is a decision the host
   *  made about a device; expiring is just time passing. Only the first
   *  is a reason to put something away. */
  function isHiddenByFilter(inv: Invite): boolean {
    return inv.revoked;
  }

  // ---- The list, and what it is showing ----
  // Revoked invites are kept for about a week as a record, and after a
  // few months of ordinary use they are most of the list. They are put
  // away by default and brought back with one click — nothing is lost,
  // and everything still on the page keeps its code, link and QR.
  let hideRevoked = $state(true);
  const shown = $derived(hideRevoked ? invites.filter((i) => !isHiddenByFilter(i)) : invites);
  const hidden = $derived(invites.length - shown.length);

  // ---- Renaming a device ----
  // The host's own note about whose device this is. Only the name moves:
  // the code, the link and the QR are the credential and stay exactly as
  // they were, so one already stuck on the fridge keeps working.
  let editingId = $state<string | null>(null);
  let editLabel = $state('');
  let renaming = $state(false);
  let renameError = $state('');

  /** Focus and select the name the moment the field appears. The
   *  `autofocus` attribute does not fire for an element Svelte inserts
   *  after load, so the first keystroke went to the page instead. */
  function takeFocus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }

  function startRename(inv: Invite) {
    editingId = inv.id;
    // Counted in code points, like the host's own check — a name from
    // before there was a limit would otherwise load too long to save
    // and refuse every edit short of retyping it.
    editLabel = [...inv.label].slice(0, MAX_LABEL).join('');
    renameError = '';
  }

  function cancelRename() {
    editingId = null;
    editLabel = '';
    renameError = '';
  }

  async function commitRename(inv: Invite) {
    if (renaming) return;
    const next = editLabel.trim();
    // Unchanged is a quiet no-op; emptied is a mistake worth saying out
    // loud, or the field just closes and the old name snaps back with
    // no explanation.
    if (next === inv.label) {
      cancelRename();
      return;
    }
    if (!next) {
      renameError = 'Give the device a name so you can tell it apart later.';
      return;
    }
    renaming = true;
    renameError = '';
    try {
      await api.renameInvite(inv.id, next);
    } catch (e) {
      renameError = `Couldn't rename: ${String(e).replace(/^Error:\s*/, '')}`;
      return;
    } finally {
      renaming = false;
    }
    // Only once the rename itself has landed. Re-reading the list can
    // fail on its own, and reporting that as a failed rename would tell
    // the host their change was lost while the host has it.
    cancelRename();
    await refresh();
  }

  onMount(refresh);

  async function refresh() {
    // API keys live in the same table but have their own page since
    // 0.2.165 (Manage family → API keys); this page is for devices.
    invites = (await api.listInvites()).filter((inv) => !isKey(inv));
    await renderQrs();
  }

  async function renderQrs() {
    await tick();
    const next: Record<string, string> = {};
    for (const inv of invites) {
      // An API key's QR would carry the key itself; it is shown once, at
      // creation, and never again.
      if (isKey(inv)) continue;
      next[inv.id] = await QRCode.toString(inv.qr_payload, {
        type: 'svg',
        color: { dark: '#ffffff', light: '#00000000' },
        margin: 1,
        width: 180,
      });
    }
    qrSvgs = next;
  }

  function activeInviteNamed(name: string): Invite | undefined {
    const want = name.toLowerCase();
    return invites.find(
      (inv) => !isKey(inv) && !inv.revoked && !isExpired(inv) && inv.label.trim().toLowerCase() === want,
    );
  }

  async function create() {
    createError = '';
    const trimmed = label.trim();
    if (!trimmed) {
      // Previously this was a silent `return`, which made the button
      // look broken — user clicks, nothing happens, no clue why. Now
      // we surface a visible message so the user can actually fix it.
      createError = 'Please enter a label so you can recognise this invite later.';
      return;
    }
    if (busy) return;
    if (inviteDuplicate !== trimmed && activeInviteNamed(trimmed)) {
      inviteDuplicate = trimmed;
      return;
    }
    busy = true;
    let created: Invite;
    try {
      created = await api.generateInvite({ label: trimmed, ttl_days: ttl });
      newInvite = created;
      inviteDuplicate = null;
      copiedInvite = '';
      label = 'Family device';
    } catch (e) {
      // Previously these IPC failures (DB locked, signing key
      // unreadable, etc.) were unhandled promise rejections — they
      // silently bubbled into the void and the user saw "nothing
      // happened". Surface the message so the failure is debuggable.
      createError = `Couldn't create invite: ${String(e).replace(/^Error:\s*/, '')}`;
      return;
    } finally {
      busy = false;
    }
    try {
      newInviteQr = await QRCode.toString(created.qr_payload, {
        type: 'svg',
        margin: 1,
        width: 180,
      });
    } catch {
      newInviteQr = ''; // the code and the link below still work
    }
    // The invite exists from here on. A failed list refresh must not read
    // as a failed creation, or the host makes another one.
    try {
      await refresh();
    } catch (e) {
      console.warn('refresh after creating an invite', e);
    }
    await tick();
    invitePanel?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }

  function copyFromInvite(what: 'code' | 'link') {
    if (!newInvite) return;
    copy(what === 'code' ? newInvite.short_code : newInvite.join_url);
    copiedInvite = what;
    setTimeout(() => (copiedInvite = ''), 1500);
  }

  function doneWithInvite() {
    newInvite = null;
    newInviteQr = '';
    copiedInvite = '';
  }

  async function revoke(id: string) {
    if (!confirm('Revoke this invite? Anyone with the code will lose access.')) return;
    // An open editor on the row being taken away would keep a Save
    // button the host can only be refused by.
    if (editingId === id) cancelRename();
    await api.revokeInvite(id);
    await refresh();
  }

  function copy(text: string) {
    navigator.clipboard.writeText(text);
  }
</script>

<main class="h-screen w-screen bg-ink-950 overflow-y-auto">
  <div class="max-w-3xl mx-auto px-8 py-10 space-y-6">
    <header class="flex items-center justify-between">
      <h1 class="text-2xl font-bold tracking-tight">Invite the family</h1>
      <button class="kin-btn" onclick={() => goto('/')}>← Back to chat</button>
    </header>

    <div class="kin-card space-y-4">
      <h2 class="font-semibold">New invite</h2>
      {#if newInvite}
        <div
          bind:this={invitePanel}
          class="rounded-lg border border-emerald-400/40 bg-emerald-400/10 p-4 space-y-3"
          role="status"
        >
          <div class="flex items-center gap-2 font-semibold text-emerald-200">
            <Check size={16} /> Invite “{newInvite.label}” created
          </div>
          <p class="text-sm text-white/70">
            On the new device, open KinAI and scan this code, or type the 6-character
            code, or open the link. It is also in the list below, where you can revoke it.
          </p>
          <div class="grid grid-cols-[180px_1fr] gap-4 items-start">
            <div class="bg-black/40 rounded-lg p-3 grid place-items-center">
              {@html newInviteQr}
            </div>
            <div class="space-y-3 text-sm min-w-0">
              <div>
                <div class="text-[10px] uppercase text-white/40 tracking-wider mb-1">6-char code</div>
                <div class="flex items-center gap-2">
                  <span class="font-mono text-base tracking-widest bg-black/40 px-2 py-1 rounded">{newInvite.short_code}</span>
                  <button class="kin-btn-ghost !px-2" onclick={() => copyFromInvite('code')} aria-label="Copy code">
                    {#if copiedInvite === 'code'}<Check size={14} />{:else}<Copy size={14} />{/if}
                  </button>
                </div>
              </div>
              <div>
                <div class="text-[10px] uppercase text-white/40 tracking-wider mb-1">Join link</div>
                <div class="flex items-center gap-2">
                  <span class="font-mono text-xs text-white/70 truncate min-w-0">{newInvite.join_url}</span>
                  <button class="kin-btn-ghost !px-2" onclick={() => copyFromInvite('link')} aria-label="Copy link">
                    {#if copiedInvite === 'link'}<Check size={14} />{:else}<Copy size={14} />{/if}
                  </button>
                </div>
              </div>
              <div class="text-xs text-white/50">
                {#if isNeverExpiring(newInvite.expires_at)}Never expires{:else}Expires {new Date(newInvite.expires_at).toLocaleDateString()} — the device is signed out on that day{/if}
              </div>
            </div>
          </div>
          <div class="flex justify-end">
            <button class="kin-btn-primary" onclick={doneWithInvite}>Done</button>
          </div>
        </div>
      {:else}
        <div class="grid grid-cols-[1fr_180px_auto] gap-3">
          <label class="block">
            <span class="text-sm text-white/70">Label</span>
            <input class="kin-field mt-1" bind:value={label} maxlength={MAX_LABEL} placeholder="e.g. Mom's iPad" />
          </label>
          <label class="block">
            <span class="text-sm text-white/70">Expires</span>
            <select class="kin-field mt-1" bind:value={ttl}>
              <option value={0}>Never</option>
              <option value={7}>7 days</option>
              <option value={30}>30 days</option>
              <option value={90}>90 days</option>
              <option value={365}>1 year</option>
            </select>
            <p class="text-xs text-white/40 mt-1">
              {#if ttl === 0}
                The device stays connected until you revoke it on this page.
              {:else}
                On that day the device is signed out and needs a new invite. For a
                family member's own computer, choose Never.
              {/if}
            </p>
          </label>
          <button
            class="kin-btn-primary self-start mt-6 disabled:opacity-60"
            onclick={create}
            disabled={busy}
          >
            {busy ? 'Creating…' : inviteDuplicate === label.trim() ? 'Create another anyway' : 'Create invite'}
          </button>
        </div>
        {#if createError}
          <div class="rounded-lg border border-red-400/30 bg-red-400/10 text-red-200 px-3 py-2 text-sm">
            {createError}
          </div>
        {/if}
        {#if inviteDuplicate !== null && inviteDuplicate === label.trim()}
          <div class="rounded-lg border border-amber-300/30 bg-amber-300/10 text-amber-100 px-3 py-2 text-sm flex flex-wrap items-center gap-3">
            <span class="flex-1 min-w-0">
              You already have an active invite called “{inviteDuplicate}” (in the list below).
              Use that one, or create a second one anyway.
            </span>
            <button class="kin-btn" onclick={() => (inviteDuplicate = null)}>Cancel</button>
          </div>
        {/if}
      {/if}
    </div>

    <p class="text-sm text-white/50 px-1">
      Need a key for a script or a Shortcut instead of a device? That is on
      <button class="underline hover:text-white/70" onclick={() => goto('/host/keys')}>API keys</button>
      (Manage family → API keys).
    </p>

    <div class="space-y-4">
      {#if invites.length > 0}
        <div class="flex items-center justify-between gap-3 px-1">
          <h2 class="font-semibold">
            {hideRevoked ? 'Invites' : 'All invites'}
            <span class="text-white/40 font-normal">· {shown.length}</span>
          </h2>
          <button class="kin-btn" onclick={() => { hideRevoked = !hideRevoked; cancelRename(); }}>
            {hideRevoked ? 'Show revoked' : 'Hide revoked'}
          </button>
        </div>
      {/if}

      {#each shown as inv (inv.id)}
        <div
          class="kin-card grid grid-cols-[180px_1fr] gap-5
                 {inv.revoked || isExpired(inv) ? 'opacity-40' : ''}"
        >
          <div class="bg-black/40 rounded-lg p-3 grid place-items-center">
            {@html qrSvgs[inv.id] ?? ''}
          </div>
          <div class="space-y-3 text-sm min-w-0">
            <div class="flex items-center justify-between gap-3">
              <div class="min-w-0">
                {#if editingId === inv.id && !inv.revoked}
                  <div class="flex items-center gap-2">
                    <input
                      class="kin-field !py-1 min-w-0"
                      bind:value={editLabel}
                      maxlength={MAX_LABEL}
                      use:takeFocus
                      disabled={renaming}
                      aria-label="Device name"
                      onkeydown={(e) => {
                        if (e.key === 'Enter') void commitRename(inv);
                        if (e.key === 'Escape') cancelRename();
                      }}
                    />
                    <button
                      type="button"
                      class="kin-btn-primary !px-2"
                      disabled={renaming}
                      onclick={() => void commitRename(inv)}
                      aria-label="Save name"
                      title="Save"
                    >
                      <Check size={14} />
                    </button>
                    <button
                      type="button"
                      class="kin-btn !px-2"
                      disabled={renaming}
                      onclick={cancelRename}
                      aria-label="Cancel rename"
                      title="Cancel"
                    >
                      <X size={14} />
                    </button>
                  </div>
                  {#if renameError}
                    <p class="text-xs text-red-300 mt-1" role="alert">{renameError}</p>
                  {/if}
                {:else}
                  <div class="flex items-center gap-2 group min-w-0">
                    <span class="font-semibold truncate">{inv.label || 'Untitled'}</span>
                    {#if !inv.revoked}
                      <button
                        type="button"
                        class="kin-btn-ghost !px-1.5 opacity-0 group-hover:opacity-100 focus:opacity-100 transition-opacity"
                        onclick={() => startRename(inv)}
                        aria-label="Rename this device"
                        title="Rename"
                      >
                        <Pencil size={13} />
                      </button>
                    {/if}
                  </div>
                {/if}
                <div class="text-xs text-white/50">
                  {#if isNeverExpiring(inv.expires_at)}
                    Never expires
                  {:else if expiryOf(inv) === null}
                    Expiry unknown
                  {:else}
                    Expires {new Date(inv.expires_at).toLocaleDateString()}
                  {/if}
                  {#if inv.revoked}<span class="text-red-400">· revoked</span>
                  {:else if isExpired(inv)}<span class="text-amber-300/80">· expired</span>{/if}
                </div>
              </div>
              {#if !inv.revoked}
                <button class="kin-btn-ghost text-red-300/80 hover:text-red-300 shrink-0" onclick={() => revoke(inv.id)}>
                  <Trash2 size={14} /> Revoke
                </button>
              {/if}
            </div>
            <div>
              <div class="text-[10px] uppercase text-white/40 tracking-wider mb-1">6-char code</div>
              <div class="flex items-center gap-2">
                <span class="font-mono text-base tracking-widest bg-black/40 px-2 py-1 rounded">{inv.short_code}</span>
                <button class="kin-btn-ghost !px-2" onclick={() => copy(inv.short_code)} aria-label="Copy code">
                  <Copy size={14} />
                </button>
              </div>
            </div>
            <div>
              <div class="text-[10px] uppercase text-white/40 tracking-wider mb-1">Join link</div>
              <div class="flex items-center gap-2">
                <span class="font-mono text-xs text-white/70 truncate min-w-0">{inv.join_url}</span>
                <button class="kin-btn-ghost !px-2" onclick={() => copy(inv.join_url)} aria-label="Copy link">
                  <Copy size={14} />
                </button>
              </div>
            </div>
          </div>
        </div>
      {/each}
      {#if invites.length === 0}
        <div class="kin-card text-sm text-white/50 text-center">No invites yet.</div>
      {:else if shown.length === 0}
        <div class="kin-card text-sm text-white/50 text-center">
          Every invite here has been revoked.
          <button class="underline hover:text-white/80" onclick={() => { hideRevoked = false; cancelRename(); }}>Show all {invites.length}</button>
        </div>
      {/if}

      {#if hidden > 0 && shown.length > 0}
        <p class="text-xs text-white/40 text-center pt-1">
          {hidden} revoked invite{hidden > 1 ? 's' : ''} hidden ·
          <button class="underline hover:text-white/70" onclick={() => { hideRevoked = false; cancelRename(); }}>Show {hidden > 1 ? 'them' : 'it'}</button>
        </p>
      {/if}

      {#if invites.length > 0}
        <p class="text-xs text-white/30 text-center pt-1">
          Revoked or expired codes are cleared automatically about a week later.
        </p>
      {/if}
    </div>
  </div>
</main>
