<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { PromptRecall, recallDirection } from '$lib/promptRecall';
  import MessageBubble from './MessageBubble.svelte';
  import SpellLayer from './SpellLayer.svelte';
  import MicButton from './MicButton.svelte';
  import ThinkingDots from './ThinkingDots.svelte';
  import ThinkingPanel from './ThinkingPanel.svelte';
  import ToolPill from './ToolPill.svelte';
  import { app } from '$lib/stores/app.svelte';
  import { imageFromNativeClipboard, pastedFiles, pasteHasText } from '$lib/clipboardImage';

  /** Status line of the most recent tool for a streaming message, if any. */
  function lastToolNote(id: string): string | undefined {
    const acts = app.toolActivity[id];
    if (!acts?.length) return undefined;
    const last = acts[acts.length - 1];
    // ThinkingDots appends its own ellipsis; the Rust phrase carries one
    // because Telegram shows it raw. Strip it here or it renders "……".
    const raw = last.note ?? last.name.replace('_', ' ');
    return raw.replace(/[….]+$/, '');
  }
  import { streamMarkdown } from '$lib/stream-html';
  import { api, type Attachment } from '$lib/api';
  import { fileToDataUrl } from '$lib/image';
  import { resolveActiveSlot, slotFromCommand, slotName, slotCommand, type SlotSlug } from '$lib/activeModel';
  import { THIS_COMPUTER, isMac, MODIFIERS } from '$lib/platform';
  import { displayModelName } from '$lib/modelName';
  import { Send, Square, Paperclip, X, FileText, Image as ImageIcon, Check, ChevronUp, ZoomIn, SquarePen, CircleQuestionMark } from '@lucide/svelte';
  import ImagePreview from './ImagePreview.svelte';


  /** The overlay hotkey as the user's keyboard prints it, derived from
   *  the hotkey actually registered (config), never guessed from the
   *  platform alone. */
  const overlayHotkeyLabel = $derived.by(() => {
    const raw = app.config?.overlay?.hotkey || 'CmdOrCtrl+Space';
    return raw
      .split('+')
      .map((tok) => {
        switch (tok) {
          case 'CmdOrCtrl':
          case 'CommandOrControl':
            return isMac ? MODIFIERS.cmd : MODIFIERS.ctrl;
          case 'Cmd':
          case 'Command':
          case 'Super':
            return MODIFIERS.cmd;
          case 'Ctrl':
          case 'Control':
            return MODIFIERS.ctrl;
          case 'Alt':
          case 'Option':
            return MODIFIERS.alt;
          case 'Shift':
            return MODIFIERS.shift;
          default:
            return tok;
        }
      })
      .join(' ');
  });

  let input = $state('');
  let scrollEl: HTMLDivElement | undefined = $state();
  let inputEl: HTMLTextAreaElement | undefined = $state();
  let fileInputEl: HTMLInputElement | undefined = $state();
  let pendingAttachments = $state<Attachment[]>([]);
  // The pictures among them, and which one is open large (2026-12-20: a
  // 28 px thumbnail cannot tell you whether you pasted the right one).
  const pendingImages = $derived(
    pendingAttachments.filter((a) => a.kind === 'image' && !!a.data_url)
  );
  let previewIndex = $state<number | null>(null);
  // Sending, removing or clearing the pictures closes the preview, so the
  // next paste never pops a stale one open.
  $effect(() => {
    if (previewIndex !== null && previewIndex >= pendingImages.length) {
      previewIndex = pendingImages.length ? pendingImages.length - 1 : null;
    }
  });
  let dragging = $state(false);
  let attachmentError = $state('');
  // ↑/↓ prompt recall. The rules live in $lib/promptRecall; the prompt being
  // written is never thrown away by an arrow key.
  const recall = new PromptRecall();

  /** Walk the prompt list one step. False when there is nowhere to go. */
  function recallHistory(dir: -1 | 1, el: HTMLTextAreaElement): boolean {
    const next = recall.move(dir, input, app.inputHistory);
    if (next === null) return false;
    input = next;
    queueMicrotask(() => {
      autoGrowTextarea(el);
      el.selectionStart = el.selectionEnd = input.length;
    });
    return true;
  }

  // Slash-command autocomplete. Always shows the full list when the
  // input is exactly "/" or matches "/<partial>"; the menu disappears as
  // soon as the user types a space (because they're now writing the
  // prompt body), submits, or presses Escape.
  // Static base list — `/pic`, `/picHQ`, `/help` are always
  // technically callable (image-gen handler decides at run time).
  const BASE_SLASH_COMMANDS: Array<{ cmd: string; desc: string; hint?: string }> = [
    {
      cmd: '/pic',
      desc: 'Generate image · default 1280×720, ~5s',
      hint: 'Optional WxH prefix: /pic 1024x1024 sunset over Miami. With a picture attached it changes that picture: /pic give him a birthday crown',
    },
    {
      cmd: '/picHQ',
      desc: 'HQ image · default 1024×1024, ~30s',
      hint: 'Optional WxH prefix: /picHQ 1280x720 sunset over Miami',
    },
    {
      cmd: '/edit',
      desc: 'Change the newest picture in this chat again',
      hint: 'Say what should be different: /edit make the dress golden',
    },
    {
      cmd: '/newchat',
      desc: 'Start a fresh chat — no prior context (memory kept)',
      hint: 'Add a question to ask right away: /newchat what is rust?',
    },
    {
      cmd: '/voice',
      desc: 'Toggle spoken replies',
      hint: 'KinAI app: replies read aloud · Telegram: voice notes. /voice on | off',
    },
    { cmd: '/help', desc: 'List slash commands' },
  ];

  // `/fast` / `/high` / `/uncensored` only make sense when ≥2 model slots
  // are active — with one slot there's no choice to route, so the
  // slashes are pointless clutter. Hosts derive the active set from the
  // local config (mirroring the backend's `LlmSettings::is_active()`);
  // client peers have NO local LLM config, so they use the slot list
  // the host advertises in the Welcome envelope instead (hosts ≤0.2.79
  // don't send one — those clients keep the old empty-menu behavior).
  function isSlotActive(slot: { enabled?: boolean; base_url?: string; model?: string } | undefined): boolean {
    if (!slot) return false;
    if (slot.enabled === false) return false;
    return Boolean(slot.base_url?.trim() && slot.model?.trim());
  }
  const SLOT_MENU_TEXT: Record<string, { label: string; hint: string }> = {
    fast: { label: 'fast', hint: 'The everyday model — answers at once.' },
    balanced: { label: 'high', hint: 'Thinks longer before it answers — for questions that need working out.' },
    research: {
      label: 'research',
      hint: 'Longer, more thorough answers \u2014 one can take several minutes. Never picked by auto.',
    },
    deep: { label: 'uncensored', hint: 'Answers what the other models decline. Slower.' },
    online: {
      label: 'online',
      hint: 'Runs on the provider\u2019s servers, not at home \u2014 your message leaves the house.',
    },
  };
  // Host-mode slot liveness, refreshed when the slash menu opens (the
  // backend caches probes for 15s, so this stays cheap). Client mode
  // reads liveness from the host's Welcome advertisement instead.
  let slotHealth = $state<Record<string, boolean> | null>(null);
  let lastHealthFetch = 0;
  /** One-line description per slot for the model picker, mirroring the
   *  shape of the model menus users already know from other assistants:
   *  what it's for, then which model actually serves it. */
  const SLOT_GLYPH: Record<string, string> = {
    auto: '🔀',
    fast: '⚡',
    balanced: '🧠',
    research: '🔬',
    deep: '🔓',
    online: '☁️',
  };
  const SLOT_BLURB: Record<string, string> = {
    auto: 'Picks fast or high for each message',
    fast: 'Quick responses',
    balanced: 'Thinks longer',
    research: 'Thorough \u2014 can take minutes',
    deep: 'Answers what others won\u2019t',
    online: 'Leaves the house',
  };

  /** The slots this install can actually route to, with liveness — the
   *  single source for both the `/` autocomplete and the picker menu, so
   *  the two can never disagree about what is available. */
  /** Auto — KinAI picks fast or high for each message — exists where both
   *  of its models are set up. A family device asks its host: one older
   *  than 0.2.162 would hand `/auto` to the model as text. */
  const autoAvailable = $derived.by(() => {
    const cfg = app.config;
    if (cfg?.mode === 'client') return app.hostInfo?.host_auto === true;
    return isSlotActive(cfg?.llm) && isSlotActive(cfg?.llm_balanced);
  });

  const slotChoices = $derived.by(() => {
    const cfg = app.config;
    const wire = cfg?.mode === 'client' ? app.hostInfo?.host_slots : undefined;
    const slots: Array<{ slug: string; model: string; alive: boolean | null | undefined }> = wire?.length
      ? wire
          .filter((s) => Object.hasOwn(SLOT_MENU_TEXT, s.slug))
          .map((s) => ({ slug: s.slug, model: s.model, alive: slotHealth?.[s.slug] ?? s.alive }))
      : [
          { slug: 'fast', llm: cfg?.llm },
          { slug: 'balanced', llm: cfg?.llm_balanced },
          { slug: 'research', llm: cfg?.llm_research },
          { slug: 'deep', llm: cfg?.llm_deep },
          { slug: 'online', llm: cfg?.llm_online },
        ]
          .filter(({ llm }) => isSlotActive(llm))
          .map(({ slug, llm }) => ({
            slug,
            model: llm!.model,
            alive: slotHealth?.[slug] as boolean | null | undefined,
          }));
    // Auto first: it is what a new conversation is on.
    return autoAvailable ? [{ slug: 'auto', model: '', alive: true }, ...slots] : slots;
  });

  let slotMenuOpen = $state(false);
  /** Anchor the picker to its right edge when there isn't room to the
   *  right. The composer starts after the sidebar, so on a narrow window
   *  a left-anchored 18rem menu runs off the screen (measured: 32px over
   *  at a 514px window). Decided when it opens, from the real geometry. */
  let slotMenuAlignRight = $state(false);

  /** Dismiss the picker on outside click or Escape — a menu you can only
   *  close by choosing something is a trap. */
  $effect(() => {
    if (!slotMenuOpen) return;
    const onDown = (e: MouseEvent) => {
      const t = e.target as HTMLElement | null;
      if (!t?.closest('[data-slot-menu]')) slotMenuOpen = false;
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') slotMenuOpen = false;
    };
    document.addEventListener('mousedown', onDown, true);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDown, true);
      document.removeEventListener('keydown', onKey);
    };
  });

  /** Switch slots by sending the slash command — the same path typing
   *  `/deep` takes, so the sticky per-thread selection is set by the one
   *  piece of code that already owns it, and the thread keeps its usual
   *  visible confirmation. */
  function pickSlot(slug: string) {
    slotMenuOpen = false;
    if (slug === activeModel.slot) return;
    void app.send(slotCommand(slug));
  }

  /** Menu → New chat: what `/newchat` does. Whatever is already typed
   *  stays in the box, ready to be asked in the new chat. */
  async function menuNewChat() {
    slotMenuOpen = false;
    try {
      await app.newThread();
      inputEl?.focus();
    } catch (e) {
      const msg = String(e).replace(/^Error:\s*/, '');
      window.dispatchEvent(
        new CustomEvent('kin-toast', { detail: { msg: `✗ Couldn't start a new chat: ${msg}`, ms: 5000 } })
      );
    }
  }

  /** Menu → Help: sends `/help`, so the list comes from the host and names
   *  exactly what it offers. Waits its turn behind a running answer. */
  function menuHelp() {
    slotMenuOpen = false;
    follow = true;
    app.enqueue('/help');
  }

  const SLASH_COMMANDS = $derived.by(() => {
    const cfg = app.config;
    // Wire list only while actually IN client mode — app.hostInfo is
    // never cleared, so after a live client→host reconfiguration a
    // stale advertisement would otherwise beat the fresh local config.
    const wire = cfg?.mode === 'client' ? app.hostInfo?.host_slots : undefined;
    const slots: Array<{ slug: string; model: string; alive?: boolean | null }> = wire?.length
      ? wire
          .filter((s) => Object.hasOwn(SLOT_MENU_TEXT, s.slug))
          // Fresh liveness (fetched when the menu opened) beats the
          // connect-time snapshot from the Welcome advertisement.
          .map((s) => ({ ...s, alive: slotHealth?.[s.slug] ?? s.alive }))
      : [
          { slug: 'fast', llm: cfg?.llm },
          { slug: 'balanced', llm: cfg?.llm_balanced },
          { slug: 'research', llm: cfg?.llm_research },
          { slug: 'deep', llm: cfg?.llm_deep },
          { slug: 'online', llm: cfg?.llm_online },
        ]
          .filter(({ llm }) => isSlotActive(llm))
          .map(({ slug, llm }) => ({ slug, model: llm!.model, alive: slotHealth?.[slug] }));
    // Model switches only appear when there's an actual choice (≥2 slots).
    // A configured-but-offline slot stays LISTED (hiding it while its
    // server restarts would make the menu flicker confusingly) but is
    // marked, and the turn-level failover covers actually picking it.
    const extra =
      slots.length >= 2
        ? slots.map(({ slug, model, alive }) => ({
            cmd: slotCommand(slug),
            desc:
              alive === false
                ? `⚠️ ${SLOT_MENU_TEXT[slug].label} model (${displayModelName(model)}) — offline right now, switches by itself`
                : `Use the ${SLOT_MENU_TEXT[slug].label} model (${displayModelName(model)})`,
            hint: SLOT_MENU_TEXT[slug].hint,
          }))
        : [];
    const auto = autoAvailable
      ? [
          {
            cmd: '/auto',
            desc: 'Let KinAI pick fast or high for each message',
            hint: 'New conversations start this way. The badge under each answer shows which model answered.',
          },
        ]
      : [];
    return [...auto, ...extra, ...BASE_SLASH_COMMANDS];
  });
  let slashIndex = $state(0);
  const slashFiltered = $derived.by(() => {
    // trimStart only — a TRAILING space means the command is complete
    // (applySlash appends one), and the menu must close so the next
    // Return submits. With trim() the menu re-captured Return forever,
    // making bare slash commands unsendable by keyboard.
    const t = input.trimStart();
    if (!t.startsWith('/') || /\s/.test(t)) return [];
    const q = t.toLowerCase();
    return SLASH_COMMANDS.filter((c) => c.cmd.toLowerCase().startsWith(q));
  });
  $effect(() => {
    void slashFiltered.length;
    slashIndex = 0;
  });
  // While the slash menu is showing, refresh slot liveness (throttled —
  // the backend's own cache makes repeat calls ~free, this throttle just
  // avoids an IPC call per keystroke). Hosts probe locally; clients ask
  // the host over the WS (slot_health handles both).
  /** Refresh host-mode slot liveness. Throttled — the backend caches
   *  probes for 15s, and both the `/` autocomplete and the model picker
   *  ask for it whenever they open. */
  function refreshSlotHealth() {
    const now = Date.now();
    if (now - lastHealthFetch < 5000) return;
    lastHealthFetch = now;
    api
      .slotHealth()
      .then((h) => (slotHealth = h))
      .catch(() => {});
  }
  $effect(() => {
    if (slashFiltered.length === 0) return;
    refreshSlotHealth();
  });
  function applySlash(cmd: string) {
    input = cmd + ' ';
    queueMicrotask(() => {
      inputEl?.focus();
      autoGrowTextarea(inputEl);
    });
  }

  // Hard cap matches the server's MAX_BYTES (25 MB) so the user gets a
  // friendly local error instead of a wire-time rejection.
  const MAX_BYTES = 25 * 1024 * 1024;
  const SUPPORTED_MIMES = /^(application\/pdf|image\/(png|jpe?g|gif|webp))$/i;

  async function ingestFiles(files: FileList | File[]) {
    attachmentError = '';
    const accepted: Attachment[] = [];
    for (const file of Array.from(files)) {
      if (file.size > MAX_BYTES) {
        attachmentError = `${file.name} is too large (${Math.round(file.size / (1024 * 1024))} MB; max 25 MB).`;
        continue;
      }
      if (file.type && !SUPPORTED_MIMES.test(file.type)) {
        attachmentError = `${file.name}: only PDFs and images are supported right now.`;
        continue;
      }
      try {
        const dataUrl = await fileToDataUrl(file);
        accepted.push({
          kind: file.type.startsWith('image/') ? 'image' : 'file',
          mime: file.type || null,
          name: file.name || null,
          data_url: dataUrl,
        });
      } catch (e) {
        attachmentError = `Couldn't read ${file.name}: ${String(e)}`;
      }
    }
    if (accepted.length) {
      pendingAttachments = [...pendingAttachments, ...accepted];
    }
  }


  function removeAttachment(idx: number) {
    pendingAttachments = pendingAttachments.filter((_, i) => i !== idx);
  }

  function onPaste(e: ClipboardEvent) {
    const files = pastedFiles(e);
    if (files.length > 0) {
      e.preventDefault();
      void ingestFiles(files);
      return;
    }
    // Text: the native paste inserts it.
    if (pasteHasText(e)) return;
    // Neither a file nor text — what the Linux engine hands over for a
    // screenshot on the clipboard. Read the OS clipboard directly (see
    // clipboardImage.ts); nothing to prevent, the native paste is empty.
    void imageFromNativeClipboard().then((f) => {
      if (f) void ingestFiles([f]);
    });
  }

  function onDragOver(e: DragEvent) {
    if (!e.dataTransfer?.types?.includes('Files')) return;
    e.preventDefault();
    dragging = true;
  }
  function onDragLeave() {
    dragging = false;
  }
  function onDrop(e: DragEvent) {
    e.preventDefault();
    // The window-level catcher below must not ingest this drop a second
    // time — the composer owns it.
    e.stopPropagation();
    dragging = false;
    const files = e.dataTransfer?.files;
    if (files && files.length > 0) void ingestFiles(files);
  }

  // A file dropped ANYWHERE in the chat — the message list included —
  // attaches, exactly like a drop on the composer. Before this, only the
  // composer intercepted drops; everywhere else fell through to the
  // webview default, which navigates the whole app to the dropped file
  // (the root layout now swallows that default, this handler adds the
  // attach). Composer drops stop propagating above, so no double-ingest.
  function onWindowDrop(e: DragEvent) {
    clearTimeout(dragRingTimer);
    dragging = false;
    const files = e.dataTransfer?.files;
    if (files && files.length > 0) {
      e.preventDefault();
      void ingestFiles(files);
    }
    // Text/URL drops fall through to the root layout guard, which blocks
    // navigation everywhere except native text-insertion into editables.
  }
  // The drop-ring is driven by a refreshing timeout instead of dragleave:
  // WKWebView populates dragleave's relatedTarget unreliably, which made
  // the ring flicker during in-page transitions and stick after the drag
  // left the window. dragover keeps firing while a drag is over the
  // window — but for a STATIONARY drag the spec only promises a pulse
  // every 350ms (±200ms), and some engines (Linux WebKitGTK, Windows
  // WebView2) pulse only on pointer movement. 700ms sits above the
  // spec's worst gap, so a held-still file doesn't strobe the ring; the
  // ring still fades well under a second after the drag truly leaves.
  const DRAG_RING_LINGER_MS = 700;
  let dragRingTimer: ReturnType<typeof setTimeout> | undefined;
  function onWindowDragOver(e: DragEvent) {
    if (!e.dataTransfer?.types?.includes('Files')) return;
    e.preventDefault();
    // Files dropped anywhere in the chat attach — say so with the cursor
    // (the root layout marks everything else "none").
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
    // Light the composer's drop ring wherever the drag is — it tells the
    // user where the file will land.
    dragging = true;
    clearTimeout(dragRingTimer);
    dragRingTimer = setTimeout(() => (dragging = false), DRAG_RING_LINGER_MS);
  }

  // The composer grows with its text, measured on a hidden twin textarea
  // (`sizerEl`), never on the live box. The old way — collapse the live box
  // to `height: auto`, read its scrollHeight, set it back — resized the
  // message list above on every keystroke and forced a synchronous layout
  // of every loaded message, twice (the input handler and the effect below
  // both ran it). Measured with 500 messages: 6 ms per keystroke against
  // 1.1 ms on a short thread in Chromium, and far worse in the WebKitGTK the
  // Linux app runs in — letters appeared behind the typing on a long
  // family thread. Now the live box is touched only when its height
  // actually changes (a line wraps), so typing costs the same on any thread.
  let sizerEl: HTMLTextAreaElement | undefined = $state();
  let lastHeight = -1;
  let lastWidth = -1;
  function autoGrowTextarea(el?: HTMLTextAreaElement) {
    if (!el) return;
    let want: number;
    if (sizerEl) {
      const width = el.offsetWidth;
      if (width !== lastWidth) {
        sizerEl.style.width = width + 'px';
        lastWidth = width;
      }
      sizerEl.value = el.value;
      want = Math.min(sizerEl.scrollHeight, 200);
    } else {
      el.style.height = 'auto';
      want = Math.min(el.scrollHeight, 200);
      lastHeight = -1;
    }
    if (want !== lastHeight) {
      el.style.height = want + 'px';
      lastHeight = want;
    }
  }
  // Re-fit whenever the bound value changes (typing, paste, programmatic
  // changes, submit-clears) — the one place the composer is measured.
  $effect(() => {
    void input;
    queueMicrotask(() => autoGrowTextarea(inputEl));
  });

  const messages = $derived(
    app.activeThreadId ? app.messages[app.activeThreadId] ?? [] : []
  );

  // Which slot is answering right now, shown as a `fast:` / `balanced:` /
  // `deep:` prompt label on the composer so it is never a guess. A
  // `/fast|/balanced|/deep` still sitting in the box counts immediately —
  // the label tracks what pressing Enter would do, not the last turn.
  const configuredModel = (slot: SlotSlug) =>
    slot === 'fast'
      ? app.config?.llm?.model
      : slot === 'balanced'
        ? app.config?.llm_balanced?.model
        : slot === 'deep'
          ? app.config?.llm_deep?.model
          : slot === 'online'
            ? app.config?.llm_online?.model
            : slot === 'research'
              ? app.config?.llm_research?.model
              : undefined;
  const pendingSlot = $derived(slotFromCommand(input));
  /** What the dots say while a research answer is on its way: it can
   *  take minutes, often with nothing to show for the first one. A host
   *  knows its own limit; a family device says it without a number. */
  /** The picker's line for research: how long it can take, with the
   *  host's own number where this install knows it. */
  const researchBlurb = $derived.by(() => {
    const n = app.config?.mode === 'client' ? undefined : app.config?.research?.expected_minutes;
    return n ? `Thorough \u2014 up to ${n} min` : SLOT_BLURB.research;
  });
  const researchWaitLabel = $derived.by(() => {
    const n = app.config?.mode === 'client' ? undefined : app.config?.research?.expected_minutes;
    return n ? `Researching \u2014 this can take up to ${n} minute${n === 1 ? '' : 's'}` : 'Researching \u2014 this can take several minutes';
  });
  const activeModel = $derived.by(() => {
    const resolved = resolveActiveSlot(
      messages,
      app.metricsByMsgId,
      configuredModel,
      app.hostInfo?.host_slots,
      autoAvailable ? 'auto' : 'fast',
    );
    if (!pendingSlot || pendingSlot === resolved.slot) return resolved;
    // Re-resolve for the slot the user is about to switch to.
    return resolveActiveSlot(
      [{ id: '__pending', role: 'user', content: `/${pendingSlot}` } as any],
      {},
      configuredModel,
      app.hostInfo?.host_slots,
    );
  });
  // A turn is "in progress" as soon as ANY of its streams have produced
  // anything — token deltas, chain-of-thought, or a tool call. Restricting
  // this to `streaming` keys alone would hide the thinking-dots placeholder
  // during the long pre-token phase of a tool-using response (the model
  // emits reasoning + tool events first, real tokens only after the tool
  // returns), which is exactly when the live indicator matters most.
  //
  // Scoped to the ACTIVE thread. Without the filter every in-flight turn
  // rendered its thinking-dots in whichever conversation was on screen, so
  // asking something in a new chat showed the model "thinking" in the old
  // one too (field report 2026-07-30). A turn with no recorded thread is
  // shown rather than hidden: losing a live indicator is worse than an
  // extra one, and `turnErrors` two lines down takes the same view.
  const inActiveThread = (id: string) => {
    const owner = app.turnThreads[id];
    return owner === undefined || owner === '' || owner === app.activeThreadId;
  };
  const streamingIds = $derived(
    Array.from(
      new Set([
        ...Object.keys(app.streaming),
        ...Object.keys(app.reasoning),
        ...Object.keys(app.toolActivity),
      ])
    ).filter(inActiveThread)
  );
  const toolIds = $derived(Object.keys(app.toolActivity).filter(inActiveThread));
  /** Failed-turn error bubbles belonging to the ACTIVE thread. Also
   *  gates the empty-state welcome screen — a brand-new thread whose
   *  first message failed must show the error, not the welcome. */
  const threadErrors = $derived(
    Object.entries(app.turnErrors).filter(([, v]) => v.threadId === app.activeThreadId)
  );

  // --- Stick to the bottom, but the reader wins ---
  //
  // Following the newest text is the default: that is what you want while
  // an answer writes itself. But a long answer is unreadable if the view
  // will not hold still — scroll up to read it from the beginning and the
  // next token drags you back down.
  //
  // So the pin is a REMEMBERED CHOICE, not a measurement. It releases the
  // moment the reader scrolls away from the bottom and re-engages when
  // they come back to it, exactly as `ThinkingPanel` already does for the
  // thinking box.
  //
  // Why remembered rather than "am I near the bottom right now": the
  // height changes under us on every token — markdown is re-parsed, images
  // resolve to their real size, the thinking panel grows — so a distance
  // measured against the layout of the previous frame is already stale,
  // and the old 120px version re-took the pin whenever the reader had only
  // nudged up a line or two. What the reader chose does not go stale.
  let follow = $state(true);
  /** Where we last parked it ourselves, so our own scroll is not mistaken
   *  for the reader moving. */
  let selfScrolledTo = -1;
  let lastTop = 0;

  // The rule is DIRECTION, not distance.
  //
  // A distance test cannot work at the start of an answer, which is
  // precisely where reading from the beginning matters. Three lines in,
  // the whole answer is barely taller than the window: scrolled right to
  // the top, the bottom is only ~50px away, so any "am I near the bottom"
  // threshold still says yes and takes the pin straight back. The reader
  // is pinned for the first screenful and only gets control once the
  // answer is tall enough to clear the threshold — "when it starts I
  // cannot stay at the top, later I can".
  //
  // Moving UP is unambiguous at any length: the reader went somewhere, so
  // stop dragging them. Coming back to the very bottom re-engages.
  function onScroll() {
    if (!scrollEl) return;
    const top = scrollEl.scrollTop;
    if (top === selfScrolledTo) {
      // Our own parking, echoed back as an event. Not a reader gesture.
      lastTop = top;
      return;
    }
    if (top < lastTop - 1) {
      follow = false;
    } else if (scrollEl.scrollHeight - top - scrollEl.clientHeight <= 4) {
      // Genuinely at the bottom again — a few pixels of slack for
      // fractional layout, not two lines of it.
      follow = true;
    }
    lastTop = top;
  }

  /** Ride the bottom, but only while the reader is still there. */
  function stickToBottom() {
    queueMicrotask(() => {
      if (!scrollEl || !follow) return;
      scrollEl.scrollTop = scrollEl.scrollHeight;
      // The browser clamps to scrollHeight - clientHeight; remember where
      // it actually landed.
      selfScrolledTo = scrollEl.scrollTop;
      lastTop = selfScrolledTo;
    });
  }

  $effect(() => {
    void messages.length;
    stickToBottom();
  });
  $effect(() => {
    void Object.values(app.streaming).join('|').length;
    void Object.values(app.reasoning).join('|').length;
    stickToBottom();
  });

  // Only the newest page of a thread is on the page. Rendering everything
  // the client holds — the newest 500 plus every message since — made a
  // long thread's typing fall behind on Linux while a new chat stayed
  // smooth (field report, 2026-09-25): the browser re-walks the message
  // list on every keystroke (measured 3.4 ms per keystroke with 500
  // messages against 0.7 ms with none, in Chromium; WebKitGTK is several
  // times slower). "Show earlier messages" adds a page at a time.
  const PAGE = 100;
  let shown = $state(PAGE);
  let windowThread: string | null | undefined;
  let windowLen = 0;
  $effect(() => {
    const thread = app.activeThreadId;
    const reveal = app.revealMessageId;
    const n = messages.length;
    untrack(() => {
      if (thread !== windowThread) {
        windowThread = thread;
        shown = PAGE;
      } else if (!follow && windowLen > 0 && n > windowLen && n - windowLen <= 10) {
        // Reading further up while new messages arrive: keep the same
        // first message rather than sliding the window. WebKit has no
        // scroll anchoring, so rows removed above the viewport would yank
        // away the text being read.
        shown += n - windowLen;
      }
      windowLen = n;
      // A search hit or reminder jumping into older history: widen the
      // window to include it before the jump looks the message up.
      if (reveal) {
        const i = messages.findIndex((m) => m.id === reveal);
        if (i >= 0 && n - i > shown) shown = n - i + 5;
      }
    });
  });
  const firstShown = $derived(Math.max(0, messages.length - shown));
  const visible = $derived(firstShown > 0 ? messages.slice(firstShown) : messages);

  async function showEarlier() {
    const el = scrollEl;
    const fromBottom = el ? el.scrollHeight - el.scrollTop : 0;
    shown += PAGE;
    await tick();
    if (el) {
      // Keep the message the reader was looking at where it was.
      el.scrollTop = el.scrollHeight - fromBottom;
      selfScrolledTo = el.scrollTop;
      lastTop = el.scrollTop;
    }
  }

  // `/newchat` → trailing question ('' if bare), or null if not the
  // command. Case-insensitive; `/newchatx` is treated as normal text.
  function parseNewchat(text: string): string | null {
    const m = /^\/newchat(?:\s+([\s\S]*))?$/i.exec(text.trim());
    return m ? (m[1] ?? '').trim() : null;
  }

  async function submit(e: Event) {
    e.preventDefault();
    const text = input.trim();
    if (!text && pendingAttachments.length === 0) return;
    // Asking a question is intent to watch the answer, wherever the reader
    // had scrolled to while reading the last one.
    follow = true;
    lastTop = scrollEl?.scrollTop ?? 0;
    recall.reset();
    // /newchat — open a fresh thread so a new question doesn't reuse the
    // current conversation's context (persistent memory is kept). Any
    // trailing question is asked in the new thread. Only honored when idle;
    // a /newchat typed mid-turn is queued as plain text instead of forking
    // the thread out from under the running answer.
    const fresh = parseNewchat(text);
    if (fresh !== null && !app.busy) {
      input = '';
      pendingAttachments = [];
      attachmentError = '';
      queueMicrotask(() => autoGrowTextarea(inputEl));
      await app.newThread();
      if (fresh) await app.send(fresh, []);
      return;
    }
    const atts = pendingAttachments;
    input = '';
    pendingAttachments = [];
    attachmentError = '';
    queueMicrotask(() => autoGrowTextarea(inputEl));
    // enqueue() sends right away when idle, or lines the message up to go
    // out as soon as the in-flight turn finishes.
    app.enqueue(text, atts);
  }
