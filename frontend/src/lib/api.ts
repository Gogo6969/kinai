import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Mode = 'unconfigured' | 'host' | 'client';
export type Theme = 'dark' | 'light' | 'system';

export interface LlmSettings {
  provider: string;
  base_url: string;
  model: string;
  context_window: number;
  api_key: string | null;
  temperature: number;
  max_tokens: number;
  system_addendum: string;
  /** Pause toggle. When `false` this slot is hidden from slash menus
   *  and skipped during message routing. Defaults to `true` for the
   *  fast slot, `false` for the deep slot (until the user fills it). */
  enabled: boolean;
  /** How this slot handles image attachments: "auto" (probe a llama.cpp
   *  server for a loaded projector, else the known-vision name list),
   *  "native" (always this model), or "external" (always the Vision
   *  endpoint — the pre-0.2.103 behavior). */
  image_recognition: string;
}

export interface HostSettings {
  bind_addr: string;
  port: number;
  family_name: string;
  mdns_enabled: boolean;
  rate_limit_rpm: number;
}

export interface PinnedHost {
  label: string;
  host_url: string;
  host_token: string;
}

export interface ClientSettings {
  host_url: string | null;
  host_token: string | null;
  host_label: string | null;
  display_name: string;
  pinned_hosts: PinnedHost[];
}

export interface OverlaySettings {
  hotkey: string;
  always_on_top: boolean;
  font_size: number;
  auto_close_on_blur: boolean;
}

export type SearchEngine = 'duckduckgo' | 'exa' | 'searxng';

export interface ToolSettings {
  web_search: boolean;
  x_search: boolean;
  calculator: boolean;
  datetime: boolean;
  image_search: boolean;
  search_engine: SearchEngine;
  search_api_key: string | null;
  /** Base URL of the family's own SearXNG (engine `searxng`, and the
   *  fallback target when Exa is out of credit). */
  searxng_url: string;
  /** Family transcript service base URL; empty disables the tool. */
  transcript_url: string;
  /** Fall back to SearXNG when Exa is permanently unavailable. */
  search_fallback_searxng: boolean;
}

export interface VisionEndpoint {
  label: string;
  base_url: string;
  model: string;
  api_key: string | null;
}

export interface VisionSettings {
  enabled: boolean;
  primary: VisionEndpoint;
  failover: VisionEndpoint;
}

/** Image generation via ComfyUI — powers /pic + /picHQ slash commands.
 *  Empty base_url means disabled (no slash commands shown). */
export interface ComfyConfig {
  base_url: string;
  default_model: string;
}

/** Voice replies (TTS) — host-side, macOS `say` engine. `enabled`
 *  is the master switch; family members opt in per Telegram chat
 *  with /voice, and the host desktop gets a speak button. */
export interface TtsConfig {
  enabled: boolean;
  voice_en: string;
  voice_de: string;
  /** Host desktop chat: speak finished replies automatically instead of
   *  waiting for the speak button. Telegram voice notes are unaffected. */
  auto_speak: boolean;
}

/** One installed system voice from `say -v '?'`. */
export interface TtsVoice {
  name: string;
  lang: string;
}

/** Voice input (speech-to-text) for Telegram voice messages — host-side
 *  Whisper. Disabled until a model is downloaded. */
export interface SttConfig {
  enabled: boolean;
  model: string;
}

export interface SttModelStatus {
  id: string;
  label: string;
  size_mb: number;
  downloaded: boolean;
}

export interface SttStatus {
  enabled: boolean;
  model: string;
  ready: boolean;
  models: SttModelStatus[];
}

/** Built-in video transcripts on the host Mac (yt-dlp in macOS's
 *  sandbox). Installed means on — there is no separate switch. */
export interface TranscriptsStatus {
  /** macOS with its sandbox: the only place they can run. */
  supported: boolean;
  installed: boolean;
  /** yt-dlp version recorded at install or the last daily update. */
  version: string | null;
}

/** Telegram bot integration — host-side. Empty bot_token means
 *  the feature is off (no long-poll loop, no UI for clients). */
export interface TelegramConfig {
  bot_token: string;
  bot_username: string;
}

export interface TelegramLinkStatus {
  bot_configured: boolean;
  bot_username: string;
  paired: boolean;
  username: string | null;
  first_name: string | null;
  paired_at: string | null;
}

