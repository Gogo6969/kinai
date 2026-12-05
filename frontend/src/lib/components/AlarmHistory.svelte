<script lang="ts">
  /**
   * The alarm list — a small arrow at the top right of the chat that opens
   * every alarm reminder this member has: the ones still to come, the one
   * ringing now, and the ones already handled (struck through).
   *
   * One line per alarm, latest first, in a box that scrolls. A click on a
   * line opens that alarm underneath it — the whole text, when, what state
   * it is in, which kind of alarm — and, while it is still open, the switch
   * to change the kind or take the alarm off.
   *
   * It reads `app.reminders`, the same list the Calendar shows, so it works
   * on the host and on a family device alike and needs no call of its own
   * beyond refreshing that list when it opens.
   */
  import { ChevronDown, Check, CalendarDays, Repeat2 } from '@lucide/svelte';
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/app.svelte';
  import type { Reminder } from '$lib/api';
  import { dayLabel, dayOf, splitLinks, timeOf } from '$lib/reminders';
  import AlarmSwitch from './AlarmSwitch.svelte';

  let open = $state(false);
  /** The line whose details are showing (one at a time). */
  let shownId = $state<string | null>(null);
  /** Alarms seen since the list was opened. Taking an alarm off with the
   *  switch must not make the line vanish under the pointer — it stays
   *  until the list is closed. */
  let kept = $state<string[]>([]);
  let rootEl: HTMLDivElement | undefined = $state();

  const available = $derived(
    app.config?.mode === 'host' || app.hostInfo?.host_reminders === true
  );

  /** The clock a line shows: a repeating alarm that is waiting right now is
   *  about the occurrence that fired, not the next one. */
  function clockOf(r: Reminder): string {
    return r.repeat && r.status === 'fired' && r.occurrence_local ? r.occurrence_local : r.due_local;
  }

  const alarms = $derived(
    app.reminders
      .filter((r) => !!r.alarm || kept.includes(r.id))
      // Latest first: what is still to come on top, history below.
      .sort((a, b) => b.due_at.localeCompare(a.due_at))
  );
  const ringing = $derived(
    app.reminders.some((r) => !!r.alarm && (r.status === 'fired' || r.status === 'firing'))
  );

  $effect(() => {
    if (!open) return;
    const ids = app.reminders.filter((r) => !!r.alarm).map((r) => r.id);
    const fresh = ids.filter((id) => !kept.includes(id));
    if (fresh.length > 0) kept = [...kept, ...fresh];
  });

  function toggle() {
    open = !open;
    if (open) {
      void app.loadReminders();
    } else {
      close();
    }
  }
  function close() {
    open = false;
    shownId = null;
    kept = [];
  }

  function when(r: Reminder): string {
    const c = clockOf(r);
    return `${dayLabel(dayOf(c), new Date(), r.tz)} ${timeOf(c)}`;
  }
  function isDone(r: Reminder): boolean {
    return r.status === 'done' || r.status === 'cancelled';
  }
  function stateWords(r: Reminder): string {
    if (r.status === 'fired' || r.status === 'firing') return 'Waiting for you now';
    if (r.status === 'scheduled') return 'Still to come';
    return 'Done';
  }
  function kindWords(r: Reminder): string {
    return (
      (
        {
          frame: 'Blinking red frame',
          sound: 'Alarm sound',
          both: 'Blinking red frame and alarm sound',
        } as Record<string, string>
      )[r.alarm ?? ''] ?? 'No alarm now'
    );
  }
  const repeatWords: Record<string, string> = {
    daily: 'every day',
    weekdays: 'every weekday',
    weekly: 'every week',
    monthly: 'every month',
  };
</script>

<svelte:window
  onclick={(e) => {
    if (open && rootEl && !rootEl.contains(e.target as Node)) close();
  }}
/>