</script>

<svelte:window ondragover={onWindowDragOver} ondrop={onWindowDrop} />

<section class="flex flex-col h-full">
  <div
    bind:this={scrollEl}
    onscroll={onScroll}
    onwheel={(e) => { if (e.deltaY < 0) follow = false; }}
    class="flex-1 overflow-y-auto px-6 py-6 space-y-4"
  >
    {#if messages.length === 0 && streamingIds.length === 0 && threadErrors.length === 0}
      {@const isHost = app.config?.mode === 'host'}
      {@const peerCount = app.stats?.peers_connected ?? 0}
      <div class="h-full flex flex-col items-center justify-center text-center max-w-md mx-auto px-6 gap-3">
        <div class="text-5xl mb-1">🏠</div>
        {#if isHost}
          <p class="text-base font-semibold text-white/85">
            Your family's private AI is running on {THIS_COMPUTER}.
          </p>
          <p class="text-sm text-white/55 leading-relaxed">
            KinAI streams answers from your local model, remembers each
            family member's conversations independently, and never sends a
            byte to the cloud unless you turn on a vision endpoint.
          </p>
          <div class="text-xs text-white/40 space-y-1 mt-2">
            {#if peerCount === 0}
              <p>No family devices joined yet. Open
                <span class="text-white/60">Manage family</span> to create
                an invite.</p>
            {:else}
              <p>{peerCount} family {peerCount === 1 ? 'device' : 'devices'} joined.
                Their chats are private — you only see your own here.</p>
            {/if}
            <p class="pt-2">
              Press <code class="bg-white/5 px-1.5 py-0.5 rounded">{overlayHotkeyLabel}</code>
              anywhere to summon the overlay, or type below.
            </p>
          </div>
        {:else}
          <p class="text-base font-semibold text-white/85">
            Welcome to KinAI.
          </p>
          <p class="text-sm text-white/55 leading-relaxed">
            Ask anything — your conversations stay private to you. Other
            family members on the same host can't see them.
          </p>
          <p class="text-xs text-white/40 mt-2">
            Try: <code class="bg-white/5 px-1.5 py-0.5 rounded">show me a photo of the Eiffel Tower</code>
          </p>
        {/if}
      </div>
    {:else}
      {#if firstShown > 0}
        <div class="flex justify-center">
          <button
            type="button"
            class="text-xs text-white/55 hover:text-white/85 px-3 py-1 rounded-full border border-white/10 hover:border-white/25 transition-colors"
            onclick={showEarlier}
          >
            Show earlier messages · {firstShown} more
          </button>
        </div>
      {/if}
      {#each visible as m, i (m.id)}
        <MessageBubble
          message={m}
          metrics={app.metricsByMsgId[m.id] ?? m.metrics ?? null}
          canRegenerate={i === visible.length - 1 &&
            m.role === 'assistant' &&
            streamingIds.length === 0}
        />
      {/each}
      {#each streamingIds as id (id)}
        {#if app.toolActivity[id]?.length}
          <div class="flex flex-wrap gap-2 px-1">
            {#each app.toolActivity[id] as t}
              <ToolPill name={t.name} ok={t.ok} />
            {/each}
          </div>
        {/if}
        {#if app.reasoning[id]}
          <ThinkingPanel text={app.reasoning[id]} live={!app.streaming[id]} />
        {/if}
        <!-- Always render the assistant bubble during streaming so the DOM
             node is stable. Show dots inside until the first visible token,
             then the bubble fills in place without any swap-induced jitter. -->
        <div class="flex flex-col gap-1 items-start">
          <div
            class="max-w-[85%] rounded-2xl rounded-bl-md px-4 py-2.5 bg-white/5 border border-white/10 text-ink-50 kin-prose"
          >
            {#if app.streaming[id]}
              <!-- Wrapper is display:contents so it adds no box; the action
                   keeps already-decoded <img> elements alive across the
                   per-token re-render, which otherwise recreates them 20-40
                   times a second and makes a fresh picture strobe. -->
              <div style="display: contents" use:streamMarkdown={app.streaming[id]}></div>
              <span class="inline-block w-1.5 h-4 bg-current align-middle ml-0.5 animate-pulse-soft"></span>
            {:else}
              <!-- Before the first token, say what is actually happening.
                   The last tool's status line ("Reading the document…")
                   beats a bare "Thinking…" during a 30s research turn;
                   falls back to the default when no tool has run. -->
              <ThinkingDots size="md" label={lastToolNote(id) ?? (activeModel.slot === 'research' ? researchWaitLabel : undefined)} />
            {/if}
          </div>
          <div class="flex gap-2 text-xs text-white/40 px-1.5">
            <span>KinAI</span>
          </div>
        </div>
      {/each}
      {#each threadErrors as [id, err] (id)}
        <!-- A turn that failed without producing an answer. Ephemeral (not
             persisted, not part of the model's context) — cleared when the
             user sends the next message in this thread. -->
        <div class="flex flex-col gap-1 items-start">
          <div
            class="max-w-[85%] rounded-2xl rounded-bl-md px-4 py-2.5 bg-red-500/10
                   border border-red-400/25 text-red-100/90 text-sm whitespace-pre-wrap break-words"
          >
            {err.message}
          </div>
          <div class="flex gap-2 text-xs text-white/40 px-1.5">
            <span>KinAI · error — this answer wasn't saved</span>
          </div>
        </div>
      {/each}
      {#each app.queued as q (q.id)}
        <!-- Messages typed while the turn above is still running. They send
             automatically, in order, as each prior answer finishes. -->
        <div class="flex flex-col gap-1 items-end">
          <div
            class="max-w-[85%] rounded-2xl rounded-br-md px-4 py-2.5 bg-teal-500/10
                   border border-dashed border-teal-300/25 text-ink-50/80
                   flex items-start gap-2"
          >
            <div class="min-w-0">
              {#if q.content}
                <span class="whitespace-pre-wrap break-words">{q.content}</span>
              {/if}
              {#if q.attachments.length > 0}
                <div
                  class="flex items-center gap-1 text-xs text-teal-200/70 {q.content
                    ? 'mt-1'
                    : ''}"
                >
                  <Paperclip size={12} class="flex-shrink-0" />
                  <span
                    >{q.attachments.length}
                    {q.attachments.length === 1 ? 'attachment' : 'attachments'}</span
                  >
                </div>
              {/if}
            </div>
            <button
              type="button"
              class="shrink-0 mt-0.5 text-white/40 hover:text-white/80 transition-colors"
              onclick={() => app.removeQueued(q.id)}
              aria-label="Remove queued message"
              title="Remove from queue"
            >
              <X size={13} />
            </button>
          </div>
          <div class="text-xs text-teal-200/60 px-1.5">Queued · sends next</div>
        </div>
      {/each}
    {/if}
  </div>

  <form
    onsubmit={submit}
    ondragover={onDragOver}
    ondragleave={onDragLeave}
    ondrop={onDrop}
    class="relative border-t border-white/5 bg-ink-900/40 px-4 py-3 {dragging
      ? 'ring-2 ring-teal-400/60 ring-inset'
      : ''}"
  >
    {#if dragging}
      <div
        class="absolute inset-0 flex items-center justify-center pointer-events-none
               bg-teal-500/5 backdrop-blur-sm text-teal-200 text-sm font-medium z-10"
      >
        Drop a PDF or image to attach
      </div>
    {/if}
    <input
      type="file"
      bind:this={fileInputEl}
      class="hidden"
      accept="application/pdf,image/*"
      multiple
      onchange={(e) => {
        const files = (e.currentTarget as HTMLInputElement).files;
        if (files) void ingestFiles(files);
        (e.currentTarget as HTMLInputElement).value = '';
      }}
    />
    {#if pendingAttachments.length > 0}
      <div class="flex flex-wrap gap-2 mb-2 px-1">
        {#each pendingAttachments as att, i}
          <div
            class="flex items-center gap-2 bg-white/5 border border-white/10
                   rounded-lg pl-2 pr-1 py-1 text-xs text-white/80 max-w-[200px]"
          >
            {#if att.kind === 'image' && att.data_url}
              <button
                type="button"
                class="relative flex-shrink-0 rounded overflow-hidden cursor-zoom-in group/thumb"
                onclick={() => (previewIndex = pendingImages.indexOf(att))}
                title="Look at this picture larger"
                aria-label={`Look at ${att.name ?? 'the picture'} larger`}
              >
                <img src={att.data_url} alt="" class="w-9 h-9 object-cover" />
                <span
                  class="absolute inset-0 grid place-items-center bg-black/55 text-white
                         opacity-0 group-hover/thumb:opacity-100 transition-opacity"
                >
                  <ZoomIn size={14} />
                </span>
                <span
                  class="absolute right-0 bottom-0 w-3.5 h-3.5 grid place-items-center
                         rounded-tl bg-black/70 text-white group-hover/thumb:opacity-0"
                  aria-hidden="true"
                >
                  <ZoomIn size={9} />
                </span>
              </button>
            {:else}
              <FileText size={14} class="text-teal-300 flex-shrink-0" />
            {/if}
            <span class="truncate">{att.name ?? 'attachment'}</span>
            <button
              type="button"
              onclick={() => removeAttachment(i)}
              class="text-white/40 hover:text-red-300 flex-shrink-0 p-0.5"
              aria-label="Remove attachment"
            >
              <X size={12} />
            </button>
          </div>
        {/each}
      </div>
    {/if}
    {#if attachmentError}
      <div class="text-xs text-red-300 mb-2 px-1">{attachmentError}</div>
    {/if}
    {#if slashFiltered.length > 0}
      <div class="kin-glass rounded-xl mb-2 overflow-hidden text-sm">
        {#each slashFiltered as c, i}
          <button
            type="button"
            class="w-full text-left px-3 py-2 flex items-center justify-between gap-3 transition-colors {i === slashIndex ? 'bg-teal-500/15 text-white' : 'text-white/80 hover:bg-white/5'}"
            onclick={() => applySlash(c.cmd)}
            onmouseenter={() => (slashIndex = i)}
          >
            <span class="font-mono text-teal-300 flex-shrink-0">{c.cmd}</span>
            <span class="text-xs text-white/50 truncate">{c.desc}</span>
          </button>
        {/each}
        {#if slashFiltered[slashIndex]?.hint}
          <div class="px-3 py-1.5 text-[11px] text-teal-200/70 border-t border-white/5 font-mono">
            {slashFiltered[slashIndex].hint}
          </div>
        {/if}
        <div class="px-3 py-1.5 text-[10px] text-white/40 border-t border-white/5">
          <kbd class="bg-white/10 px-1 rounded">↑↓</kbd> navigate
          <kbd class="bg-white/10 px-1 rounded ml-1">Tab</kbd> accept
          <kbd class="bg-white/10 px-1 rounded ml-1">Esc</kbd> dismiss
        </div>
      </div>
    {/if}
    <!-- items-center, not items-end: with a single-row textarea the caret
         and placeholder sat against the bottom of the glass box while the
         padding above stayed empty. Centred, the input reads as the middle
         of the bar and only drifts upward once the textarea grows. -->
    <div class="kin-glass rounded-xl px-4 py-2.5 flex items-center gap-3">
      <button
        type="button"
        class="kin-btn !px-2"
        onclick={() => fileInputEl?.click()}
        aria-label="Attach file"
        title="Attach a PDF or image (you can also drag-drop or paste)"
      >
        <Paperclip size={14} />
      </button>
      <!-- Prompt label: which slot answers if you press Enter. Sits at the
           head of the input like a shell prompt, so it reads as part of
           the line you are typing rather than as another control. Amber
           when the host has probed that slot as unreachable — otherwise
           the label would name a slot that is NOT going to answer, since
           KinAI fails over. The model id is in the tooltip; the footer of
           each answer keeps carrying it as before. -->
      <div class="relative shrink-0" data-slot-menu>
        <button
          type="button"
          class="flex items-center gap-1 select-none font-mono text-[13px] leading-none
                 rounded-md px-1 -mx-1 py-1 hover:bg-white/5 transition-colors
                 {activeModel.alive ? 'text-teal-300/70' : 'text-amber-300/80'}"
          aria-haspopup="menu"
          aria-expanded={slotMenuOpen}
          onclick={(e) => {
            slotMenuOpen = !slotMenuOpen;
            if (slotMenuOpen) {
              refreshSlotHealth();
              const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
              slotMenuAlignRight = r.left + 288 > window.innerWidth - 8;
            }
          }}
          title={activeModel.slot === 'auto'
            ? 'Auto: KinAI picks the fast or the high model for each message. The badge under each answer shows which one answered. Click to switch.'
            : activeModel.alive
            ? `Answering with the ${slotName(activeModel.slot)} model${activeModel.model ? `: ${displayModelName(activeModel.model)}` : ''}. Click to switch.`
            : `The ${slotName(activeModel.slot)} model${activeModel.model ? ` (${displayModelName(activeModel.model)})` : ''} looks unreachable — KinAI will switch to an available one for this turn.`}
        >
          <span>{slotName(activeModel.slot)}:</span>
          <ChevronUp size={11} class="opacity-60 transition-transform {slotMenuOpen ? '' : 'rotate-180'}" />
        </button>

        <!-- Model picker. Opens UPWARD: the composer sits at the bottom of
             the window, so a downward menu would fall off-screen. New chat
             and Help frame the models; the models themselves are listed
             only when there is an actual choice to make. -->
        {#if slotMenuOpen}
          <div
            class="absolute bottom-full mb-2 z-50 w-72 max-w-[calc(100vw-1.5rem)]
                   {slotMenuAlignRight ? 'right-0' : 'left-0'}
                   rounded-xl border border-white/10
                   bg-ink-900 shadow-2xl py-1.5"
            role="menu"
          >
            <button
              type="button"
              role="menuitem"
              class="w-full text-left px-3 py-2 flex items-center gap-2.5 hover:bg-white/5 transition-colors"
              onclick={menuNewChat}
            >
              <SquarePen size={14} class="shrink-0 text-teal-300" aria-hidden="true" />
              <span class="flex-1 text-[13px] leading-5">New chat</span>
              <span class="font-mono text-[11.5px] text-white/45">/newchat</span>
            </button>
            <div class="my-1 border-t border-white/10" role="separator"></div>
            {#each slotChoices.length >= 2 ? slotChoices : [] as choice (choice.slug)}
              {@const active = choice.slug === activeModel.slot}
              {@const offline = choice.alive === false}
              <button
                type="button"
                role="menuitemradio"
                aria-checked={active}
                class="w-full text-left px-3 py-2 flex items-start gap-2.5 hover:bg-white/5
                       transition-colors {offline ? 'opacity-60' : ''}"
                onclick={() => pickSlot(choice.slug)}
              >
                <span class="text-[13px] leading-5 shrink-0" aria-hidden="true">
                  {SLOT_GLYPH[choice.slug] ?? '•'}
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-[13px] capitalize leading-5">{slotName(choice.slug)}</span>
                  <span class="block text-[11.5px] text-white/45 truncate">
                    {offline ? 'Offline — switches by itself' : choice.slug === 'research' ? researchBlurb : SLOT_BLURB[choice.slug]}{choice.model ? ` · ${displayModelName(choice.model)}` : ''}
                  </span>
                </span>
                {#if active}
                  <Check size={13} class="mt-0.5 shrink-0 text-teal-300" />
                {/if}
              </button>
            {/each}
            {#if slotChoices.length >= 2}
              <div class="my-1 border-t border-white/10" role="separator"></div>
            {/if}
            <button
              type="button"
              role="menuitem"
              class="w-full text-left px-3 py-2 flex items-center gap-2.5 hover:bg-white/5 transition-colors"
              onclick={menuHelp}
            >
              <CircleQuestionMark size={14} class="shrink-0 text-teal-300" aria-hidden="true" />
              <span class="flex-1 text-[13px] leading-5">Help — all commands</span>
              <span class="font-mono text-[11.5px] text-white/45">/help</span>
            </button>
          </div>
        {/if}
      </div>
      <textarea
        bind:this={inputEl}
        bind:value={input}
        rows="1"
        placeholder="Message KinAI…"
        class="kin-input resize-none overflow-y-auto leading-relaxed"
        style="max-height: 200px;"
        oninput={() => recall.touched()}
        onmousedown={() => recall.touched()}
        onpaste={onPaste}
        onkeydown={(e) => {
          // An untouched recalled prompt keeps the arrows, even when it is a
          // bare command that opens the menu below — otherwise ↓ would walk
          // the menu and the prompt being written could not be reached.
          if (recall.index !== null && recall.pristine) {
            const d = recallDirection(e.key, recall, e.currentTarget as HTMLTextAreaElement);
            if (d !== null && recallHistory(d, e.currentTarget as HTMLTextAreaElement)) {
              e.preventDefault();
              return;
            }
          }
          // Slash-command menu navigation takes precedence when it's open.
          if (slashFiltered.length > 0) {
            if (e.key === 'ArrowDown') {
              e.preventDefault();
              slashIndex = (slashIndex + 1) % slashFiltered.length;
              return;
            }
            if (e.key === 'ArrowUp') {
              e.preventDefault();
              slashIndex =
                (slashIndex - 1 + slashFiltered.length) % slashFiltered.length;
              return;
            }
            if (e.key === 'Tab' || (e.key === 'Enter' && !e.shiftKey)) {
              e.preventDefault();
              applySlash(slashFiltered[slashIndex].cmd);
              return;
            }
            if (e.key === 'Escape') {
              e.preventDefault();
              input = '';
              return;
            }
          }
          // ↑/↓ recall earlier prompts (shell style). The prompt being
          // written is the last position of the list, so ↓ always leads back
          // to it. ↑ walks the list only with the caret at the very start,
          // ↓ only at the very end — or right after a recall, before the
          // text was touched. See $lib/promptRecall.
          const el = e.currentTarget as HTMLTextAreaElement;
          const dir = recallDirection(e.key, recall, el);
          if (dir !== null && recallHistory(dir, el)) {
            e.preventDefault();
            return;
          }
          if (e.key.startsWith('Arrow') || e.key === 'Home' || e.key === 'End') recall.touched();
          if (e.key === 'Enter' && !e.shiftKey) submit(e);
        }}
      ></textarea>
      <SpellLayer el={inputEl} value={input} />
      <!-- Hidden twin the composer is measured on (see autoGrowTextarea).
           Fixed and off-screen so it can never add a scrollbar or move
           anything. -->
      <textarea
        bind:this={sizerEl}
        aria-hidden="true"
        tabindex="-1"
        readonly
        rows="1"
        class="kin-input resize-none leading-relaxed"
        style="position: fixed; top: -9999px; left: 0; height: 0; min-height: 0; overflow: hidden; visibility: hidden; pointer-events: none;"
      ></textarea>
      <MicButton
        compact
        ontranscript={(t) => {
          input = t;
          queueMicrotask(() => autoGrowTextarea(inputEl));
        }}
        onsend={(t) => {
          if (!t.trim() && pendingAttachments.length === 0) return;
          const atts = pendingAttachments;
          input = '';
          pendingAttachments = [];
          recall.reset();
          queueMicrotask(() => autoGrowTextarea(inputEl));
          // Queue behind an in-flight turn just like the typed path.
          app.enqueue(t, atts);
        }}
      />
      {#if app.busy}
        <button
          type="button"
          class="kin-btn"
          onclick={() => app.cancelCurrentTurn().catch(() => {})}
          aria-label="Stop generating"
          title="Stop this turn"
        >
          <Square size={14} />
        </button>
      {:else}
        <button
          type="submit"
          class="kin-btn-primary"
          disabled={!input.trim() && pendingAttachments.length === 0}
        >
          <Send size={14} />
          Send
        </button>
      {/if}
    </div>
  </form>
  {#if previewIndex !== null && pendingImages.length > 0}
    <ImagePreview
      images={pendingImages}
      index={previewIndex}
      onindex={(i) => (previewIndex = i)}
      onclose={() => {
        previewIndex = null;
        inputEl?.focus();
      }}
      onremove={(a) => {
        pendingAttachments = pendingAttachments.filter((x) => x !== a);
        if (pendingImages.length === 0) inputEl?.focus();
      }}
    />
  {/if}
</section>