/** Per-machine startup behavior. Only relevant when "Launch at login"
 *  is enabled — the OS launches KinAI with `--autostart` in argv, and
 *  the binary consults this struct to decide whether to surface the
 *  window or stay hidden in the tray. Manual launches ignore it. */
export interface StartupSettings {
  /** True (default): autostart launches keep the window hidden,
   *  tray icon only. False: window comes up immediately, just like a
   *  manual launch would. */
  autostart_minimized: boolean;
}

/** Timing of research answers (0.2.170). */
export interface ResearchSettings {
  /** "An answer can take up to N minutes" — shown when Research is picked. */
  expected_minutes: number;
  /** A research answer still running after this many minutes is stopped;
   *  what it wrote is kept, with a note. */
  stop_after_minutes: number;
}

export interface AppConfig {
  mode: Mode;
  theme: Theme;
  /** Primary chat model. Reachable as `/fast <prompt>` when both
   *  slots are active; the default routing target for plain
   *  (non-slash) messages. */
  llm: LlmSettings;
  /** Optional secondary "deep" model. Reachable as `/deep <prompt>`.
   *  Empty + disabled by default; becomes the default routing target
   *  when `llm` is paused or unconfigured. */
  llm_deep: LlmSettings;
  /** Optional "balanced" middle slot. Reachable as `/balanced <prompt>`. */
  llm_balanced: LlmSettings;
  /** Optional ONLINE chat slot — a hosted model reachable as
   *  `/online <prompt>`. Absent from the composer's picker until the
   *  host owner configures it, and never an automatic failover target. */
  llm_online: LlmSettings;
  /** Optional RESEARCH slot (0.2.170) — long, thorough answers that can
   *  take minutes. Manual only: never picked by auto, never a failover
   *  target, and not offered in Telegram. Older hosts don't send it. */
  llm_research?: LlmSettings;
  /** How long a research answer may take. */
  research?: ResearchSettings;
  /** ONLINE fact-check model (per-message button; not a chat slot). */
  llm_factcheck: LlmSettings;
  host: HostSettings;
  client: ClientSettings;
  overlay: OverlaySettings;
  tools: ToolSettings;
  vision: VisionSettings;
  comfyui: ComfyConfig;
  telegram: TelegramConfig;
  tts: TtsConfig;
  stt: SttConfig;
  startup: StartupSettings;
  /** True once first-run setup finished (completed or skipped) — gates
   *  the splash + /setup wizard. Existing configured installs are
   *  auto-marked true by the backend on load. */
  setup_completed: boolean;
}

export interface ThreadMeta {
  id: string;
  title: string;
  created_at: string;
  updated_at: string;
  /** Owner peer id — 'host' for the host's own threads, the invite's
   *  6-char short_code for client peers. Stored only on the host. */
  peer_id?: string;
}

/** One cross-thread search result (see `search_messages`). */
export interface SearchHit {
  thread_id: string;
  thread_title: string;
  message_id: string;
  snippet: string;
  created_at: string;
}

/** One row in the user_facts table — the persistent per-peer memory
 *  layer the LLM can read on every turn and add to via the `remember`
 *  tool. `source` is "tool" (LLM remembered it during a chat),
 *  "extractor" (passive background extraction), or "manual" (user
 *  typed it into Settings → Memory). */
export interface UserFact {
  id: string;
  peer_id: string;
  key: string;
  value: string;
  source: 'tool' | 'extractor' | 'manual';
  source_msg_id: string | null;
  created_at: string;
  updated_at: string;
}

export interface Attachment {
  kind: 'image' | 'file';
  mime: string | null;
  name: string | null;
  data_url: string | null;
}

export interface Message {
  id: string;
  thread_id: string;
  role: 'user' | 'assistant' | 'system' | 'summary';
  sender: string;
  content: string;
  attachments: Attachment[];
  created_at: string;
  summarized_into: string | null;
  metrics?: TurnMetrics | null;
}

export interface DetectedBackend {
  provider: string;
  base_url: string;
  label: string;
  models: string[];
}

export interface TestConnectionResult {
  ok: boolean;
  models: string[];
  error: string | null;
  latency_ms: number;
}

export interface Invite {
  id: string;
  short_code: string;
  jwt: string;
  host_url: string;
  label: string;
  join_url: string;
  qr_payload: string;
  created_at: string;
  expires_at: string;
  revoked: boolean;
  /** `family` (or `''` on rows made before scopes existed) for a device
   *  someone chats from; `automation` for a reminder API key. Keys share
   *  this table so one Revoke button covers them, but a key is not a
   *  family member's device — the list tells them apart on this. */
  scope?: string;
}

