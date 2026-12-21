// DEV-ONLY Tauri IPC mock.
//
// When the frontend runs in a plain browser (`pnpm dev` + localhost:1420,
// no Tauri shell), `window.__TAURI_INTERNALS__` doesn't exist and every
// invoke() rejects — the UI is untestable outside the app. This module
// installs a minimal in-memory backend so the whole UI (most importantly
// the /setup wizard) can be driven end-to-end in a browser: config
// mutations persist for the session, test buttons return canned successes,
// and every invoke is recorded on `window.__mockCalls` so an automated
// walkthrough can assert what would have been persisted.
//
// Guarded by import.meta.env.DEV — Vite eliminates the whole module from
// production builds — and by the __TAURI_INTERNALS__ check, so it never
// interferes inside the real app shell.

/* eslint-disable @typescript-eslint/no-explicit-any */

/** The invite fixture, in localStorage so it survives the reload a
 *  scenario needs — same trick as `__mockReminders`. */
function readMockInvites(): any[] {
  try {
    return JSON.parse(localStorage.getItem('__mockInvites') ?? '[]');
  } catch {
    return [];
  }
}

function writeMockInvites(rows: any[]) {
  try {
    localStorage.setItem('__mockInvites', JSON.stringify(rows));
  } catch {
    /* private window, blocked storage — the page still renders */
  }
}

function defaultConfig() {
  return {
    mode: 'unconfigured',
    theme: 'dark',
    setup_completed: false,
    llm: {
      provider: 'ollama', base_url: 'http://localhost:11434', model: '',
      context_window: 8192, api_key: null, temperature: 0.7, max_tokens: 0,
      system_addendum: '', enabled: true, image_recognition: 'auto',
    },
    llm_deep: {
      provider: 'llamacpp', base_url: '', model: '', context_window: 32768,
      api_key: null, temperature: 0.7, max_tokens: 0, system_addendum: '', enabled: false, image_recognition: 'auto',
    },
    llm_balanced: {
      provider: 'llamacpp', base_url: '', model: '', context_window: 32768,
      api_key: null, temperature: 0.7, max_tokens: 0, system_addendum: '', enabled: false, image_recognition: 'auto',
    },
    llm_online: {
      // Mirrors the Rust default_empty(): provider "ollama", 8192. The
      // Settings page must NOT hydrate these into the Online card — the
      // card's own openai-compat defaults win until a base URL is saved.
      provider: 'ollama', base_url: '', model: '', context_window: 8192,
      api_key: null, temperature: 0.7, max_tokens: 0, system_addendum: '', enabled: false, image_recognition: 'auto',
    },
    llm_research: {
      provider: 'ollama', base_url: '', model: '', context_window: 8192,
      api_key: null, temperature: 0.7, max_tokens: 0, system_addendum: '', enabled: false, image_recognition: 'auto',
    },
    research: { expected_minutes: 5, stop_after_minutes: 15 },
    llm_factcheck: {
      provider: 'openai-compat', base_url: '', model: '', context_window: 65536,
      api_key: null, temperature: 0.2, max_tokens: 0, system_addendum: '', enabled: false, image_recognition: 'auto',
    },
    host: { bind_addr: '0.0.0.0', port: 4847, family_name: 'Our Family', mdns_enabled: true, rate_limit_rpm: 60 },
    client: { host_url: null, host_token: null, host_label: null as string | null, display_name: 'You', pinned_hosts: [] },
    overlay: { hotkey: 'CmdOrCtrl+Space', always_on_top: true, font_size: 14, auto_close_on_blur: true },
    tools: { web_search: true, x_search: true, calculator: true, datetime: true, image_search: true, search_engine: 'duckduckgo', search_api_key: null, searxng_url: 'http://127.0.0.1:8888', search_fallback_searxng: true, transcript_url: '' },
    vision: {
      enabled: false,
      primary: { label: '', base_url: '', model: '', api_key: null },
      failover: { label: '', base_url: '', model: '', api_key: null },
    },
    comfyui: { base_url: '', default_model: 'zimage' },
    telegram: { bot_token: '', bot_username: '' },
    tts: { enabled: true, voice_en: 'Zoe (Premium)', voice_de: 'Anna (Premium)', auto_speak: false },
    stt: { enabled: false, model: 'small-q5_1' },
    startup: { autostart_minimized: true },
    last_seen_changelog_version: '0.0.0',
  };
}