{#if available}
  <!-- Escape closes the list from inside it only, and goes no further: the
       chat has its own uses for Escape. -->
  <div
    bind:this={rootEl}
    class="kin-alarms"
    role="presentation"
    onkeydown={(e) => {
      if (open && e.key === 'Escape') {
        e.stopPropagation();
        e.preventDefault();
        close();
      }
    }}
  >
    <button
      type="button"
      class="kin-alarms-arrow {open ? 'is-open' : ''}"
      aria-label="Alarms"
      aria-expanded={open}
      aria-controls="kin-alarm-list"
      title={ringing ? 'Alarms — one is waiting for you' : 'Alarms'}
      onclick={toggle}
    >
      <ChevronDown size={13} aria-hidden="true" />
      {#if ringing}
        <span class="kin-alarms-dot" aria-hidden="true"></span>
      {/if}
    </button>

    {#if open}
      <div id="kin-alarm-list" class="kin-alarms-panel" role="region" aria-label="Alarms">
        <div class="kin-alarms-head">
          <span>Alarms</span>
          {#if alarms.length > 0}
            <span class="kin-alarms-count">{alarms.length}</span>
          {/if}
        </div>
        {#if alarms.length === 0}
          <p class="kin-alarms-empty">
            No alarms yet. Ask KinAI: “Remind me at 3 with an alarm to …”, or switch one on for a
            reminder in the Calendar.
          </p>
        {:else}
          <ul class="kin-alarms-list">
            {#each alarms as r (r.id)}
              {@const done = isDone(r)}
              {@const now = r.status === 'fired' || r.status === 'firing'}
              {@const text = splitLinks(r.text).prose || r.text}
              <li>
                <button
                  type="button"
                  class="kin-alarms-row {done ? 'is-done' : ''} {shownId === r.id ? 'is-shown' : ''}"
                  aria-expanded={shownId === r.id}
                  title={text}
                  onclick={() => (shownId = shownId === r.id ? null : r.id)}
                >
                  <span class="kin-alarms-mark {now ? 'is-now' : ''}" aria-hidden="true">
                    {#if done}<Check size={11} />{/if}
                  </span>
                  <span class="kin-alarms-when">{when(r)}</span>
                  <span class="kin-alarms-text">{text}</span>
                </button>
                {#if shownId === r.id}
                  <div class="kin-alarms-detail">
                    <p class="kin-alarms-full">{text}</p>
                    <dl>
                      <dt>When</dt>
                      <dd>
                        {when(r)}
                        {#if r.repeat}
                          <span class="kin-alarms-repeat">
                            <Repeat2 size={11} aria-hidden="true" />
                            {repeatWords[r.repeat] ?? r.repeat}
                          </span>
                        {/if}
                      </dd>
                      <dt>State</dt>
                      <dd class={now ? 'kin-alarms-nowtext' : ''}>{stateWords(r)}</dd>
                      <dt>Alarm</dt>
                      <dd>{kindWords(r)}</dd>
                    </dl>
                    <div class="kin-alarms-actions">
                      <AlarmSwitch reminder={r} label={false} />
                      <button
                        type="button"
                        class="kin-alarms-link"
                        onclick={() => {
                          close();
                          void goto('/calendar');
                        }}
                      >
                        <CalendarDays size={12} aria-hidden="true" /> Calendar
                      </button>
                    </div>
                  </div>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  /* Dark is the default and the light theme is an allowlist in app.css, so
     every colour here states both sides itself. */
  /* The arrow lives in the chat's right-hand gutter (24px of padding), so
     no message ever scrolls underneath it: 18px wide, 5px from the edge.
     When the chat has a scrollbar (8px) it covers 3px of the track's top. */
  .kin-alarms {
    position: absolute;
    top: 3px;
    right: 5px;
    z-index: 30;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }
  .kin-alarms-arrow {
    position: relative;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 0.3rem;
    color: rgba(255, 255, 255, 0.6);
    background: rgba(15, 23, 42, 0.6);
    transition:
      background-color 120ms,
      color 120ms;
  }
  .kin-alarms-arrow:hover,
  .kin-alarms-arrow.is-open {
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
  }
  .kin-alarms-arrow :global(svg) {
    transition: transform 150ms;
  }
  .kin-alarms-arrow.is-open :global(svg) {
    transform: rotate(180deg);
  }
  :global(html.light) .kin-alarms-arrow {
    color: rgba(15, 23, 42, 0.5);
    background: rgba(255, 255, 255, 0.7);
  }
  :global(html.light) .kin-alarms-arrow:hover,
  :global(html.light) .kin-alarms-arrow.is-open {
    background: rgba(0, 0, 0, 0.08);
    color: #0f172a;
  }
  .kin-alarms-dot {
    position: absolute;
    top: -1px;
    right: -1px;
    width: 7px;
    height: 7px;
    border-radius: 9999px;
    background: #ff1f2e;
  }

  /* Opaque on purpose: WebKitGTK (the Linux client) does not render
     backdrop-blur, so a glass surface would let the chat bleed through. */
  .kin-alarms-panel {
    margin-top: 6px;
    width: min(21rem, calc(100vw - 2rem));
    max-height: min(26rem, 70vh);
    display: flex;
    flex-direction: column;
    border-radius: 0.75rem;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: #0f172a;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
    overflow: hidden;
  }
  :global(html.light) .kin-alarms-panel {
    border-color: rgba(0, 0, 0, 0.12);
    background: #ffffff;
    box-shadow: 0 12px 32px rgba(15, 23, 42, 0.18);
  }
  .kin-alarms-head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.75rem;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }
  :global(html.light) .kin-alarms-head {
    color: rgba(15, 23, 42, 0.55);
    border-bottom-color: rgba(0, 0, 0, 0.08);
  }
  .kin-alarms-count {
    margin-left: auto;
    font-weight: 500;
    letter-spacing: 0;
    font-variant-numeric: tabular-nums;
  }
  .kin-alarms-empty {
    padding: 0.75rem;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.5);
  }
  :global(html.light) .kin-alarms-empty {
    color: rgba(15, 23, 42, 0.6);
  }
  .kin-alarms-list {
    overflow-y: auto;
    padding: 0.25rem;
    margin: 0;
    list-style: none;
  }

  /* One line per alarm, whatever its length. */
  .kin-alarms-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    padding: 0.375rem 0.5rem;
    border-radius: 0.375rem;
    font-size: 12.5px;
    text-align: left;
    color: rgba(255, 255, 255, 0.9);
    white-space: nowrap;
  }
  .kin-alarms-row:hover,
  .kin-alarms-row.is-shown {
    background: rgba(255, 255, 255, 0.08);
  }
  :global(html.light) .kin-alarms-row {
    color: #0f172a;
  }
  :global(html.light) .kin-alarms-row:hover,
  :global(html.light) .kin-alarms-row.is-shown {
    background: rgba(0, 0, 0, 0.05);
  }
  .kin-alarms-mark {
    flex: none;
    display: grid;
    place-items: center;
    width: 12px;
    height: 12px;
    border-radius: 9999px;
    border: 1.5px solid rgba(255, 255, 255, 0.35);
    color: rgba(255, 255, 255, 0.55);
  }
  .kin-alarms-row.is-done .kin-alarms-mark {
    border-color: transparent;
  }
  .kin-alarms-mark.is-now {
    border-color: #ff1f2e;
    background: #ff1f2e;
  }
  :global(html.light) .kin-alarms-mark {
    border-color: rgba(15, 23, 42, 0.35);
    color: rgba(15, 23, 42, 0.55);
  }
  :global(html.light) .kin-alarms-row.is-done .kin-alarms-mark {
    border-color: transparent;
  }
  :global(html.light) .kin-alarms-mark.is-now {
    border-color: #dc1428;
    background: #dc1428;
  }
  .kin-alarms-when {
    flex: none;
    font-variant-numeric: tabular-nums;
    color: #5eead4;
  }
  :global(html.light) .kin-alarms-when {
    color: #0f766e;
  }
  .kin-alarms-text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Done: struck through and quiet, time included. */
  .kin-alarms-row.is-done .kin-alarms-when,
  .kin-alarms-row.is-done .kin-alarms-text {
    text-decoration: line-through;
    color: rgba(255, 255, 255, 0.4);
  }
  :global(html.light) .kin-alarms-row.is-done .kin-alarms-when,
  :global(html.light) .kin-alarms-row.is-done .kin-alarms-text {
    color: rgba(15, 23, 42, 0.45);
  }

  .kin-alarms-detail {
    margin: 2px 0.25rem 0.375rem 1.625rem;
    padding: 0.5rem 0.625rem;
    border-radius: 0.5rem;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    font-size: 12px;
    color: rgba(255, 255, 255, 0.85);
  }
  :global(html.light) .kin-alarms-detail {
    border-color: rgba(0, 0, 0, 0.08);
    background: rgba(0, 0, 0, 0.03);
    color: #0f172a;
  }
  .kin-alarms-full {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    line-height: 1.45;
    max-height: 9rem;
    overflow-y: auto;
  }
  .kin-alarms-detail dl {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 0.75rem;
    row-gap: 2px;
    margin: 0.5rem 0 0;
  }
  .kin-alarms-detail dt {
    color: rgba(255, 255, 255, 0.45);
  }
  :global(html.light) .kin-alarms-detail dt {
    color: rgba(15, 23, 42, 0.55);
  }
  .kin-alarms-detail dd {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.375rem;
  }
  .kin-alarms-repeat {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: rgba(255, 255, 255, 0.5);
  }
  :global(html.light) .kin-alarms-repeat {
    color: rgba(15, 23, 42, 0.55);
  }
  .kin-alarms-nowtext {
    color: #ff8a93;
  }
  :global(html.light) .kin-alarms-nowtext {
    color: #b3121f;
  }
  .kin-alarms-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
  .kin-alarms-link {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 11px;
    color: #5eead4;
  }
  .kin-alarms-link:hover {
    text-decoration: underline;
  }
  :global(html.light) .kin-alarms-link {
    color: #0f766e;
  }
</style>
