<script lang="ts">
  /**
   * The alarm switch of one reminder: Off, Frame, Sound, Both.
   *
   * Used by the due popup, the Calendar rows and the alarm list, so the
   * three cannot drift apart. It changes nothing but how the reminder
   * announces itself — not its time, not whether it is done — and on a
   * reminder that is waiting right now the frame and the sound start or
   * stop at once, because the popup rings by what its rows say.
   *
   * Renders nothing when this window cannot change an alarm (a family
   * device whose host is older) or when the reminder is finished: a
   * control that can only answer "no" is worse than no control.
   */
  import { Bell, BellOff } from '@lucide/svelte';
  import { app } from '$lib/stores/app.svelte';
  import type { AlarmKind, Reminder } from '$lib/api';

  let { reminder, label = true }: { reminder: Reminder; label?: boolean } = $props();

  const CHOICES: { value: AlarmKind; text: string; title: string }[] = [
    { value: '', text: 'Off', title: 'No alarm — the reminder only pops up' },
    { value: 'frame', text: 'Frame', title: 'A red frame blinks around the screen until you react' },
    { value: 'sound', text: 'Sound', title: 'An alarm sound repeats until you react' },
    { value: 'both', text: 'Both', title: 'Blinking red frame and alarm sound until you react' },
  ];

  const current = $derived((reminder.alarm ?? '') as AlarmKind);
  const open = $derived(
    reminder.status === 'scheduled' || reminder.status === 'firing' || reminder.status === 'fired'
  );
  let busy = $state(false);

  async function choose(value: AlarmKind) {
    if (busy || value === current) return;
    busy = true;
    try {
      await app.setReminderAlarm(reminder.id, value);
    } catch (e) {
      const msg = String(e).replace(/^Error:\s*/, '');
      console.warn('alarm change failed:', e);
      window.dispatchEvent(
        new CustomEvent('kin-toast', {
          detail: { msg: `✗ Couldn't change the alarm: ${msg}`, ms: 5000 },
        })
      );
      // The row may have changed under us (done on another device).
      void app.loadReminders();
    } finally {
      busy = false;
    }
  }
</script>

{#if open && app.canEditAlarm}
  <div class="kin-alarm-switch" data-alarm-switch={reminder.id}>
    {#if label}
      <span class="kin-alarm-label">
        {#if current}
          <Bell size={12} aria-hidden="true" />
        {:else}
          <BellOff size={12} aria-hidden="true" />
        {/if}
        Alarm
      </span>
    {/if}
    <div class="kin-alarm-group" role="radiogroup" aria-label="Alarm for this reminder">
      {#each CHOICES as c (c.value)}
        <button
          type="button"
          role="radio"
          aria-checked={current === c.value}
          class="kin-alarm-choice {current === c.value ? 'is-on' : ''} {c.value ? 'is-alarm' : ''}"
          title={c.title}
          disabled={busy}
          onclick={(e) => {
            e.stopPropagation();
            void choose(c.value);
          }}
        >
          {c.text}
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  /* Dark is the default and the light theme is an allowlist in app.css, so
     every colour here states both sides itself. */
  .kin-alarm-switch {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
  }
  .kin-alarm-label {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.45);
  }
  :global(html.light) .kin-alarm-label {
    color: rgba(15, 23, 42, 0.55);
  }
  .kin-alarm-group {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: 0.5rem;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.04);
  }
  :global(html.light) .kin-alarm-group {
    border-color: rgba(0, 0, 0, 0.1);
    background: rgba(0, 0, 0, 0.03);
  }
  .kin-alarm-choice {
    border-radius: 0.375rem;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 500;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.6);
    transition:
      background-color 120ms,
      color 120ms;
  }
  .kin-alarm-choice:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
  .kin-alarm-choice:disabled {
    opacity: 0.5;
  }
  .kin-alarm-choice.is-on {
    background: rgba(255, 255, 255, 0.14);
    color: #fff;
  }
  /* A chosen alarm is red, the colour of the frame it stands for. */
  .kin-alarm-choice.is-on.is-alarm {
    background: rgba(255, 31, 46, 0.22);
    color: #ff8a93;
  }
  :global(html.light) .kin-alarm-choice {
    color: rgba(15, 23, 42, 0.6);
  }
  :global(html.light) .kin-alarm-choice:hover:not(:disabled) {
    background: rgba(0, 0, 0, 0.06);
    color: #0f172a;
  }
  :global(html.light) .kin-alarm-choice.is-on {
    background: rgba(0, 0, 0, 0.1);
    color: #0f172a;
  }
  :global(html.light) .kin-alarm-choice.is-on.is-alarm {
    background: rgba(220, 20, 40, 0.14);
    color: #b3121f;
  }
</style>