export interface ResolvedInvite {
  host_url: string;
  token: string;
  label: string;
}

export interface PeerSummary {
  /** The invite short code — stable, and what pause/disconnect act on.
   *  Shown behind a per-row reveal: it is a working credential and a
   *  screenshot of this page publishes one per row, but keeping it off
   *  the page entirely meant the only way to re-read a device's code was
   *  a page reached by a button marked "+ Invite". */
  invite_id: string;
  display_name: string;
  label: string;
  state: 'connected' | 'paused' | 'offline';
  first_seen: string | null;
  last_seen: string | null;
  /** RFC3339; the ~100-year sentinel reads as "never". */
  expires_at?: string;
  /** `kinai://join?…` — what the QR encodes. */
  join_url?: string;
  /** `family`, or `automation` for a reminder API key. */
  scope?: string;
}

export interface HostInfo {
  family_name: string;
  host_version: string;
  host_model: string;
  host_search_engine: string;
  host_vision: string;
  /** `@username` of the host's Telegram bot, or empty string if the
   *  host owner hasn't configured one. Drives the "Family bot: @foo"
   *  label + Connect-Telegram button on client peers. */
  host_telegram_bot: string;
  /** Active model slots the host serves, in fast→balanced→deep order.
   *  Builds the client's `/fast` / `/balanced` / `/deep` slash-menu
   *  entries (a client's local LLM config is empty). Optional because
   *  hosts ≤0.2.79 don't send it. `alive` is the connect-time liveness
   *  probe result (absent on hosts ≤0.2.80). */
  host_slots?: Array<{ slug: string; model: string; alive?: boolean | null }>;
  /** Host has the online fact-check model configured (gates the button
   *  on client peers). Absent on hosts ≤0.2.81. */
  host_fact_check?: boolean;
  /** Host understands the report protocol (0.2.85+). Absent/false on
   *  older hosts — the report button stays hidden rather than hanging. */
  host_reports?: boolean;
  /** Host applies client-initiated thread delete/rename (0.2.86+).
   *  Absent/false means such changes would silently revert on restart. */
  host_thread_ops?: boolean;
  /** Host runs the reminder scheduler and answers `list_reminders` /
   *  `reminder_action` over the WS. Absent/false on older hosts — the
   *  Calendar entry stays hidden on client peers rather than hanging. */
  host_reminders?: boolean;
  /** Host applies a client's own-prompt delete (0.2.139+). Absent/false
   *  on older hosts — the delete action stays hidden rather than hanging. */
  host_message_delete?: boolean;
  /** Host changes the alarm of an existing reminder (0.2.161+). Absent/false
   *  on older hosts — the alarm switch stays hidden on client peers. */
  host_alarm_edit?: boolean;
  /** Host knows `/auto` and has both of its models set up (0.2.162+). */
  host_auto?: boolean;
}

/** An answer a family member flagged with the Report button. The host
 *  sees ONLY this snapshot of the exchange — never the rest of the
 *  reporter's conversation. */
export interface Report {
  id: string;
  peer_id: string;
  reporter: string;
  message_id: string;
  question: string;
  answer: string;
  model: string;
  slot: string;
  created_at: string;
  reviewed_at: string | null;
}

/** How a reminder announces itself beyond the popup; `''` is no alarm. */
export type AlarmKind = '' | 'frame' | 'sound' | 'both';

/** A reminder a family member set through KinAI ("Remind me tomorrow at
 *  9 to…"). Show `due_local` (already in the member's own zone); `due_at`
 *  is the UTC instant the host's scheduler fires on and is never
 *  reformatted in the UI. */
