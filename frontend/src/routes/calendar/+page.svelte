<script lang="ts">
  import { app } from '$lib/stores/app.svelte';
  import type { Reminder } from '$lib/api';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Bell, Check, Clock, Link as LinkIcon, MessageSquare, RefreshCw, Repeat2, Trash2, Search, X } from '@lucide/svelte';
  import AlarmSwitch from '$lib/components/AlarmSwitch.svelte';
  import {
    dayLabel,
    dayOf,
    minutesUntilTomorrowNine,
    shortLink,
    splitLinks,
    timeOf,
  } from '$lib/reminders';

  onMount(() => {
    void app.loadReminders();
  });

  type Day = { key: string; label: string; items: Reminder[] };

  /** Reminders bucketed by the day of `due_local`. Within a day they are
   *  ordered by `due_at` — the real instant — so a member who set
   *  reminders in two zones still sees them in the order they fire, and
   *  grouped by day AND zone so a heading is never a claim about the
   *  wrong day. `newestFirst` orders the days: true walks back from today
   *  (for what is overdue or done), false walks forward (for what is
   *  still to come) — today on top either way. */
  function groupByDay(list: Reminder[], newestFirst: boolean): Day[] {
    const byDay = new Map<string, { key: string; tz: string; items: Reminder[] }>();
    const sorted = [...list].sort((a, b) => a.due_at.localeCompare(b.due_at));
    for (const r of sorted) {
      const key = dayOf(r.due_local);
      const mapKey = `${key}|${r.tz}`;
      const group = byDay.get(mapKey);
      if (group) group.items.push(r);
      else byDay.set(mapKey, { key, tz: r.tz, items: [r] });
    }
    return [...byDay.values()]
      .sort((a, b) =>
        newestFirst
          ? b.items[0].due_at.localeCompare(a.items[0].due_at)
          : a.items[0].due_at.localeCompare(b.items[0].due_at)
      )
      .map((g) => ({
        key: `${g.key}|${g.tz}`,
        label: dayLabel(g.key, new Date(), g.tz),
        items: g.items,
      }));
  }

  /** Search across every reminder on the page, done ones included — the
   *  point is finding an old one to revisit (owner, 2026-09-26). Matches
   *  the text and the day it was set for (its date, or the day heading
   *  such as "Tomorrow" / "Fri, Oct 2"), case-insensitively. */
  let query = $state('');
  let searchEl: HTMLInputElement | undefined = $state();
  const needle = $derived(query.trim().toLowerCase());
  function matches(r: Reminder): boolean {
    if (!needle) return true;
    const hay = `${r.text} ${r.due_local} ${dayLabel(dayOf(r.due_local), new Date(), r.tz)}`.toLowerCase();
    return hay.includes(needle);
  }
  const shown = $derived(needle ? app.reminders.filter(matches) : app.reminders);

  /** The owner's order (2026-09-26): what is overdue on top, then what is
   *  still to come, then what is done — and inside each, today first. The
   *  page used to run oldest-first with done rows mixed in, which put
   *  today's reminders under every past day. */
  const sections = $derived.by(() => {
    const overdue = shown.filter((r) => r.status === 'fired' || r.status === 'firing');
    const upcoming = shown.filter((r) => r.status === 'scheduled');
    const done = shown.filter((r) => r.status === 'done');
    return [
      { key: 'overdue', title: 'Overdue', tone: 'text-amber-300', days: groupByDay(overdue, true) },
      { key: 'upcoming', title: 'Upcoming', tone: 'text-white/40', days: groupByDay(upcoming, false) },
      { key: 'done', title: 'Done', tone: 'text-white/40', days: groupByDay(done, true) },
    ].filter((s) => s.days.length > 0);
  });

  /** The device's own zone, so a row set elsewhere can say where its
   *  time belongs instead of quietly showing a foreign clock. */
  const deviceTz = Intl.DateTimeFormat().resolvedOptions().timeZone ?? '';

  /** Ids with an action in flight — their buttons are disabled, so a
   *  second click cannot cross-cancel the first request. */
  let pending = $state<string[]>([]);

  /** Ids whose full text is showing. A reminder can now run to about a
   *  hundred words, and a list where every row is a paragraph is not a
   *  calendar — so rows clamp to two lines until asked. */
  let opened = $state<string[]>([]);
  const toggleOpen = (id: string) =>
    (opened = opened.includes(id) ? opened.filter((x) => x !== id) : [...opened, id]);

  /** Id of the fired row whose Snooze menu is open (one at a time). */
  let snoozeOpen = $state<string | null>(null);

  async function act(
    id: string,
    action: 'ack' | 'snooze' | 'delete' | 'stop',
    minutes?: number
  ) {
    snoozeOpen = null;
    if (pending.includes(id)) return;
    pending = [...pending, id];
    try {
      await app.reminderAction(id, action, minutes);
    } catch (e) {
      const msg = String(e).replace(/^Error:\s*/, '');
      console.warn('reminder action failed:', e);
      window.dispatchEvent(
        new CustomEvent('kin-toast', {
          detail: { msg: `✗ Couldn't update the reminder: ${msg}`, ms: 5000 },
        })
      );
    } finally {
      pending = pending.filter((x) => x !== id);
    }
  }

  function remove(r: Reminder) {
    if (!confirm('Delete this reminder?')) return;
    void act(r.id, 'delete');
  }