if (import.meta.env.DEV && typeof window !== 'undefined' && !('__TAURI_INTERNALS__' in window)) {
  const w = window as any;
  const cfg = defaultConfig();
  const stats: any = { model_loaded: null, peers_connected: 0, host_url: null, last_first_token_ms: null, client_connected: false, client_error: null, host_info: null };
  // Scenario preset: a test can set `window.__mockPreset` from an
  // init script (before the bundle runs) to shape the mock — e.g.
  // simulate a CLIENT install (config.mode 'client' + stats.host_info
  // with host_slots) for slash-menu tests. Shallow merge on purpose:
  // presets replace whole top-level sections.
  if (w.__mockPreset?.config) Object.assign(cfg, w.__mockPreset.config);
  if (w.__mockPreset?.stats) Object.assign(stats, w.__mockPreset.stats);
  // URL scenarios for manual/browser-pane testing, where nothing can run
  // before the bundle: `?mock=client-slots` simulates a CLIENT install
  // connected to a host that serves all three model slots. The local LLM
  // config stays empty on purpose — proving client UI (e.g. the slash
  // menu) reads the host-advertised slot list, not local settings.
  const scenario = new URLSearchParams(location.search).get('mock');
  // `client-slots-old-host` is the same family device on a host older
  // than 0.2.162: it knows nothing of `/auto`, so the device must not
  // offer it (the host would hand the word to the model as text).
  if (scenario === 'client-slots' || scenario === 'client-slots-old-host') {
    cfg.mode = 'client';
    cfg.setup_completed = true;
    // With a label the sidebar shows its connection block, so the
    // "refused by the host" message can be driven from the console:
    // __mockEmit('kinai://client-status', { connected: false, error: '…' })
    cfg.client.host_label = 'This PC';
    stats.client_connected = true;
    stats.host_info = {
      family_name: 'Mock Family',
      host_version: scenario === 'client-slots' ? 'dev-mock' : '0.2.161',
      host_model: 'mock-fast-20b',
      host_search_engine: 'exa',
      host_vision: 'off',
      host_telegram_bot: '',
      host_slots: [
        { slug: 'fast', model: 'mock-fast-20b', alive: true },
        { slug: 'balanced', model: 'mock-balanced-33b', alive: true },
        // One offline slot so the client menu's "offline" marker is
        // visible in this scenario.
        { slug: 'deep', model: 'mock-deep-35b', alive: false },
        // A host-advertised ONLINE slot — the client picker must list it
        // (clients have no local LLM config; the wire is their only
        // source of truth).
        { slug: 'online', model: 'deepseek-v4-flash', alive: true },
        // A 0.2.170+ host also advertises research; an older host does not.
        ...(scenario === 'client-slots' ? [{ slug: 'research', model: 'mock-research', alive: true }] : []),
      ],
      host_fact_check: true,
      host_reports: true,
      host_thread_ops: true,
      host_auto: scenario === 'client-slots',
    };
  } else if (scenario === 'client-reminders' || scenario === 'client-reminders-old-host') {
    // A CLIENT whose host keeps reminders. With `client-reminders` the
    // host can also change an existing reminder's alarm (0.2.161+); with
    // `client-reminders-old-host` it cannot, and the alarm switch must be
    // absent rather than a control that can only fail. The alarm list is
    // there in both: reading alarms needs nothing new from the host.
    cfg.mode = 'client';
    cfg.setup_completed = true;
    stats.client_connected = true;
    stats.host_info = {
      family_name: 'Mock Family',
      host_version: scenario === 'client-reminders' ? 'dev-mock' : '0.2.160',
      host_model: 'mock-fast-20b',
      host_search_engine: 'exa',
      host_vision: 'off',
      host_telegram_bot: '',
      host_slots: [{ slug: 'fast', model: 'mock-fast-20b', alive: true }],
      host_fact_check: false,
      host_reports: true,
      host_thread_ops: true,
      host_reminders: true,
      host_alarm_edit: scenario === 'client-reminders',
    };
  } else if (scenario === 'client-old-host') {
    // A client connected to a host that predates a capability (here:
    // reports). Everything version-gated must degrade to hidden, never
    // to a button that hangs until it times out.
    cfg.mode = 'client';
    cfg.setup_completed = true;
    stats.client_connected = true;
    stats.host_info = {
      family_name: 'Old Host',
      host_version: '0.2.84',
      host_model: 'mock-fast-20b',
      host_search_engine: 'exa',
      host_vision: 'off',
      host_telegram_bot: '',
      host_slots: [{ slug: 'fast', model: 'mock-fast-20b', alive: true }],
      host_fact_check: false,
      // host_reports deliberately absent — an older host never sends it.
    };
  } else if (scenario === 'host-online-slot') {
    // The ONLINE slot configured alongside the local ones: the picker
    // must list it as a fourth choice. Its absence in every other
    // scenario is the other half of the test — an unconfigured online
    // model must not appear anywhere.
    cfg.mode = 'host';
    cfg.setup_completed = true;
    cfg.llm.model = 'local-fast-8b';
    Object.assign(cfg.llm_deep, { base_url: 'http://192.168.1.50:8081', model: 'local-deep-35b', enabled: true });
    Object.assign(cfg.llm_online, {
      provider: 'openai-compat',
      base_url: 'https://api.deepseek.com', model: 'deepseek-v4-flash', api_key: 'sk-mock', enabled: true,
    });
    w.__mockSlotHealth = { fast: true, deep: true, online: true };
  } else if (
    scenario === 'host-one-slot' ||
    scenario === 'host-three-slots' ||
    scenario === 'host-auto' ||
    scenario === 'host-research' ||
    scenario === 'long-thread'
  ) {
    // Host-mode scenarios for the slash menu's local-config path:
    // one active slot → no model switches (≥2 gate); three → all shown
    // (with `balanced` marked offline via the mocked slot_health).
    cfg.mode = 'host';
    cfg.setup_completed = true;
    // A llama.cpp id in its ugliest real-world form — a filesystem
    // path from another machine — so the display-name handling stays
    // visible in the mock (the owner's real fast slot looks exactly like
    // this).
    cfg.llm.model = '/home/olares/models/local-fast-8b-Q4_K_M.gguf';
    // `host-auto` is `host-three-slots` with every model reachable and a
    // conversation that is on auto: its canned answer was given by the
    // high model, picked by the host (metrics.auto).
    if (scenario === 'host-three-slots' || scenario === 'host-auto' || scenario === 'host-research') {
      Object.assign(cfg.llm_balanced, { base_url: 'http://192.168.1.50:8084', model: 'local-balanced-33b', enabled: true });
      Object.assign(cfg.llm_deep, { base_url: 'http://192.168.1.50:8081', model: 'local-deep-35b', enabled: true });
      w.__mockSlotHealth = { fast: true, balanced: scenario !== 'host-three-slots', deep: true, research: true };
      // `host-research`: the research model set up too (0.2.170).
      if (scenario === 'host-research') {
        Object.assign(cfg.llm_research, {
          provider: 'openai-compat', base_url: 'http://192.168.1.50:8084', model: 'local-research', enabled: true,
        });
      }
      // Credentials present -> the per-message "fact check" button shows.
      Object.assign(cfg.llm_factcheck, {
        base_url: 'https://api.deepseek.com', model: 'deepseek-chat', api_key: 'sk-mock', enabled: true,
      });
    }
  }
  // Both scenarios get one canned Q/A so message-level UI (fact-check
  // button, panel) is exercisable in a plain browser. `?mock=long-thread`
  // instead loads 500 messages — the size a client really holds for a
  // long-running family thread (the thread load returns the newest 500) —
  // so typing and scrolling can be measured against a realistic page.
  const cannedMessages = scenario === 'long-thread'
    ? longThreadMessages(500)
    : scenario
    ? [
        {
          id: 'mock-msg-user-1', thread_id: 'mock-thread-1', role: 'user', sender: 'You',
          content: 'When did the Eiffel Tower open?', attachments: [],
          created_at: new Date(Date.now() - 60000).toISOString(), summarized_into: null,
        },
        {
          id: 'mock-msg-assistant-1', thread_id: 'mock-thread-1', role: 'assistant', sender: 'KinAI',
          content: 'The Eiffel Tower opened in 1887 and is 330 m tall.', attachments: [],
          created_at: new Date(Date.now() - 55000).toISOString(), summarized_into: null,
          metrics:
            scenario === 'host-auto'
              ? { first_token_ms: 400, total_ms: 2300, output_tokens: 18, tps: 12, model: 'local-balanced-33b', slot: 'balanced', auto: true }
              : { first_token_ms: 300, total_ms: 1800, output_tokens: 18, tps: 12, model: 'local-fast-8b', slot: 'fast' },
        },
      ]
    : [];
  const madeThreads: any[] = [];
  const calls: { cmd: string; args: any }[] = [];
  w.__mockCalls = calls;
  w.__mockConfig = cfg;
  w.__mockStats = stats;

  // Presettable "What's new" payload — lets a test/screenshot script
  // drive the real ChangelogModal with real release notes via
  // `__mockPreset.changelog` (same init-script mechanism as above).
  let changelogPayload: any = { version: 'dev', markdown: null, should_show: false };
  if (w.__mockPreset?.changelog) changelogPayload = w.__mockPreset.changelog;

  // `?transcripts=installed|unsupported` does the same from the URL, for
  // the browser pane where no init script can run first.
  const transcriptsUrl = new URLSearchParams(location.search).get('transcripts');
  let transcriptsState: { supported: boolean; installed: boolean; version: string | null } = {
    supported: transcriptsUrl !== 'unsupported',
    installed: transcriptsUrl === 'installed',
    version: transcriptsUrl === 'installed' ? '2026.08.19' : null,
    ...(w.__mockPreset?.transcripts ?? {}),
  };

  // Two invented facts for Settings → Memory.
  const mockFacts = () =>
    [
      ['favorite_tea', 'peppermint', 'tool'],
      ['walks_the_dog', 'every morning before breakfast', 'extractor'],
    ].map(([key, value, source], i) => ({
      id: 'fact-' + key,
      peer_id: 'host',
      key,
      value,
      source,
      source_msg_id: null,
      created_at: new Date(Date.UTC(2031, 0, 5 + i)).toISOString(),
      updated_at: new Date(Date.UTC(2031, 0, 5 + i)).toISOString(),
    }));

  const handlers: Record<string, (args: any) => any> = {
    get_config: () => cfg,
    runtime_stats: () => stats,
    // Host-mode slot liveness; override via __mockPreset.slotHealth or a
    // URL scenario to test the menu's offline markers.
    slot_health: () => w.__mockSlotHealth ?? {},
    // Counted so a test can see that keys and clicks are reported — and
    // that they are throttled.
    // A tiny stand-in for the computer's spell checker, so the underlines
    // and the popup can be tried in a plain browser.
    spell_check: (a) => {
      const out: { start: number; len: number; word: string }[] = [];
      const re = /[\p{L}']+/gu;
      let m: RegExpExecArray | null;
      while ((m = re.exec(String(a?.text ?? '')))) {
        if (MOCK_SPELLING[m[0].toLowerCase()] !== undefined) {
          out.push({ start: m.index, len: m[0].length, word: m[0] });
        }
      }
      return out;
    },
    spell_suggest: (a) =>
      MOCK_SPELLING[String(a?.text ?? '').substr(a?.start ?? 0, a?.len ?? 0).toLowerCase()] ?? [],
    note_activity: () => {
      w.__mockActivityNotes = (w.__mockActivityNotes ?? 0) + 1;
      return null;
    },
    // Reports: an in-memory list so the button, the badge and the
    // host page can all be exercised in a plain browser.
    report_answer: (a) => {
      if (w.__mockReportFail) throw new Error(w.__mockReportFail);
      w.__mockReports = [
        {
          id: 'rep-' + (w.__mockReports?.length ?? 0),
          peer_id: cfg.mode === 'host' ? 'host' : 'peer-1',
          reporter: cfg.mode === 'host' ? 'You' : 'Mom',
          message_id: a.messageId,
          question: a.question,
          answer: a.answer,
          model: a.model ?? '',
          slot: a.slot ?? '',
          created_at: new Date().toISOString(),
          reviewed_at: null,
        },
        ...(w.__mockReports ?? []),
      ];
      return 'Thanks — the host can see this answer now.';
    },
    list_reports: () => w.__mockReports ?? [],
    // Reminders: an unhandled command would return null and the Calendar
    // page's `.filter` would throw — keep the browser-only flow alive.
    // Drive the Calendar and the due-reminder popup without a host.
    // `localStorage.__mockReminders` is read too, so a fixture survives
    // the reload a scenario needs to get past setup.
    list_reminders: () => {
      if (w.__mockReminders) return w.__mockReminders;
      try {
        return JSON.parse(localStorage.getItem('__mockReminders') ?? '[]');
      } catch {
        return [];
      }
    },
    // Done, Stop and Delete act on the fixture, the way the host does, so
    // the Calendar's buttons can be followed in a plain browser. (Snooze
    // only records the call.)
    reminder_action: (a) => {
      let rows = w.__mockReminders;
      if (!rows) {
        try {
          rows = JSON.parse(localStorage.getItem('__mockReminders') ?? '[]');
        } catch {
          rows = [];
        }
      }
      const row = (rows ?? []).find((r: { id: string }) => r.id === a?.id);
      (w.__mockReminderActions ??= []).push({ id: a?.id, action: a?.action });
      if (!row) return null;
      if (a?.action === 'delete') {
        w.__mockReminders = rows.filter((r: { id: string }) => r.id !== a.id);
        return null;
      }
      if (row.status === 'done' || row.status === 'cancelled') throw 'That reminder is already done.';
      if (a?.action === 'ack' && !row.repeat) row.status = 'done';
      if (a?.action === 'stop') row.status = 'cancelled';
      w.__mockReminders = rows;
      return { ...row };
    },
    // The alarm switch: change the fixture row and hand it back, the way
    // the host does. A finished reminder is refused, as on the host.
    set_reminder_alarm: (a) => {
      let rows = w.__mockReminders;
      if (!rows) {
        try {
          rows = JSON.parse(localStorage.getItem('__mockReminders') ?? '[]');
        } catch {
          rows = [];
        }
      }
      const row = (rows ?? []).find((r: { id: string }) => r.id === a?.id);
      if (!row || row.status === 'done' || row.status === 'cancelled') {
        throw 'That reminder is already done, so its alarm cannot be changed.';
      }
      row.alarm = a?.alarm ?? '';
      w.__mockReminders = rows;
      (w.__mockAlarmEdits ??= []).push({ id: a?.id, alarm: row.alarm });
      return { ...row };
    },
    // The alarm windows are native; in a browser the wish is only recorded
    // so a test can read what the screens would be showing.
    set_alarm: (a) => {
      w.__mockAlarm = { frame: !!a?.frame, sound: !!a?.sound };
      (w.__mockAlarmCalls ??= []).push(w.__mockAlarm);
      return null;
    },
    // Memory: an unhandled command would return null, Settings → Memory
    // would read `.length` of it and land on the error page. An in-memory
    // list keeps the page and its add / edit / delete buttons usable.
    list_user_facts: () => (w.__mockFacts ??= mockFacts()),
    save_user_fact: (a) => {
      const now = new Date().toISOString();
      const key = String(a.args.key).trim().toLowerCase().replace(/[\s-]+/g, '_');
      const facts: any[] = (w.__mockFacts ??= mockFacts());
      const old = facts.find((f) => f.key === key);
      const fact = old
        ? { ...old, value: a.args.value, source: 'manual', updated_at: now }
        : {
            id: 'fact-' + key,
            peer_id: 'host',
            key,
            value: a.args.value,
            source: 'manual',
            source_msg_id: null,
            created_at: now,
            updated_at: now,
          };
      w.__mockFacts = [...facts.filter((f) => f.key !== key), fact];
      return fact;
    },
    delete_user_fact: (a) => {
      w.__mockFacts = (w.__mockFacts ?? mockFacts()).filter((f: any) => f.id !== a.id);
      return null;
    },
    clear_user_facts: () => {
      const n = (w.__mockFacts ?? mockFacts()).length;
      w.__mockFacts = [];
      return n;
    },
    open_report_count: () => (w.__mockReports ?? []).filter((r: any) => !r.reviewed_at).length,
    set_report_reviewed: (a) => {
      w.__mockReports = (w.__mockReports ?? []).map((r: any) =>
        r.id === a.id ? { ...r, reviewed_at: a.reviewed ? new Date().toISOString() : null } : r
      );
      return null;
    },
    delete_reviewed_reports: () => {
      const before = (w.__mockReports ?? []).length;
      w.__mockReports = (w.__mockReports ?? []).filter((r: any) => !r.reviewed_at);
      return before - w.__mockReports.length;
    },
    delete_report: (a) => {
      w.__mockReports = (w.__mockReports ?? []).filter((r: any) => r.id !== a.id);
      return null;
    },
    // Set `window.__mockSendFail = "message"` to make the next send
    // reject — exercises the inline turn-error bubble path.
    send_message: () => {
      if (w.__mockSendFail) throw new Error(w.__mockSendFail);
      return null;
    },
    kinai_version: () => ({ version: 'dev-mock', build_time: 0, git_commit: 'mock', target: 'browser', repository: '' }),
    get_changelog_payload: () => changelogPayload,
    tts_supported: () => true,
    // `localStorage.__mockVoices` (a JSON array of {name, lang}) replaces the
    // list, so a test can feed the page exactly what `say -v ?` printed —
    // including the duplicate names macOS 27 lists.
    list_tts_voices: () => {
      try {
        const raw = localStorage.getItem('__mockVoices');
        if (raw) return JSON.parse(raw);
      } catch {
        /* blocked storage — fall through to the default list */
      }
      return [
        { name: 'Zoe (Premium)', lang: 'en_US' }, { name: 'Samantha', lang: 'en_US' },
        { name: 'Anna (Premium)', lang: 'de_DE' }, { name: 'Markus', lang: 'de_DE' },
      ];
    },
    stt_status: () => ({ enabled: cfg.stt.enabled, model: cfg.stt.model, ready: cfg.stt.enabled, models: [
      { id: 'small-q5_1', label: 'Standard (good accuracy, fast)', size_mb: 190, downloaded: false },
      { id: 'medium-q5_0', label: 'High accuracy (bigger, slower)', size_mb: 574, downloaded: false },
    ] }),
    download_stt_model: () => { cfg.stt.enabled = true; return null; },
    // Built-in video transcripts. `__mockPreset.transcripts` can start them
    // installed or unsupported; `__mockTranscriptsFail` makes the install
    // throw that message, as a checksum mismatch or a refused sandbox would.
    transcripts_status: () => ({ ...transcriptsState }),
    transcripts_install: async () => {
      await new Promise((r) => setTimeout(r, 1200));
      if (w.__mockTranscriptsFail) throw new Error(w.__mockTranscriptsFail);
      transcriptsState = { ...transcriptsState, installed: true, version: '2026.08.19' };
      return { ...transcriptsState };
    },
    transcripts_remove: () => {
      transcriptsState = { ...transcriptsState, installed: false, version: null };
      return { ...transcriptsState };
    },
    set_stt_config: (a) => { Object.assign(cfg.stt, a.stt); return cfg; },
    set_tts_config: (a) => { Object.assign(cfg.tts, a.tts); return cfg; },
    detect_backends: () => [
      { provider: 'ollama', base_url: 'http://localhost:11434', label: 'Ollama (this computer)', models: ['llama3.1:8b', 'qwen2.5:14b'] },
    ],
    scan_local_network: () => [
      { provider: 'ollama', base_url: 'http://localhost:11434', label: 'Ollama (this computer)', models: ['llama3.1:8b', 'qwen2.5:14b'] },
      { provider: 'lmstudio', base_url: 'http://192.168.1.50:1234', label: 'LM Studio (192.168.1.50)', models: ['qwen2.5-14b-instruct'] },
    ],
    query_model_caps: () => ({ context_length: 32768 }),
    test_llm_endpoint: () => ({ ok: true, latency_ms: 850, reply: 'Hello! I’m ready to help your family.', error: null }),
    // Serves a model list that does NOT contain the host-three-slots
    // fast id (a path), so the Settings mismatch warning is visible in
    // the mock — and latency_ms because the real command returns it.
    test_llm_connection: () => ({ ok: true, models: ['llama3.1:8b', 'qwen2.5:14b'], error: null, latency_ms: 12 }),
    test_vision_endpoint: () => ({ ok: true, latency_ms: 1200, reply: 'Red', error: null }),
    test_comfy_endpoint: () => ({ ok: true, error: null }),
    test_telegram_token: () => ({ ok: true, bot_username: 'mock_family_bot', error: null }),
    set_telegram_token: (a) => { cfg.telegram.bot_token = a.args.bot_token; cfg.telegram.bot_username = 'mock_family_bot'; return cfg; },
    set_llm_settings: (a) => { Object.assign(cfg.llm, a.llm); return cfg; },
    set_llm_deep_settings: (a) => { Object.assign(cfg.llm_deep, a.llm); return cfg; },
    set_llm_balanced_settings: (a) => { Object.assign(cfg.llm_balanced, a.llm); return cfg; },
    set_llm_online_settings: (a) => { Object.assign(cfg.llm_online, a.llm); return cfg; },
    set_llm_research_settings: (a) => {
      Object.assign(cfg.llm_research, a.llm);
      if (a.research) Object.assign(cfg.research, a.research);
      return cfg;
    },
    test_searxng: async (a: any) => {
      await new Promise((r) => setTimeout(r, 400));
      if (!/^https?:\/\//.test(a?.args?.url ?? ''))
        return { ok: false, latency_ms: 3, message: 'The address needs a scheme — try http://…', sample: '', engines: [] };
      return { ok: true, latency_ms: 812, message: 'Connected — 10 results in 812 ms.',
               sample: 'Technical specifications | Olares Docs', engines: ['brave', 'duckduckgo'] };
    },
    set_llm_factcheck_settings: (a) => { Object.assign(cfg.llm_factcheck, a.llm); return cfg; },
    // Canned fact-check report after a short delay; set
    // `window.__mockFactCheckFail = "reason"` to exercise the error path.
    fact_check_message: async () => {
      await new Promise((r) => setTimeout(r, 1200));
      if (w.__mockFactCheckFail) throw new Error(w.__mockFactCheckFail);
      // The second bullet deliberately carries TWO "~" approximations in
      // one line: GFM used to pair them into a strikethrough and eat the
      // numbers between them (0.2.87 field report). Keep them here so the
      // regression shows up on sight in this scenario.
      return [
        '⚠️ Partly accurate — one date is off.',
        '',
        '- "The Eiffel Tower opened in 1887" — construction STARTED 1887; it opened **31 March 1889**. (Source: web_search — britannica.com)',
        '- "is 330 m tall" — right: ~330 m to the tip, ~300 m to the roof. (Source: web_search — toureiffel.paris)',
      ].join('\n');
    },
    set_vision_settings: (a) => { Object.assign(cfg.vision, a.vision); return cfg; },
    set_comfy_config: (a) => { Object.assign(cfg.comfyui, a.comfyui); return cfg; },
    set_overlay_settings: (a) => { Object.assign(cfg.overlay, a.overlay); return cfg; },
    set_theme: (a) => { cfg.theme = a.theme; return cfg; },
    set_startup_settings: (a) => { Object.assign(cfg.startup, a.startup); return cfg; },
    set_mode: (a) => {
      cfg.mode = a.args.mode;
      if (a.args.host) Object.assign(cfg.host, a.args.host);
      if (a.args.client) Object.assign(cfg.client, a.args.client);
      if (a.args.tools) Object.assign(cfg.tools, a.args.tools);
      if (a.args.overlay) Object.assign(cfg.overlay, a.args.overlay);
      return cfg;
    },
    start_host: () => null,
    mark_setup_completed: () => { cfg.setup_completed = true; return cfg; },
    // Like the host: the invite is stored (so it shows up in the list) and
    // its join link carries a token. Every value is invented.
    generate_invite: (a: any) => {
      const rows = readMockInvites();
      const n = rows.length + 1;
      const code = `k7m${String(n).padStart(3, '0')}`;
      const jwt = `eyJ.MOCK-INVITE-${n}-NOT-A-REAL-TOKEN.eyJ`;
      const days = a?.args?.ttl_days ?? 30;
      const row = {
        id: `inv-${n}-${Date.now()}`,
        short_code: code,
        jwt,
        host_url: 'ws://192.0.2.10:4847/kin',
        label: a?.args?.label ?? 'Family device',
        join_url: `kinai://join?host=192.0.2.10:4847&code=${code}&token=${jwt}`,
        qr_payload: `kinai://join?host=192.0.2.10:4847&code=${code}&token=${jwt}`,
        created_at: new Date().toISOString(),
        expires_at: new Date(Date.now() + (days === 0 ? 36500 : days) * 864e5).toISOString(),
        revoked: false,
        scope: 'family',
      };
      rows.unshift(row);
      writeMockInvites(rows);
      return row;
    },
    list_threads: () => [
      ...madeThreads,
      ...(scenario
        ? [{ id: 'mock-thread-1', title: 'Eiffel Tower', created_at: new Date().toISOString(), updated_at: new Date().toISOString(), peer_id: 'host' }]
        : []),
    ],
    // A conversation of its own, so that "New chat" can be exercised: it
    // used to return the canned thread's id again, and the sidebar's
    // keyed list threw on the duplicate.
    create_thread: (a: any) => {
      const t = {
        id: `mock-thread-new-${madeThreads.length + 1}`, title: a?.title ?? 'New conversation',
        created_at: new Date().toISOString(), updated_at: new Date().toISOString(), peer_id: 'host',
      };
      madeThreads.unshift(t);
      return t;
    },
    load_messages: (a: any) =>
      String(a?.threadId ?? a?.thread_id ?? a?.id ?? 'mock-thread-1').startsWith('mock-thread-new-') ? [] : cannedMessages,
    // Long-thread scenario: one hit on an OLD message, far outside the
    // rendered page, so the jump has to widen the window to land on it.
    search_messages: () =>
      scenario === 'long-thread'
        ? [{ thread_id: 'mock-thread-1', thread_title: 'Eiffel Tower', message_id: 'mock-long-10',
             snippet: 'Question 5: how would you plan a [weekend] trip…', created_at: cannedMessages[10]?.created_at ?? '' }]
        : [],
    load_thread: () => cannedMessages,
    // Own-prompt delete (0.2.139): drop the prompt and the rows up to the
    // next prompt, like the host does, so the reload shows the pair gone.
    delete_message: (a: any) => {
      const id = a?.messageId ?? a?.message_id;
      const i = cannedMessages.findIndex((m: any) => m.id === id);
      if (i < 0 || cannedMessages[i].role !== 'user') throw new Error("That message isn't yours to delete.");
      let end = i + 1;
      while (end < cannedMessages.length && cannedMessages[end].role !== 'user') end++;
      cannedMessages.splice(i, end - i);
      return end - i;
    },
    thread_active_slot: () => null,
    // Invites: served from `localStorage.__mockInvites` so the page can be
    // driven in a browser (rename, revoke, the active-only filter) with no
    // host. Same shape as the Rust `Invite`. Seed it from the console or a
    // test; an empty store keeps the old "no invites yet" state.
    list_invites: () => readMockInvites(),
    rename_invite: (a: any) => {
      const rows = readMockInvites();
      const row = rows.find((r: any) => r.id === a.inviteId);
      // Mirrors the host: the label is gated, and a revoked or missing
      // row is one refusal rather than a silent success.
      if (!row || row.revoked) throw new Error('that invite is gone or has been revoked — refresh the page');
      const label = String(a.label ?? '').trim();
      if (!label) throw new Error('give the device a name so you can tell it apart later');
      if ([...label].length > 60) throw new Error('that name is too long (max 60 characters)');
      row.label = label;
      writeMockInvites(rows);
      return null;
    },
    revoke_invite: (a: any) => {
      const rows = readMockInvites();
      const row = rows.find((r: any) => r.id === a.inviteId);
      if (row) row.revoked = true;
      writeMockInvites(rows);
      return null;
    },
    // Like the host: the key is stored in the same table as invites (so
    // it shows up in the list) with scope "automation", and its join link
    // and QR payload carry the token itself. Every value is invented.
    create_api_key: (a: any) => {
      const rows = readMockInvites();
      const n = rows.length + 1;
      const jwt = `eyJ.MOCK-API-KEY-${n}-NOT-A-REAL-TOKEN.eyJ`;
      const row = {
        id: `key-${n}-${Date.now()}`,
        short_code: `qqq${String(n).padStart(3, '0')}`,
        jwt,
        host_url: 'ws://192.0.2.10:4847/kin',
        label: a?.args?.label ?? 'Automation',
        join_url: `kinai://join?host=192.0.2.10:4847&code=qqq${n}&token=${jwt}`,
        qr_payload: `kinai://join?host=192.0.2.10:4847&code=qqq${n}&token=${jwt}`,
        created_at: new Date().toISOString(),
        expires_at: new Date(Date.now() + 36500 * 86_400_000).toISOString(),
        revoked: false,
        scope: 'automation',
      };
      rows.unshift(row);
      writeMockInvites(rows);
      return row;
    },
    // Like the host, API keys come back in this list too (same table),
    // with no join link: a key's token is the key itself (0.2.165).
    list_peers: () => [
      ...((globalThis as any).__mockPeers ?? [
        {
          invite_id: 'aaa111',
          display_name: 'Kitchen iPad',
          label: 'Kitchen iPad',
          state: 'connected',
          first_seen: new Date(Date.now() - 86_400_000).toISOString(),
          last_seen: new Date().toISOString(),
          // The ~100-year sentinel the host writes for "never expires".
          expires_at: new Date(Date.now() + 36_500 * 86_400_000).toISOString(),
          join_url: 'kinai://join?host=mock&code=aaa111&token=mock',
          scope: 'family',
        },
        {
          invite_id: 'bbb222',
          display_name: 'Study laptop',
          label: 'Study laptop',
          state: 'paused',
          first_seen: new Date(Date.now() - 5 * 86_400_000).toISOString(),
          last_seen: new Date(Date.now() - 3_600_000).toISOString(),
          expires_at: new Date(Date.now() + 20 * 86_400_000).toISOString(),
          join_url: 'kinai://join?host=mock&code=bbb222&token=mock',
          scope: 'family',
        },
        {
          invite_id: 'ccc333',
          display_name: 'Spare phone',
          label: 'Spare phone',
          state: 'offline',
          expires_at: new Date(Date.now() - 2 * 86_400_000).toISOString(),
          join_url: 'kinai://join?host=mock&code=ccc333&token=mock',
          scope: 'family',
          first_seen: null,
          last_seen: null,
        },
      ]),
      ...readMockInvites()
        .filter((r: any) => r.scope === 'automation' && !r.revoked)
        .map((r: any) => ({
          invite_id: r.short_code,
          display_name: r.label,
          label: r.label,
          state: 'offline',
          first_seen: null,
          last_seen: null,
          expires_at: r.expires_at,
          join_url: '',
          scope: 'automation',
        })),
    ],
    pause_peer: () => null,
    resume_peer: () => null,
    disconnect_peer: () => null,
    stt_download_progress: () => null,
  };

  // Event listeners registered through Tauri's `listen`. The real backend
  // pushes streaming tokens this way, so without them a browser session can
  // render a thread but never watch one arrive — which is exactly the state
  // the scroll-while-streaming bugs live in. Keep the callback id Tauri
  // mints and let a test drive it: `__mockEmit('kinai://token', {...})`.
  const listeners = new Map<number, string>();
  w.__mockEmit = (event: string, payload: unknown) => {
    let delivered = 0;
    for (const [id, name] of listeners) {
      if (name !== event) continue;
      const cb = w[`_${id}`];
      if (typeof cb === 'function') {
        cb({ event, id, payload });
        delivered += 1;
      }
    }
    return delivered;
  };

  // `unlisten()` in @tauri-apps/api calls this before it invokes
  // `plugin:event|unlisten`. Without it every page teardown in the browser
  // threw "Cannot read properties of undefined (reading
  // 'unregisterListener')", which buried real errors in the console.
  w.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
  w.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
    plugins: {},
    convertFileSrc: (p: string) => p,
    transformCallback: (cb: (r: any) => void) => {
      const id = Math.floor(Math.random() * 1e9);
      w[`_${id}`] = cb;
      return id;
    },
    invoke: async (cmd: string, args: any = {}) => {
      calls.push({ cmd, args });
      // Plugin-namespaced commands (events, autostart, dialogs…) all no-op.
      if (cmd.startsWith('plugin:')) {
        if (cmd === 'plugin:autostart|is_enabled') return false;
        if (cmd === 'plugin:event|listen') {
          const id = args?.handler;
          if (typeof id === 'number' && typeof args?.event === 'string') {
            listeners.set(id, args.event);
          }
          return id ?? 0;
        }
        if (cmd === 'plugin:event|unlisten') {
          if (typeof args?.eventId === 'number') listeners.delete(args.eventId);
          return null;
        }
        // A screenshot on the OS clipboard, for the composers' paste
        // fallback (`clipboardImage.ts`): set `window.__mockClipboardImage`
        // to `{ width, height }` and the native read returns a solid teal
        // image of that size; unset, it rejects like an empty clipboard.
        if (cmd === 'plugin:clipboard-manager|read_image') {
          if (!w.__mockClipboardImage) throw new Error('no image on the clipboard');
          return 4242;
        }
        if (cmd === 'plugin:image|size') {
          const m = w.__mockClipboardImage;
          return m ? { width: m.width, height: m.height } : null;
        }
        if (cmd === 'plugin:image|rgba') {
          const m = w.__mockClipboardImage;
          if (!m) return [];
          const px = new Array(m.width * m.height * 4);
          for (let i = 0; i < px.length; i += 4) {
            px[i] = 45; px[i + 1] = 212; px[i + 2] = 191; px[i + 3] = 255;
          }
          return px;
        }
        return null;
      }
      const h = handlers[cmd];
      if (h) return h(args);
      console.info('[dev-tauri-mock] unhandled command:', cmd, args);
      return null;
    },
  };
  console.info('[dev-tauri-mock] installed — browser session uses in-memory backend');
}

export {};

/** 500 messages shaped like a real long thread: short questions, answers
 *  with paragraphs, a list and now and then a code block. */
function longThreadMessages(n: number) {
  const out: any[] = [];
  const start = Date.now() - n * 60_000;
  for (let i = 0; i < n; i++) {
    const user = i % 2 === 0;
    const k = Math.floor(i / 2);
    const content = user
      ? `Question ${k}: how would you plan a weekend trip with the family that includes a museum, a long walk and somewhere good to eat?`
      : [
          `Here is a plan for part ${k}. Start early, because museums are quietest in the first hour after opening, and keep the afternoon flexible in case the weather turns.`,
          `- **Morning:** the museum, about two hours, with a coffee break halfway.\n- **Midday:** lunch somewhere close by, then the walk along the river.\n- **Evening:** dinner reserved in advance, since weekends fill up quickly.`,
          `Pack water, a light jacket and comfortable shoes. If the children get tired, the walk can be shortened to the first loop without missing the best views.`,
          k % 5 === 0 ? '```\nday 1: museum 9:00-11:00, lunch 12:00, walk 13:30\nday 2: market 10:00, park 14:00\n```' : '',
        ].filter(Boolean).join('\n\n');
    out.push({
      id: `mock-long-${i}`, thread_id: 'mock-thread-1', role: user ? 'user' : 'assistant',
      sender: user ? 'You' : 'KinAI', content, attachments: [],
      created_at: new Date(start + i * 60_000).toISOString(), summarized_into: null,
      ...(user ? {} : { metrics: { first_token_ms: 400, total_ms: 6000, output_tokens: 180, tps: 30, model: 'local-fast-8b', slot: 'fast' } }),
    });
  }
  return out;
}

const MOCK_SPELLING: Record<string, string[]> = {
  sentense: ['sentence', 'sentences', 'sent ense'],
  mistaek: ['mistake', 'mistaken'],
  wether: ['weather', 'whether', 'wetter'],
  recieve: ['receive'],
  teh: ['the', 'tech', 'ten'],
  xqzv: [],
};