export interface Reminder {
  id: string;
  /** Owner: "host" or the invite short code. */
  peer_id: string;
  thread_id: string | null;
  text: string;
  /** UTC RFC3339 — the next time it fires. */
  due_at: string;
  /** IANA zone the member used, e.g. "Europe/Berlin". */
  tz: string;
  /** "YYYY-MM-DDTHH:MM" in `tz` — the value to display. */
  due_local: string;
  /** "" for now. */
  /** "" for a one-off, else "daily" | "weekdays" | "weekly" | "monthly". */
  repeat: string;
  /** Wall clock of the occurrence currently outstanding, "" on one-offs.
   *  Differs from due_local on the morning the clocks skip the hour a
   *  series is set for — show THIS one while a repeating reminder is
   *  outstanding, because due_local already points at the next one. */
  occurrence_local: string;
  /** "" for a normal reminder; "frame", "sound" or "both" for an alarm
   *  reminder — while it is due, a red frame blinks around the screen
   *  and/or an alarm rings until the member reacts. Absent from an older
   *  host. */
  alarm?: string;
  /** `fired` = delivered, waiting to be acknowledged (popup + "due now");
   *  `firing` is the scheduler's transient lease; `cancelled` rows are
   *  kept for history and never listed. */
  status: 'scheduled' | 'firing' | 'fired' | 'done' | 'cancelled';
  fired_at: string | null;
  /** The message that prompted this reminder. With `thread_id` it is how
   *  "remind me about your last answer" gets the member back to the
   *  answer rather than just naming it. */
  source_msg_id: string | null;
  created_at: string;
  updated_at: string;
}

export interface RuntimeStats {
  model_loaded: string | null;
  peers_connected: number;
  host_url: string | null;
  last_first_token_ms: number | null;
  client_connected: boolean;
  client_error: string | null;
  host_info: HostInfo | null;
}

export interface ToolListEntry {
  name: string;
  description: string;
  schema: unknown;
}

export interface TokenDelta {
  client_msg_id: string;
  delta: string;
}

export interface ToolDeltaEvent {
  client_msg_id: string;
  event:
    // `note` is the human status line ("Looking into it…"); optional so a
    // client talking to a pre-0.2.108 host still type-checks.
    | { kind: 'Started'; name: string; args: string; note?: string }
    | { kind: 'Finished'; name: string; ok: boolean; result: string };
}

export interface TurnMetrics {
  first_token_ms: number;
  total_ms: number;
  output_tokens: number;
  tps: number;
  /** Full LLM model id (e.g. "olares/gpt-oss-20b"). Empty for slash
   *  commands. The UI abbreviates this for display. */
  model?: string;
  /** "fast", "balanced", "deep", or "" — used to render a small slot badge
   *  alongside the model name. */
  slot?: string;
  /** True when the conversation was on auto and the host chose `slot` for
   *  this message (0.2.162+). */
  auto?: boolean;
  /** Id of the user message this reply answered, recorded at generation
   *  time (0.2.82+). Pairs an answer with its question for fact checks
   *  and reports even after edits or regenerates. */
  question_msg_id?: string | null;
}

export interface AssistantDone {
  client_msg_id: string;
  message: Message;
  metrics: TurnMetrics;
  /** Desktop auto-speak decision for this reply, computed by the host
   *  backend (auto-speak setting folded in; /voice confirmations force
   *  it). Absent on client-mode events → no playback. */
  speak?: boolean | null;
  /** True when this turn changed the config (e.g. /voice toggled
   *  auto-speak) — the store refetches config so Settings stays fresh. */
  config_changed?: boolean;
}