</script>

<!-- Close an open Snooze menu on a click anywhere else, or on Escape. -->
<svelte:window
  onclick={(e) => {
    if (snoozeOpen && !(e.target as HTMLElement | null)?.closest('[data-snooze]')) {
      snoozeOpen = null;
    }
  }}
  onkeydown={(e) => {
    if (e.key === 'Escape') snoozeOpen = null;
  }}
/>

<main class="h-screen w-screen bg-ink-950 overflow-y-auto">
  <div class="max-w-3xl mx-auto px-8 py-10 space-y-6">
    <header class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button class="kin-btn" onclick={() => goto('/')} title="Back to chat">←</button>
        <h1 class="text-2xl font-bold tracking-tight">Calendar</h1>
      </div>
      <div class="flex gap-2">
        <button class="kin-btn" onclick={() => app.loadReminders()}>
          <RefreshCw size={14} /> Refresh
        </button>
      </div>
    </header>

    <p class="text-sm text-white/50 -mt-2">
      Reminders you asked KinAI to keep. Times are shown the way you set them.
    </p>

    {#if app.reminders.length > 0}
      <!-- Search: finds any reminder, the done ones too. Escape clears. -->
      <div class="relative">
        <Search size={14} class="absolute left-2.5 top-1/2 -translate-y-1/2 text-white/40 pointer-events-none" />
        <input
          type="text"
          placeholder="Search reminders…"
          aria-label="Search reminders"
          class="w-full bg-white/5 rounded-md pl-8 pr-8 py-1.5 text-sm text-white placeholder:text-white/40 outline-none focus:ring-1 focus:ring-teal-400/60"
          bind:this={searchEl}
          bind:value={query}
          onkeydown={(e) => {
            if (e.key === 'Escape') {
              e.preventDefault();
              query = '';
            }
          }}
        />
        {#if query}
          <button
            type="button"
            class="absolute right-2 top-1/2 -translate-y-1/2 text-white/40 hover:text-white"
            onclick={() => {
              query = '';
              searchEl?.focus();
            }}
            aria-label="Clear search"
          >
            <X size={14} />
          </button>
        {/if}
      </div>
    {/if}

    {#if app.reminders.length === 0}
      <div class="kin-card text-center text-white/50">
        Nothing scheduled. Ask KinAI:
        <span class="text-white/70">“Remind me tomorrow at 9 to …”</span>
      </div>
    {:else if needle && shown.length === 0}
      <div class="kin-card text-center text-white/50">
        No reminders match “{query.trim()}”.
      </div>
    {/if}

    {#snippet row(r: Reminder)}
      {@const parts = splitLinks(r.text)}
      {@const isOpen = opened.includes(r.id)}
      <!-- The actions wrap BELOW the text when the window is narrow: with
           everything locked on one line the text column collapsed to a
           three-word ribbon. `min-w` on the text is what forces the wrap. -->
      <div
        class="kin-card !py-3 flex flex-wrap items-start gap-x-3 gap-y-2
               {r.status === 'done' ? 'opacity-60' : ''}"
      >
        <div class="shrink-0 w-12 pt-0.5">
          <div class="font-mono text-sm text-teal-300">
            {timeOf(r.repeat && r.status === 'fired' && r.occurrence_local
              ? r.occurrence_local
              : r.due_local)}
          </div>
          {#if r.repeat}
            <div class="text-[10px] text-white/40 flex items-center gap-1" title="Repeats {r.repeat}">
              <Repeat2 size={10} /> {r.repeat}
            </div>
          {/if}
          {#if r.tz && deviceTz && r.tz !== deviceTz}
            <!-- Set in another zone: say so, or the clock reads as local. -->
            <div class="text-[10px] text-white/40 truncate" title={r.tz}>
              {r.tz.split('/').pop()?.replace(/_/g, ' ')}
            </div>
          {/if}
        </div>
        <div class="flex-1 min-w-[15rem]">
          <p
            class="text-sm whitespace-pre-wrap break-words {isOpen ? '' : 'kin-row-clamp'}"
          >
            {parts.prose || r.text}
          </p>
          {#if (parts.prose || r.text).length > 90}
            <button
              class="mt-1 text-xs text-teal-300 hover:text-teal-200 transition-colors"
              aria-expanded={isOpen}
              onclick={() => toggleOpen(r.id)}
            >
              {isOpen ? 'Show less' : 'Show more'}
            </button>
          {/if}
          {#each parts.links.slice(0, 2) as href (href)}
            <a
              {href}
              class="mt-1.5 flex items-center gap-1.5 text-xs text-teal-300 hover:text-teal-200
                     transition-colors no-underline max-w-full"
              title={href}
            >
              <LinkIcon size={12} class="shrink-0 opacity-70" aria-hidden="true" />
              <span class="truncate min-w-0">{shortLink(href, 46)}</span>
            </a>
          {/each}
          {#if r.thread_id}
            <button
              class="mt-1.5 flex items-center gap-1.5 text-xs text-white/45 hover:text-white/70
                     transition-colors"
              onclick={async () => {
                await app.openReminderThread(r);
                await goto('/');
              }}
            >
              <MessageSquare size={12} class="shrink-0 opacity-70" aria-hidden="true" />
              Open the conversation
            </button>
          {/if}
          {#if parts.links.length > 2}
            <p class="mt-1 text-[11px] text-white/35">
              +{parts.links.length - 2} more link{parts.links.length > 3 ? 's' : ''}
            </p>
          {/if}
          <!-- A finished reminder keeps a quiet note that it had an alarm;
               an open one has the switch, with the row's other actions. -->
          {#if r.status === 'done' && r.alarm}
            <p class="mt-1.5 flex items-center gap-1 text-[11px] text-white/40">
              <Bell size={11} aria-hidden="true" /> had an alarm
            </p>
          {/if}
        </div>
        <div class="flex flex-wrap items-center justify-end gap-2 ml-auto">
          <!-- Renders nothing for a finished reminder, or on a family
               device whose host cannot change an alarm yet. -->
          <AlarmSwitch reminder={r} />
          {#if r.status === 'fired'}
            <span class="kin-badge !bg-amber-400/20 !text-amber-200 shrink-0">due now</span>
          {:else if r.status === 'done' && !r.repeat}
            <span class="kin-badge shrink-0">done</span>
          {/if}
          <div class="flex gap-1 shrink-0">
          {#if r.status === 'fired'}
            <button
              class="kin-btn-ghost text-teal-300/80 hover:text-teal-300"
              onclick={() => act(r.id, 'ack')}
              disabled={pending.includes(r.id)}
              title="Mark as done"
            >
              <Check size={14} /> Done
            </button>
            {#if r.repeat}
              <button
                class="kin-btn-ghost text-white/50 hover:text-red-300"
                onclick={() => {
                  if (confirm('Stop this repeating reminder?\n\nIt will not come back. Done just handles this one.'))
                    act(r.id, 'stop');
                }}
                disabled={pending.includes(r.id)}
                title="End the series"
              >
                Stop
              </button>
            {/if}
            <div class="relative" data-snooze>
              <button
                class="kin-btn-ghost text-white/60"
                onclick={() => (snoozeOpen = snoozeOpen === r.id ? null : r.id)}
                disabled={pending.includes(r.id)}
                title="Remind me again later"
                aria-haspopup="menu"
                aria-expanded={snoozeOpen === r.id}
              >
                <Clock size={14} /> Snooze
              </button>
              {#if snoozeOpen === r.id}
                <div
                  class="absolute right-0 mt-1 z-10 kin-glass rounded-lg p-1 min-w-[10rem] flex flex-col"
                  role="menu"
                >
                  <button
                    class="kin-btn-ghost justify-start"
                    role="menuitem"
                    disabled={pending.includes(r.id)}
                    onclick={() => act(r.id, 'snooze', 10)}
                  >
                    10 min
                  </button>
                  <button
                    class="kin-btn-ghost justify-start"
                    role="menuitem"
                    disabled={pending.includes(r.id)}
                    onclick={() => act(r.id, 'snooze', 60)}
                  >
                    1 h
                  </button>
                  <button
                    class="kin-btn-ghost justify-start"
                    role="menuitem"
                    disabled={pending.includes(r.id)}
                    onclick={() => act(r.id, 'snooze', minutesUntilTomorrowNine())}
                  >
                    Tomorrow 9:00
                  </button>
                </div>
              {/if}
            </div>
          {:else}
            {#if r.status === 'scheduled' && !r.repeat}
              <!-- Finished before its time: Done, not Delete — the entry
                   moves to the Done section and stays as a record, and it
                   will not remind any more. A repeating reminder has no
                   Done before it is due: there is nothing of this
                   occurrence to finish yet, and Stop ends the series. -->
              <button
                class="kin-btn-ghost text-teal-300/80 hover:text-teal-300"
                onclick={() => act(r.id, 'ack')}
                disabled={pending.includes(r.id)}
                title="Mark as done — it will not remind you"
              >
                <Check size={14} /> Done
              </button>
            {/if}
            {#if r.repeat && r.status !== 'done' && r.status !== 'cancelled'}
              <!-- A snoozed repeat is `scheduled` until it comes back (0.2.130),
                   so it lands here rather than in the cluster above. Ending
                   the series must not have to wait for the next poke — and
                   Delete's confirm says nothing about every future occurrence
                   going with it. -->
              <button
                class="kin-btn-ghost text-white/50 hover:text-red-300"
                onclick={() => {
                  if (confirm('Stop this repeating reminder?\n\nIt will not come back.'))
                    act(r.id, 'stop');
                }}
                disabled={pending.includes(r.id)}
                title="End the series"
              >
                Stop
              </button>
            {/if}
            <button
              class="kin-btn-ghost text-red-300/70 hover:text-red-300"
              onclick={() => remove(r)}
              title="Delete this reminder"
            >
              <Trash2 size={14} />
            </button>
          {/if}
          </div>
        </div>
      </div>
    {/snippet}

    {#each sections as sec, i (sec.key)}
      <h2
        class="text-xs uppercase tracking-wider {sec.tone} {i > 0
          ? 'pt-4 border-t border-white/10'
          : ''}"
      >
        {sec.title}
      </h2>
      {#each sec.days as day (`${sec.key}|${day.key}`)}
        <section class="space-y-2">
          <h2
            class="text-sm font-semibold {sec.key !== 'done' &&
            (day.label === 'Today' || day.label === 'Tomorrow')
              ? 'text-teal-300'
              : 'text-white/50'}"
          >
            {day.label}
          </h2>
          {#each day.items as r (r.id)}
            {@render row(r)}
          {/each}
        </section>
      {/each}
    {/each}
  </div>
</main>

<style>
  /* Two lines keeps a list of reminders scannable; the rest is one click
     away, and the popup shows it in full when the reminder fires. */
  .kin-row-clamp {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }
</style>