export const api = {
  getConfig: () => invoke<AppConfig>('get_config'),
  setMode: (args: {
    mode: Mode;
    host?: HostSettings;
    client?: ClientSettings;
    overlay?: OverlaySettings;
    tools?: ToolSettings;
  }) => invoke<AppConfig>('set_mode', { args }),
  setLlmSettings: (llm: LlmSettings) => invoke<AppConfig>('set_llm_settings', { llm }),
  /** Save the secondary "deep" LLM slot. Same shape as
   *  setLlmSettings, separate command server-side. */
  setLlmBalancedSettings: (llm: LlmSettings) =>
    invoke<AppConfig>('set_llm_balanced_settings', { llm }),
  setLlmOnlineSettings: (llm: LlmSettings) =>
    invoke<AppConfig>('set_llm_online_settings', { llm }),
  setLlmResearchSettings: (llm: LlmSettings, research?: ResearchSettings) =>
    invoke<AppConfig>('set_llm_research_settings', { llm, research: research ?? null }),
  setLlmFactcheckSettings: (llm: LlmSettings) =>
    invoke<AppConfig>('set_llm_factcheck_settings', { llm }),
  /** Markdown fact-check report for one assistant message (throws with a
   *  plain-language message on failure). Host runs locally; clients
   *  round-trip to the host. */
  factCheckMessage: (messageId: string) =>
    invoke<string>('fact_check_message', { messageId }),
  setLlmDeepSettings: (llm: LlmSettings) =>
    invoke<AppConfig>('set_llm_deep_settings', { llm }),
  setOverlaySettings: (overlay: OverlaySettings) =>
    invoke<AppConfig>('set_overlay_settings', { overlay }),
  setTheme: (theme: Theme) => invoke<AppConfig>('set_theme', { theme }),
  setStartupSettings: (startup: StartupSettings) =>
    invoke<AppConfig>('set_startup_settings', { startup }),
  setVisionSettings: (vision: VisionSettings) =>
    invoke<AppConfig>('set_vision_settings', { vision }),
  testVisionEndpoint: (args: { base_url: string; model: string; api_key?: string | null }) =>
    invoke<{ ok: boolean; latency_ms: number; error: string | null; reply: string }>(
      'test_vision_endpoint',
      { args }
    ),
  testSearxng: (args: { url: string }) =>
    invoke<{
      ok: boolean;
      latency_ms: number;
      message: string;
      sample: string;
      engines: string[];
    }>('test_searxng', { args }),
  setComfyConfig: (comfyui: ComfyConfig) =>
    invoke<AppConfig>('set_comfy_config', { comfyui }),
  setTtsConfig: (tts: TtsConfig) => invoke<AppConfig>('set_tts_config', { tts }),
  ttsSupported: () => invoke<boolean>('tts_supported'),
  setSttConfig: (stt: SttConfig) => invoke<AppConfig>('set_stt_config', { stt }),
  sttStatus: () => invoke<SttStatus>('stt_status'),
  transcriptsStatus: () => invoke<TranscriptsStatus>('transcripts_status'),
  transcriptsInstall: () => invoke<TranscriptsStatus>('transcripts_install'),
  transcriptsRemove: () => invoke<TranscriptsStatus>('transcripts_remove'),
  downloadSttModel: (modelId: string) =>
    invoke<AppConfig>('download_stt_model', { args: { model_id: modelId } }),
  listTtsVoices: () => invoke<TtsVoice[]>('list_tts_voices'),
  previewTtsVoice: (args: { voice: string; lang: string }) =>
    invoke<void>('preview_tts_voice', { args }),
  speakText: (text: string) => invoke<void>('speak_text', { args: { text } }),
  stopSpeaking: () => invoke<void>('stop_speaking'),
  isSpeaking: () => invoke<boolean>('is_speaking'),
  testComfyEndpoint: (args: { base_url: string }) =>
    invoke<{ ok: boolean; latency_ms: number; error: string | null }>(
      'test_comfy_endpoint',
      { args }
    ),
  testTelegramToken: (args: { bot_token: string }) =>
    invoke<{ ok: boolean; bot_username: string | null; error: string | null }>(
      'test_telegram_token',
      { args }
    ),
  setTelegramToken: (args: { bot_token: string }) =>
    invoke<AppConfig>('set_telegram_token', { args }),
  requestTelegramPair: () =>
    invoke<{ url: string; expires_in_secs: number }>('request_telegram_pair'),
  telegramLinkStatus: () => invoke<TelegramLinkStatus>('telegram_link_status'),
  unpairTelegram: () => invoke<void>('unpair_telegram'),

  detectBackends: () => invoke<DetectedBackend[]>('detect_backends'),
  scanLocalNetwork: () => invoke<DetectedBackend[]>('scan_local_network'),
  rescanKinaiHosts: () => invoke<void>('rescan_kinai_hosts'),
  localIp: () => invoke<{ ip: string | null; hostname: string | null }>('local_ip'),
  kinaiVersion: () =>
    invoke<{
      version: string;
      build_time: number;
      git_commit: string;
      target: string;
      repository: string;
    }>('kinai_version'),
  /** Reveal ~/.kinai/logs in the OS file manager (for bug reports). */
  openLogsDir: () => invoke<void>('open_logs_dir'),
  /** Stamp first-run setup as done — splash + wizard never show again. */
  markSetupCompleted: () => invoke<AppConfig>('mark_setup_completed'),
  /** One-shot test message against an arbitrary chat endpoint (wizard). */
  testLlmEndpoint: (args: { base_url: string; model: string; api_key: string | null }) =>
    invoke<{ ok: boolean; latency_ms: number; reply: string; error: string | null }>(
      'test_llm_endpoint',
      { args },
    ),
  queryModelCaps: (args: {
    provider: string;
    base_url: string;
    api_key?: string | null;
    model: string;
  }) => invoke<{ context_length: number | null }>('query_model_caps', { args }),
  listLocalModels: () => invoke<string[]>('list_local_models'),
  testLlmConnection: (args: { provider: string; base_url: string; api_key?: string | null }) =>
    invoke<TestConnectionResult>('test_llm_connection', { args }),

  listThreads: () => invoke<ThreadMeta[]>('list_threads'),
  searchMessages: (query: string) => invoke<SearchHit[]>('search_messages', { query }),
  loadThread: (threadId: string) => invoke<Message[]>('load_thread', { threadId }),
  createThread: (title?: string) => invoke<ThreadMeta>('create_thread', { title: title ?? null }),
  deleteThread: (threadId: string) => invoke<void>('delete_thread', { threadId }),
  /** Delete one of your own prompts together with the reply it got. */
  deleteMessage: (threadId: string, messageId: string) =>
    invoke<number>('delete_message', { threadId, messageId }),
  renameThread: (threadId: string, title: string) =>
    invoke<void>('rename_thread', { threadId, title }),

  // Persistent per-user memory — Settings → Memory page reads via
  // listUserFacts, mutates via save/delete/clear. Keys are short
  // lowercase identifiers, values are short free-form strings. Saving
  // an existing key overwrites; saving a fresh key adds a row.
  listUserFacts: () => invoke<UserFact[]>('list_user_facts'),
  saveUserFact: (args: { key: string; value: string }) =>
    invoke<UserFact>('save_user_fact', { args }),
  deleteUserFact: (id: string) => invoke<void>('delete_user_fact', { id }),
  clearUserFacts: () => invoke<number>('clear_user_facts'),

  sendMessage: (args: {
    thread_id: string;
    content: string;
    client_msg_id: string;
    sender?: string;
    attachments?: Attachment[];
  }) => invoke<{ user_message: Message; assistant_message: Message; first_token_ms: number }>(
    'send_message',
    { args }
  ),
  /**
   * Re-run the assistant reply for the turn that produced
   * `assistant_msg_id`. Host-only — returns an error in client mode. The
   * new reply streams in over the same kinai:// event channel as a normal
   * send (keyed by `client_msg_id`).
   */
  regenerateMessage: (args: {
    thread_id: string;
    assistant_msg_id: string;
    client_msg_id: string;
  }) => invoke<{ user_message: Message; assistant_message: Message }>('regenerate_message', { args }),
  /**
   * Edit a previous user message and re-run from there. Everything after
   * the edited message is dropped. Host-only.
   */
  editAndResend: (args: {
    thread_id: string;
    user_msg_id: string;
    new_content: string;
    client_msg_id: string;
  }) => invoke<{ user_message: Message; assistant_message: Message }>('edit_and_resend', { args }),
  /**
   * Cancel an in-flight chat turn. Pass the client_msg_id used by the
   * original sendMessage call to cancel that specific turn; omit the
   * argument to cancel every in-flight turn (the "panic button" path).
   * Safe to call when nothing is running — silently no-ops on the host.
   */
  stopGeneration: (clientMsgId?: string) =>
    invoke<void>('stop_generation', {
      args: clientMsgId ? { client_msg_id: clientMsgId } : null,
    }),

  startHost: () => invoke<void>('start_host'),
  stopHost: () => invoke<void>('stop_host'),
  connectClient: (args: {
    host_url: string;
    token: string;
    display_name?: string;
    label?: string;
  }) => invoke<void>('connect_client', { args }),
  disconnectClient: () => invoke<void>('disconnect_client'),
  disconnectAndForget: () => invoke<void>('disconnect_and_forget'),
  reconnectClient: () => invoke<void>('reconnect_client'),

  generateInvite: (args: { label: string; ttl_days?: number }) =>
    invoke<Invite>('generate_invite', { args }),

  /** Mint a key for the reminder API. Same table as an invite, so the
   *  Revoke button covers it, but it cannot open a chat socket and its
   *  code is never redeemable — the token is copied from the screen. */
  createApiKey: (args: { label: string; ttl_days?: number }) =>
    invoke<Invite>('create_api_key', { args }),
  listInvites: () => invoke<Invite[]>('list_invites'),
  revokeInvite: (inviteId: string) => invoke<void>('revoke_invite', { inviteId }),
  /** Change the host's own name for a device. Does not re-issue the
   *  token, so a QR already scanned or printed keeps working. */
  renameInvite: (inviteId: string, label: string) =>
    invoke<void>('rename_invite', { inviteId, label }),
  consumeInvite: (code: string) => invoke<ResolvedInvite>('consume_invite', { code }),
  redeemInviteCode: (hostUrl: string, code: string) =>
    invoke<ResolvedInvite>('redeem_invite_code', { hostUrl, code }),

  listPeers: () => invoke<PeerSummary[]>('list_peers'),
  pausePeer: (inviteId: string) => invoke<void>('pause_peer', { inviteId }),
  resumePeer: (inviteId: string) => invoke<void>('resume_peer', { inviteId }),
  disconnectPeer: (inviteId: string) => invoke<void>('disconnect_peer', { inviteId }),

  toggleOverlay: () => invoke<void>('toggle_overlay'),

  listTools: () => invoke<ToolListEntry[]>('list_tools'),
  testTool: (name: string, argsJson: string) =>
    invoke<string>('test_tool', { args: { name, args_json: argsJson } }),

  /** Flag an answer for the host. Sends exactly this Q&A pair — nothing
   *  else from the thread. Resolves with the host's confirmation text. */
  reportAnswer: (args: {
    messageId: string;
    question: string;
    answer: string;
    model: string;
    slot: string;
  }) => invoke<string>('report_answer', args),
  listReports: () => invoke<Report[]>('list_reports'),
  openReportCount: () => invoke<number>('open_report_count'),
  setReportReviewed: (id: string, reviewed: boolean) =>
    invoke<void>('set_report_reviewed', { id, reviewed }),
  deleteReport: (id: string) => invoke<void>('delete_report', { id }),
  deleteReviewedReports: () => invoke<number>('delete_reviewed_reports'),

  /** This member's reminders, every status except `cancelled`, due-time
   *  ascending. Same call in both modes — the Rust command forwards it
   *  to the host over the WS on client peers. */
  listReminders: () => invoke<Reminder[]>('list_reminders'),
  /** `ack` → done; `snooze` → due again in `snoozeMinutes` (≥ 1);
   *  `delete` → row removed (resolves null). */
  reminderAction: (
    id: string,
    action: 'ack' | 'snooze' | 'delete' | 'stop',
    snoozeMinutes?: number
  ) =>
    invoke<Reminder | null>('reminder_action', { id, action, snoozeMinutes: snoozeMinutes ?? 0 }),
  /** Change how an open reminder announces itself: a blinking red frame,
   *  an alarm sound, both, or `''` for the popup only. Resolves with the
   *  updated row; a finished reminder is refused. */
  setReminderAlarm: (id: string, alarm: AlarmKind) =>
    invoke<Reminder>('set_reminder_alarm', { id, alarm }),

  runtimeStats: () => invoke<RuntimeStats>('runtime_stats'),
  /** Liveness of the host's ACTIVE model slots (label -> alive), served
   *  from a short-TTL cache. Empty map on client instances — their menu
   *  reads liveness from the host's Welcome advertisement instead. */
  slotHealth: () => invoke<Record<string, boolean>>('slot_health'),
  checkUpdates: () => invoke<void>('check_updates'),
  installUpdate: () => invoke<void>('install_update'),
  /** "Somebody is using this window." Carries nothing but the moment —
   *  a self-installing update waits until these stop coming. */
  noteActivity: () => invoke<void>('note_activity'),
  /** Alarm reminders: what the screens should show right now — a blinking
   *  red frame around every screen and/or a repeating alarm sound. Both
   *  false takes it away. Calling it again with the same values is free. */
  setAlarm: (frame: boolean, sound: boolean) => invoke<void>('set_alarm', { frame, sound }),
  /** Wrong words of a message-box text, found by this computer's own spell
   *  checker. Positions are JavaScript string indices. Empty when the
   *  computer has no checker for the language. */
  spellCheck: (text: string) => invoke<Misspelling[]>('spell_check', { text }),
  /** Likely correct spellings for one of those words, best first. The whole
   *  text comes along so the checker guesses in the text's language. */
  spellSuggest: (text: string, start: number, len: number) =>
    invoke<string[]>('spell_suggest', { text, start, len }),
};

export interface Misspelling {
  start: number;
  len: number;
  word: string;
}

export const events = {
  /** Host-side: a report just arrived (or the host filed one). */
  onReport: (cb: (p: { reporter: string }) => void): Promise<UnlistenFn> =>
    listen<{ reporter: string }>('kinai://report', (e) => cb(e.payload)),
  /** A reminder just fired for this member. Host: emitted by the
   *  scheduler; client: relayed from the host's `Reminder` envelope. The
   *  payload IS the reminder (not wrapped). */
  onReminder: (cb: (r: Reminder) => void): Promise<UnlistenFn> =>
    listen<Reminder>('kinai://reminder', (e) => cb(e.payload)),
  onMessage: (cb: (m: Message) => void): Promise<UnlistenFn> =>
    listen<Message>('kinai://message', (e) => cb(e.payload)),
  onToken: (cb: (d: TokenDelta) => void): Promise<UnlistenFn> =>
    listen<TokenDelta>('kinai://token', (e) => cb(e.payload)),
  onReasoning: (cb: (d: TokenDelta) => void): Promise<UnlistenFn> =>
    listen<TokenDelta>('kinai://reasoning', (e) => cb(e.payload)),
  onTool: (cb: (d: ToolDeltaEvent) => void): Promise<UnlistenFn> =>
    listen<ToolDeltaEvent>('kinai://tool', (e) => cb(e.payload)),
  onAssistantDone: (cb: (d: AssistantDone) => void): Promise<UnlistenFn> =>
    listen<AssistantDone>('kinai://assistant-done', (e) => cb(e.payload)),
  /** Diagnostic snapshot of the full prompt sent to the LLM for a
   *  given assistant message. Per-session in-memory only. */
  onPromptDebug: (
    cb: (d: { assistant_msg_id: string; prompt: string }) => void
  ): Promise<UnlistenFn> =>
    listen<{ assistant_msg_id: string; prompt: string }>(
      'kinai://prompt-debug',
      (e) => cb(e.payload)
    ),
  onOverlayFocus: (cb: () => void): Promise<UnlistenFn> =>
    listen('kinai://overlay-focus', () => cb()),
  onOpenRoute: (cb: (route: string) => void): Promise<UnlistenFn> =>
    listen<string>('kinai://open-route', (e) => cb(e.payload)),
  onError: (cb: (msg: string) => void): Promise<UnlistenFn> =>
    listen<string>('kinai://error', (e) => cb(e.payload)),
  onStats: (cb: (s: RuntimeStats) => void): Promise<UnlistenFn> =>
    listen<RuntimeStats>('kinai://stats', (e) => cb(e.payload)),
  onDiscovery: (
    cb: (p: { family_name: string; instance: string; host_url: string }) => void
  ): Promise<UnlistenFn> =>
    listen('kinai://discovery', (e) => cb(e.payload as any)),
  onPeerJoined: (cb: (p: { id: string; name: string }) => void): Promise<UnlistenFn> =>
    listen('kinai://peer-joined', (e) => cb(e.payload as any)),
  onPeerLeft: (cb: (p: { id: string }) => void): Promise<UnlistenFn> =>
    listen('kinai://peer-left', (e) => cb(e.payload as any)),
  onClientStatus: (
    cb: (s: { connected: boolean; url?: string; error?: string }) => void
  ): Promise<UnlistenFn> =>
    listen('kinai://client-status', (e) => cb(e.payload as any)),
  onWelcome: (cb: (w: HostInfo) => void): Promise<UnlistenFn> =>
    listen('kinai://welcome', (e) => cb(e.payload as any)),
  onUpdateAvailable: (
    cb: (u: {
      version: string;
      current: string;
      body?: string;
      source: 'host' | 'github';
      /** True when this device will install the update by itself once
       *  it has not been used for a while (a published release, offered
       *  by the family host). The button still works for the impatient. */
      auto?: boolean;
    }) => void
  ): Promise<UnlistenFn> =>
    listen('kinai://update-available', (e) => cb(e.payload as any)),
  onSttDownloadProgress: (
    cb: (p: { model_id: string; progress: number }) => void
  ): Promise<UnlistenFn> =>
    listen<{ model_id: string; progress: number }>('kinai://stt-download-progress', (e) =>
      cb(e.payload)
    ),
  onUpdateProgress: (cb: (p: { progress: number }) => void): Promise<UnlistenFn> =>
    listen('kinai://update-progress', (e) => cb(e.payload as any)),
  /** Fired after the passive fact-extractor stores one or more new
   *  rows. Used by Settings → Memory to refresh its list without a
   *  manual reload. Payload is intentionally empty — the page just
   *  re-fetches the full list. */
  onUserFactsUpdated: (cb: () => void): Promise<UnlistenFn> =>
    listen('kinai://user-facts-updated', () => cb()),
};
