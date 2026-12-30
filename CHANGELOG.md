# Changelog

All notable changes to KinAI are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.175] — 2026-12-29

### Added

- **New chat and Help in the model menu.** The menu beside the message box
  now starts with "New chat" (what you have already typed stays in the box)
  and ends with "Help — all commands", which lists every slash command. It
  opens with a single model set up too, and its background is solid, so the
  conversation no longer shines through.

### Fixed

- **"Request exceeds the available context size" instead of an answer.**
  Pages full of prices and numbers are longer for some models than KinAI
  thought, so a question with many lookups could end in a raw server error.
  - Lengths are now counted on the safe side, digit by digit, and the tool
    list and the model's own lookup commands are counted too.
  - If a request is still too long, KinAI shortens the pages it found and
    asks again. Should that fail as well, it says so in plain words.
- **New devices could stop finding the host.** One malformed packet from any
  device on the network ended the host's announcements until KinAI was
  restarted. Such packets are now ignored, and if the announcements or the
  search ever stop, KinAI starts them again within a minute. Devices that
  were already set up were not affected.

## [0.2.174] — 2026-12-27

### Fixed

- **"The model tried to keep using its tools" instead of an answer.** After
  several lookups in a row, a model could answer with yet another lookup
  command, and asking again ended the same way. KinAI now asks once more
  with everything it found written out as plain text, which brings a real
  answer. Should that fail too, the reply lists the pages that were found.

## [0.2.172] — 2026-12-22

### Fixed

- **A reply could be nothing but the model's own command text.** Asked
  to remember something, a model saved it, then asked to save the same
  thing again and again until it ran out of tries, and its last attempt
  was shown as the answer: a block of `<｜DSML｜ …>` lines. Two things
  changed:
  - The same step is done once per reply. If a model asks again for
    something that has just succeeded (the same fact, the same search,
    the same reminder), it is told so and asked for its answer right
    away. In the reported case that cuts the wait from about 21 seconds
    to a few, and a repeated "set a reminder" can no longer set two.
  - Command text is never shown as a reply. It is kept off the screen
    while the answer arrives and removed from the saved answer. If the
    model writes nothing else, you get a plain sentence saying what was
    saved or set.
- **"1 minute", not "1 minutes".** With the research time limit set to
  1, the note that ends a stopped answer and the `/help` line said
  "1 minutes".

## [0.2.171] — 2026-12-21

### Fixed

- **An alarm is now the reminder in front.** When several reminders were
  waiting and one of them was an alarm (a sound, the blinking red frame,
  or both), the popup could be showing a different one, and the alarm
  kept going until you had paged through the others to reach it. Alarm
  reminders now come before the quiet ones, and the popup turns to an
  alarm the moment it goes off. For half a second after it turns, the
  buttons do nothing, so a click meant for the reminder that was there
  cannot answer the alarm by accident.

## [0.2.170] — 2026-12-21

### Added

- **Research mode, for longer and more thorough answers.** Pick
  **Research** in the model picker (or type `/research`) when a question
  deserves a complete answer more than a quick one. It thinks first and
  often searches the web, so an answer can take a few minutes; picking it
  says how long (5 minutes by default, set in Settings → Research timing),
  and while you wait the dots say "Researching". An answer still running
  after 15 minutes is stopped, and what it wrote so far is kept.
  - Research is only used when you pick it: **auto** never chooses it,
    and no other model hands over to it.
  - If its server is down, the backup model answers, and says the answer
    will be shorter than a research answer.
  - It works in the KinAI app, on the host and on family devices, but not
    in Telegram: a Telegram chat answers one message at a time, so a
    research answer would hold up everything sent after it. Asking for it
    there gets an answer from the high model, with a note.
  - Set it up in Settings → Models → Research model.

## [0.2.169] — 2026-12-20

### Added

- **Sent pictures open large too.** A picture you already sent stayed small
  in its message, and clicking it did nothing. Now a click opens it in the
  same viewer as a picture waiting in the message box: click to zoom in on
  a spot, arrow keys to step through the pictures of that message, Esc to
  close. Pictures KinAI makes itself still open in the system viewer.

## [0.2.168] — 2026-12-20

### Added

- **Look at a pasted picture large before you send it.** A picture in the
  message box showed only as a tiny thumbnail, too small to tell whether
  you pasted the right screenshot. Click the thumbnail (it has a small
  magnifier) and the picture opens large — over the chat window, or inside
  the quick-ask bar. Click the picture to zoom in on that spot, click again
  to see all of it. The top line shows the name, the size in pixels and the
  size it will be sent at; with several pictures, the arrow keys step
  through them. A wrong picture can be removed right there, and Esc closes
  the preview.

### Fixed

- **The setup wizard's last screen no longer calls a skipped step "set
  up".** Pressing Continue on a step left empty (second model, vision,
  pictures, Telegram, voice, invite) counted it as done; it now shows as
  skipped, with where to find it in Settings. A Windows host is also told
  to choose Allow when Windows Security asks about network access, since
  family devices cannot connect otherwise.

## [0.2.167] — 2026-12-14

### Fixed

- **A reminder sent by a script could end in the middle of a word.** The
  reminders API refused text over 600 characters, so scripts cut their
  own text at 600 wherever that fell. The API now takes up to 2,000
  characters, and longer text is no longer refused: KinAI keeps it up to
  the last whole sentence — or, failing that, the last whole word — that
  fits, and ends it with "…". Reminders made in a chat keep their
  600-character limit.
- **An opened reminder pop-up could look cut off.** After "Show more", a
  long text scrolls inside the pop-up, and a line half-hidden at the
  edge looked like the reminder itself was cut. The text now starts at
  the top and the edge fades where more text is hidden, so it reads as
  "scroll for more".

## [0.2.166] — 2026-12-14

### Fixed

- **A Telegram voice question could be overtaken by a message typed
  after it.** Turning a voice message into text can take a while, and
  until it was done the voice message did not have its place in line. A
  "continue" typed meanwhile was answered first — without the question,
  which was not in the conversation yet — and the real answer only came
  after that extra reply. Messages are now answered in the order they
  were sent, so whatever you type while a voice message is being worked
  on waits for it and sees the question and its answer.
- **Telegram showed "typing…" for only five seconds after a voice
  message**, however long the transcription took, so a slow one looked
  like no reaction at all. It now shows for as long as KinAI is working
  on the recording. The host log also records how long the download and
  the transcription took, to pin down a slow one next time.

## [0.2.165] — 2026-12-13

### Changed

- **API keys have their own page.** Keys for scripts and Shortcuts
  (adding reminders, announcing model-server maintenance) used to be made
  in the second box of the Invite page, behind a button marked
  "+ Invite". Manage family now has an **API keys** button and a small
  API keys box, both leading to a page where you create, rename and
  revoke keys. The Invite page is for devices only.

### Fixed

- **API keys looked like family devices in Manage family.** Each key had
  a Pause button that did not stop the key (only Revoke does), and Show
  code showed the key itself again, as a link and a QR code — although a
  key is meant to be shown once, when it is created. Keys are no longer
  listed among the devices, and the host no longer sends the key in that
  list.

## [0.2.164] — 2026-12-10

### Fixed

- **"Show more" in the reminder popup closed again by itself** — after a
  few seconds, at most twenty. The popup checks every 20 seconds whether
  its reminders changed elsewhere, and each check counted as a new
  reminder, which always starts collapsed. The full text now stays open
  until you snooze the reminder, press Done, or move to another one.

## [0.2.163] — 2026-12-08

### Added

- **Done on an upcoming reminder.** In the Calendar a reminder that was
  still to come could only be deleted. It now has a Done button: the
  entry moves to the Done section, stays there as a record, and does not
  remind any more. A repeating reminder keeps Stop instead — Done on it
  appears, as before, when an occurrence is due.

### Changed

- **Auto is the default in Telegram.** A Telegram chat is one long
  conversation, so one that began before `/auto` existed stayed on the
  fast model until someone typed `/auto`. A chat without a model setting
  now goes to auto with its next message; a chat where somebody chose a
  model with `/fast`, `/high`, `/uncensored` or `/online` keeps it.

Tried in a demo build on the Mac; Windows and Linux have not been tried
yet.

## [0.2.162] — 2026-12-07

### Added

- **`/auto`: KinAI picks the model for each message.** With the fast and
  the high model both set up, a conversation on auto answers everyday
  questions with the fast model and moves to the high one when a message
  needs working out: maths, a comparison, a plan, code, a long text, an
  attached file, or when you write "think" or "step by step". After such
  a message the next three stay on high, then it returns to fast. The
  choice is made by rules, not by another model call, so nothing gets
  slower. New conversations start on auto; a conversation you already
  have keeps answering with the fast model until you type `/auto` in it.
  The badge under each answer shows which model answered
  ("auto → …"), and `/fast` or `/high` sets one model for the
  conversation. Auto never picks the uncensored or the online model.

### Changed

- **`/balanced` is now called `/high`** — in the model menu, the label in
  the message box, the help, Telegram and Settings — because that is what
  the slot is for: a model that thinks longer. `/balanced` keeps working,
  and nothing in the configuration changes.
- **An alarm brings the KinAI window in front.** The red frame blinked,
  but the window with Snooze and Done could sit behind another app. While
  an alarm is on, the window now stays above everything else, on every
  desktop, without taking the keyboard from what you are typing; when the
  alarm ends it is an ordinary window again.

### Fixed

- The label in the message box showed the default model for every
  conversation you reopened, whatever it was really set to. It now shows
  the model that last answered.

### Security

- Updated `cookie` to 0.18.3 and DOMPurify to 3.5.1 (three advisories).

Tried in a demo build and with a test program on the Mac; Windows and
Linux have not been tried yet.

## [0.2.161] — 2026-12-05

### Added

- **An alarm switch on every open reminder.** Until now a reminder could
  only get its alarm when it was created. Now there is a switch — Off,
  Frame, Sound, Both — in the reminder popup, on the reminder's row of
  the Calendar page and in the new alarm list. It changes only how the
  reminder announces itself, not its time. On a reminder that is waiting
  right now it acts at once: Sound starts the ringing, Off ends it
  without answering the reminder. A finished reminder has no switch.
- **The alarm list.** A small arrow at the top right of the chat opens
  the list of all alarm reminders, the latest first, one line each, the
  finished ones struck through. Click a line to see that reminder — its
  full text, when, whether it is still to come, and its switch.
- **Reminders API: change the alarm of a reminder that already exists.**
  `POST /v1/reminders/:id/action` takes the new action `alarm` with
  `"alarm": "frame" | "sound" | "both" | "off"`. A waiting reminder
  reacts within about 20 seconds on every computer showing it.

### Changed

- While a reminder popup is on screen it now looks every 20 seconds
  whether its reminders changed somewhere else, for every reminder and
  not only for alarms. A reminder answered on another device therefore
  also leaves the popup here.
- On a family device the switch needs the family's host to run this
  version; with an older host the device shows the alarm list without
  switches.

Tried on the Mac; Windows and Linux have not been tried yet.

## [0.2.160] — 2026-12-02

### Added

- **Alarm reminders.** A reminder can now be an alarm: when it is due, a
  red frame blinks around every screen, on top of all windows, and an
  alarm tone repeats — one of the two or both. Clicks pass through the
  frame, so you can keep working under it. There is no time limit: it
  goes on until you acknowledge or snooze the reminder, in the popup or
  on another device (it then stops here within about 20 seconds).
  Ask for it in words, typed or spoken through the microphone button —
  "remind me in 40 minutes with an alarm to take the cake out" — or say
  "only blink" or "only sound" for one of the two. Over the reminders
  API it is the new field `"alarm": "frame" | "sound" | "both"`.
  An alarm that comes due while the display is asleep rings at once, and
  the frame is there when the display wakes.
  Tried on the Mac with one screen; Windows and Linux have not been tried
  yet, and on Linux the frame depends on what the desktop allows.
  Telegram shows an alarm reminder as an ordinary reminder message.

### Fixed

- **Spelling help on Windows.** The Windows build of 0.2.159 was never
  released: its test run crashed. All spell checking on Windows now goes
  through one lasting thread.

## [0.2.159] — 2026-11-27

### Added

- **Spelling help in the message box.** A word that looks wrong gets a
  broken red underline. Click the word and a small popup shows the likely
  correct spellings; click one to use it. The X closes the popup and
  leaves the word as it is — it is then not underlined again on that
  device. The word you are typing is left alone until you move on or
  pause for a moment.
  KinAI asks the spell checker that is built into the computer, so
  nothing you type leaves the device and the languages are the ones that
  computer knows. Commands, links, file names and abbreviations are never
  underlined. Works in the chat window and the quick-chat overlay.
  Tried on the Mac; on Windows and Linux it depends on the spell checker
  and dictionaries installed there — without one, nothing is underlined.
- 0.2.158 was an early build of this that was never released: in a short
  sentence with several wrong words it found only one of them.

## [0.2.157] — 2026-11-27

### Fixed

- **The arrow keys no longer lose the message you are writing.** The up
  arrow brings back earlier messages, also while you are writing a new
  one, and the down arrow now always leads back to your own text. This is
  the fix described under 0.2.156, released again under a new number: two
  different builds carried the number 0.2.156, and a device that took the
  first one would not have received the second.
- Good to know: the list of earlier messages starts empty each time KinAI
  is started, so right after an update the up arrow has nothing to show
  until you have sent a message.

## [0.2.156] — 2026-11-27

### Fixed

- **The arrow keys no longer lose the message you are writing.** The up
  arrow brings back earlier messages, also while you are writing a new
  one. Getting back was fragile: after changing or undoing the earlier
  message, the down arrow no longer returned to your own text and it was
  gone. Now the message you are writing is simply the last one in the
  list: the down arrow always leads back to it, and a change you made to
  an earlier message is kept as well until you send. Up walks the list
  when the cursor is at the very start, down when it is at the very end.
  Same in the quick-chat overlay.

## [0.2.155] — 2026-11-25

### Fixed

- **Telegram shows every picture of an answer.** When an answer held
  several pictures, the app showed all of them but Telegram got only the
  first one. Telegram now gets each picture, in the same order, with its
  short description underneath (up to 8 per answer; a picture that is
  linked twice is sent once).

## [0.2.154] — 2026-11-23

### Added

- **`/edit` changes a picture again, step by step.** After `/pic` has
  changed a picture, write `/edit` and what should be different, for
  example `/edit make the crown bigger and make the dress golden`. KinAI
  takes the newest picture in the conversation (the last result, or a
  picture you sent, whichever is newer) and changes that, so nothing has
  to be attached a second time. It works the same in Telegram.
  Every changed picture now ends with one line that says this.
  Each step redraws the picture from the one before, so over many steps
  small details can drift away from the original.

## [0.2.153] — 2026-11-23

### Added

- **`/pic` can change a picture you send.** Attach a picture and write what
  should be different, for example `/pic give the man a birthday crown`,
  and KinAI answers with the changed picture. In Telegram, send the photo
  with the command as its caption. Without a picture, `/pic` makes a new
  one from your words, as before. `/picHQ` works the same way and gives a
  larger result, which takes longer.
  The picture goes to the picture server you set under Settings → Image
  generation and nowhere else; KinAI blanks its copy there when the change
  is done. That server needs the Qwen Image 2.1 Turbo model, its text
  encoder and its VAE installed (the three files ComfyUI's "Qwen Image 2.1
  Turbo: Image edit" template asks for). PNG, JPEG and WebP pictures are
  accepted.

## [0.2.152] — 2026-11-20

### Security

- **The interface is now built with SvelteKit 3.** Four security advisories
  against SvelteKit 2 are fixed only in version 3 (GHSA-3r8g-jcqq-3p5j,
  GHSA-6cf5-gc4q-fm3x, GHSA-pfhg-q3qv-9q6r, GHSA-27mw-82g8-phjj). None of
  them could be used against KinAI: they concern features that run on a web
  server, and KinAI's interface is a set of files inside the app with no
  such server. The move was made anyway, because SvelteKit 2 no longer
  receives every fix. With it come Vite 8, TypeScript 6 and version 4 of the
  static adapter. Nothing in the interface is meant to look or behave
  differently.
- **Smaller security updates.** Three further SvelteKit advisories
  (GHSA-rqp5-r3wg-vg35, GHSA-mw6w-2fmv-pvw3, GHSA-jf9x-2fg2-hx4w) are closed
  by the same move; they were not reachable in KinAI either. Two Rust
  libraries were updated for advisories of their own: rustix 1.1.6
  (GHSA-jh2m-fhpj-3vr7) and quinn-udp 0.5.16 (GHSA-6pp4-4cxf-xf88).

### Changed

- **Building KinAI from source needs Node 22.17 or newer** (it was 20),
  because SvelteKit 3 requires it. `frontend/svelte.config.js` no longer
  exists; its settings moved into `frontend/vite.config.ts`.

## [0.2.151] — 2026-11-12

### Added

- **Family devices install updates by themselves.** Until now a device
  noticed an update by itself, but somebody had to press "Install &
  restart" on the banner. A device whose window nobody opened stayed on the
  old version for hours or days. A device that is connected to a family host now
  installs the update without being asked, once nobody has used it for ten
  minutes and no answer is on its way. On a Mac and on Windows "used" means
  a key or the mouse anywhere on the computer, not only in KinAI, so an
  update never arrives in the middle of other work; on Linux it means
  KinAI's own windows. The banner stays, says that the
  device will take care of it, and its button still installs at once.
  Details:
  - The host only releases a version for this once it is a published
    release. A version that is merely built on the host, which is the state
    a release is in while it is being tested, still needs a person to press
    the button.
  - A device that updated itself while KinAI sat in the tray comes back in
    the tray. If its window was open, the window comes back.
  - Each version is tried once a day at most, so an install that fails
    cannot turn into a device that keeps restarting.
  - A device only does this where the update needs no password: a Mac user
    who may change the Applications folder, a Windows install in the user's
    own folder, a Linux AppImage. Everywhere else the banner works as
    before.
  - The host itself never updates by itself, and neither does a device
    that fell back to GitHub because its host was out of reach.
  - It takes effect from the next release on: a device has to be on this
    version first, and that one install still needs the button.
  - To switch it off on one device, quit KinAI there and set
    `auto_update = false` under `[client]` in its `config.toml`.
- **The host's log says how long a Telegram message took to arrive.** When
  a question sent from Telegram gets no "typing…" dots and a late answer,
  KinAI did not have the message yet, but until now the log could not show
  why. Every message is now logged with its age on arrival (numbers only,
  never who wrote or what). A late one gets a warning that says which case
  it is: Telegram held it back although KinAI was asking the whole time, or
  KinAI was not asking at that moment because it had just started or its
  connection to Telegram was failing.

### Changed

- The note that makes the window come back after "Install & restart" is now
  written before the installer starts. On Windows the installer ends the
  app before the old code got to write it.

## [0.2.150] — 2026-11-12

### Fixed

- **A device the host turns away now says why.** A family computer whose
  invite had run out showed only "Disconnected", with no reason, and tried
  again every two seconds for as long as it ran. The sidebar now says what
  happened in plain words, for example "This device's invite expired on
  15 June 2026", and what to do: ask whoever runs the host for a new invite,
  then choose "Change host" and enter the new code. The same goes for a
  revoked or removed invite and for a paused device. The device shows
  "Connected" only once the host has accepted it, and it retries at most
  every 30 seconds.
- **Creating an invite now says clearly that it worked.** The new invite
  used to appear only as a card further down the page, out of sight, so it
  was easy to create several. A green panel now says the invite was
  created, right where you clicked, with its QR code, its 6-character code
  and its link, and the button only comes back after you press Done.
  Creating a second invite with the same name as an active one asks first.
- **The menu-bar menu shows KinAI's real status.** Its first line said
  "KinAI: starting…" for as long as the app ran. It now shows what the
  icon's tooltip shows: the mode, how many devices are connected and the
  model.

### Changed

- **New invites never expire unless you choose a date.** The date is
  checked every time a device connects, so on that day the device is locked
  out, not just the unused code. The form used to default to 30 days without
  saying so. "Never" is now the default, and with a date chosen the form
  says the device is signed out on that day and needs a new invite. You can
  still revoke any invite at any time.
- The host's log now says which invite was refused and why (never the
  device's name), at most once a minute per device.

## [0.2.149] — 2026-11-09

### Fixed

- **Creating an API key now says clearly that it worked.** Under Manage
  family → Reminder API key, a new key used to appear only as a grey line
  under the button and a new card further down the page, so it was easy to
  create several before noticing. A green panel now says the key was
  created, shows it once with a Copy button, and the button only comes back
  after you press Done. Creating a second key with the same name as an
  active one asks first.

### Security

- **An API key is no longer readable later on the Invites page.** The key's
  card in the list showed a QR code and a join link, and both contained the
  key itself, so anyone opening the page could take it at any time. Key cards
  now only say that the key was shown once, when it was created. Lost one?
  Create a new key and revoke the old one. Family invites are unchanged.
- **Certificate checks for model servers that are not on your network.**
  Some background requests to a model server (the memory helper, the model
  list, the capability and liveness checks) accepted any certificate, and
  they carry the server's API key; the memory helper also sends the
  conversation. On a network that intercepts encrypted traffic, a cloud
  provider's key and the family's words could have been read. These checks
  are now skipped only for servers whose address is clearly local (a home
  network address or a `.local` name), exactly as the chat itself already
  did. Model servers at home that use plain `http` are not affected.
- **Security updates to the parts KinAI is built on.** The secure-connection
  library now rejects certificates from a certificate authority whose keys
  became public, which could otherwise have let someone on the same network
  impersonate a server KinAI talks to. Also updated: the part that cleans up
  answers before they are shown (DOMPurify), the developer server (Vite), and
  the app framework and its updater (Tauri 2.12, updater 2.14), which fixes
  how update packages are unpacked on Windows and a Tauri issue where other
  web views could read the app's internal messages.

## [0.2.148] — 2026-11-08

### Fixed

- **Long chats are summarized again.** When a conversation grows past what
  KinAI keeps word for word, its oldest messages are folded into a running
  summary. For one long chat that had stopped working: the summary model
  (GLM-5.3) does not count words well and wrote two to three times the 350
  words it was asked for, the reply ran into the 2,000-token limit, and the
  fold failed every time (17 times on 7 November), so older parts of that
  chat dropped out of KinAI's view without a summary. The summary now has
  more room, its instructions put the word limit first, and a summary that
  still comes back too long to store whole is condensed once by the same
  model, instead of failing or losing its newest points to the length cut.
  Checked on a copy of that chat: it folds again (154 messages into a
  summary of 700–1,350 tokens, in about 23 s).

## [0.2.147] — 2026-10-20

### Added

- **Video transcripts on any host Mac, with one click.** "What does this
  video say?" used to need a household Linux server running a small
  transcript service, so a family that simply downloads KinAI never had it.
  Settings → Tools → "Set up video transcripts" now does the job on the host
  Mac itself: it downloads the official yt-dlp, checks it against the
  checksum published with that release, and proves it starts before calling
  it installed. Every run happens inside a macOS sandbox that cannot read
  KinAI's own data (conversations, keys, settings), your SSH keys or the
  keychains, and cannot change login items or the app. If the sandbox is
  missing, nothing runs. Finished transcripts are kept, so asking again never
  goes back to YouTube, and yt-dlp updates itself once a day. A household
  transcript service, if you have one, still takes priority.
- **Round video messages and audio files on Telegram are understood too.**
  Until now only a recorded voice message was transcribed. A round video
  message (Telegram's microphone button turns into a camera button when you
  tap it, so this happens by accident) and an audio file, such as a Voice
  Memo, were answered with "I can't listen to voice messages yet", even
  though voice input was on and working. They are now transcribed the same
  way, and the reply says what it heard.

### Changed

- A recording longer than 10 minutes, or bigger than the 20 MB Telegram lets
  a bot download, now gets a reply that says so, instead of a silent wait.
- The log now records which kind of recording arrived on Telegram (never what
  was said), and the thread shows "(round video message)" or "(audio file)"
  instead of always "(voice message)".

## [0.2.146] — 2026-10-14

### Added

- **KinAI keeps answering when the main model is down, and says so.** When
  the main model server is restarting or has crashed, KinAI answers from the
  next model at home and the answer opens with one line saying the backup
  model is answering. If no model at home answers, the message explains how
  to switch to the online model yourself with `/online`. KinAI never does
  that on its own, because your question would then leave the house.
- **Pictures during an outage.** A picture goes to the backup model if that
  model can read pictures. If it cannot, KinAI tells you so plainly instead
  of answering without seeing it.
- **Announce planned maintenance.** A script can now tell the host that a
  model server is being worked on (a new API call, see
  `docs/MAINTENANCE-API.md`). For the time you give, KinAI answers from the
  backup model at once instead of finding out the hard way, and it goes
  back to the server by itself when the time is up. It needs an API key
  from Manage family, and it never touches your settings.

### Changed

- A failed model server is now noticed for all of its models at once, and
  checked again within seconds, so a server that comes back is used again
  quickly.
- The one-line backup notice no longer stacks up when several models are
  skipped, and it is no longer repeated to the model in later questions, so
  it cannot claim the main model is still down after it is back.

## [0.2.145] — 2026-10-12

### Fixed

- **Messages with a curly apostrophe, an umlaut or an emoji are no longer
  lost.** A question like "What’s the weather?" typed on a phone or a Mac, or
  a German one like "Was für ein Tag", could get no answer at all and leave no
  trace: KinAI crashed on that one message before it had read it. Plain
  messages kept working, so it looked as if one particular question was
  broken. Every chat now answers them: Telegram, the app and family devices.

### Changed

- If a message handler ever crashes, the app log now says where it happened
  (never what was typed), so it can no longer go unnoticed.

## [0.2.144] — 2026-10-07

### Fixed

- **"What does this video say?" works again for videos with automatic
  captions.** Many YouTube videos only have the captions YouTube made
  itself, and the transcript service asked YouTube for the wrong copy of
  them. YouTube refused that copy every time, so KinAI said it couldn't
  read the video right now, and asking again later never helped. The
  service now reads the original captions first and only says YouTube is
  busy when no captions came back at all. If your household runs the
  transcript service, copy the new `services/transcriptd.py` to it and
  restart it; the app itself needs nothing.

### Security

- **Security updates for how answers are shown and how KinAI connects.**
  The parts that clean up answers before they appear (DOMPurify), draw
  math (KaTeX) and make KinAI's secure connections (rustls) are updated,
  along with three build tools, to versions that close published security
  advisories. KinAI did not use DOMPurify in the affected way, and math
  looks exactly as before.

## [0.2.143] — 2026-10-02

### Fixed

- **Changing something KinAI remembers no longer erases it.** Ask KinAI to
  update a remembered fact ("my favorite color is now green") and some models
  saved the new value, then "cleaned up" the old spelling of the same note,
  which deleted what they had just saved, while still answering "Done". A fact
  saved in a reply now survives a delete in that same reply, the model is told
  it was kept, and saving and deleting stay correct even when the model does
  both at the same moment.

## [0.2.142] — 2026-10-02

### Fixed

- **Settings → Voice replies no longer freezes.** On a Mac whose voice list
  names the same voice twice, the card could stop half-way: the English voice
  box stayed empty, the German box said "(not installed)", and "Refreshing…"
  spun forever. Each voice is now listed once, so the English and German
  dropdowns fill in and the refresh finishes.

## [0.2.141] — 2026-09-27

### Added

- **Search your reminders.** The Calendar has a search box that finds any
  reminder — the done ones too, so an old one is easy to find and pick up
  again — by its text or by the day it was set for (its date, or "Tomorrow",
  "Fri, Oct 2"…). The groups keep their order while you search; Escape or
  the ✕ clears it.

## [0.2.140] — 2026-09-26

### Changed

- **The Calendar shows what still matters first.** Reminders are now in
  three groups: **Overdue** on top (fired, waiting for Done), then
  **Upcoming** (not due yet), then **Done** at the bottom — and inside
  each group today comes first. Until now the list ran oldest-first with
  done reminders mixed in, so today's reminders ended up under every past
  day. Asking KinAI in chat what your reminders are is unchanged: it lists
  the open ones, soonest first.

## [0.2.139] — 2026-09-26

### Added

- **Delete your own messages.** Every prompt you wrote now has a
  **delete** action next to edit and copy, on the host and on family
  devices. It removes the prompt together with KinAI's reply to it — a
  dialog says so before anything happens, and asks you to confirm. Only
  your own conversations can be touched, and if the
  deleted exchange was already folded into the conversation's running
  summary, that summary is rebuilt without it. One thing to know: a fact
  KinAI already saved to long-term memory from that prompt stays until you
  remove it in Settings → Memory — the confirmation says so.

## [0.2.138] — 2026-09-26

### Fixed

- **Pasting a screenshot works on Linux.** Copying a screenshot (for
  example with the Copy button of KDE's screenshot tool) and pressing
  Ctrl+V in the message box attached nothing on Linux, while text and the
  attach button worked. The web engine the Linux app runs in hands over
  neither a file nor text for an image on the clipboard, so KinAI now
  reads the image from the system clipboard directly and attaches it as
  a PNG — in the chat window and in the overlay. macOS and Windows
  already received the image from the engine and are unchanged.

## [0.2.137] — 2026-09-25

### Fixed

- **Typing keeps up in long conversations.** In a thread with hundreds of
  messages, letters could appear later than they were typed — worst on
  Linux — because the chat window kept every loaded message on the page
  and the browser went over all of them on every keystroke. The window
  now shows the newest 100 messages, with **Show earlier messages** at the
  top to load more; search results and reminders still jump straight to
  older messages. Measured on a 500-message conversation: a keystroke went
  from 6 ms of work to 0.7 ms.
- **"Reconnect now" works when a connection is stuck.** The button was
  only heard in the pause between two connection attempts, so while an
  attempt hung it did nothing and only restarting the app helped. It now
  interrupts the stuck attempt and dials again at once, and an attempt
  gives up after 10 seconds (15 for the host's reply) instead of waiting
  out the operating system's limit of one to two minutes.

### Changed

- The host now notes in its log when each device connects and
  disconnects, with its app version, so a connection problem leaves
  evidence behind.

## [0.2.136] — 2026-09-25

### Fixed

- **Long conversations no longer forget how they started.** KinAI sent
  the model only about the last 6,000 tokens of a conversation, whatever
  context window was set in Settings, and once a thread grew past that it
  dropped the oldest messages in blocks of up to eight with nothing kept —
  a long thread could suddenly be down to its last few messages. Now the
  history grows with the model's context window (a quarter of it, up to
  12,000 tokens), and when a thread outgrows that, the model folds the
  oldest messages into a running summary of the conversation that goes
  along with every message. The summary is written in the background after
  a reply, by the same model that answered, so a conversation on a local
  model is summarized locally.
- **Long threads keep the model server's memory.** Between summaries a
  conversation only ever grows at the end, so the server keeps reusing
  what it has already read and reads just the new messages — measured on
  the household's servers: 275 tokens instead of all ~4,300. Updating the
  summary never makes it re-read KinAI's instructions or tool list.
- **Fact checks produce a verdict again.** With DeepSeek as the checker, a
  check could fail with an error: the model spent its whole answer budget
  thinking and never wrote the verdict. Fact checks now switch that
  thinking off (on DeepSeek and llama.cpp servers), so the verdict is
  always written — in seconds instead of a minute or more.

## [0.2.135] — 2026-09-23

### Changed

- **The uncensored model is called that everywhere now.** 0.2.134
  renamed it in the help, but the model picker still said "Deep — Thinks
  hard", the box you type in still showed `deep:`, and the `/` menu and
  Telegram's command list still offered `/deep`. All of them now say
  **Uncensored**, with a 🔓 instead of the brain, and switching confirms
  "Switched to the uncensored model". Typing `/deep` still works.

## [0.2.134] — 2026-09-23

### Changed

- **The deep model is now called Uncensored.** Switch to it with
  `/uncensored`; `/deep` still works if that is what your fingers know.
  Only the name changed — the model behind it, its settings and every
  existing conversation are exactly as they were.

### Fixed

- **Asking for a link always searches.** "What is the network speed of
  this machine — with a link" is something only the web can answer, but
  KinAI sometimes answered it from memory instead: it picked up a link
  mentioned earlier in the conversation and repeated that earlier
  answer's guess as though it were the official spec. A request for a
  link, a URL or a source now always runs a real search.
- **Telling KinAI a fact twice keeps one fact, not two.** Saying
  something about yourself and later saying it again, worded a little
  differently, could store it twice under two spellings — and KinAI then
  believed both, with no way to tell which was current. Updating a fact
  now replaces the old one, forgetting it removes it completely, and the
  same holds for facts edited in Settings → Memory.
- **Telegram shows it is typing right away.** The "typing…" dots used to
  appear only after a second and a half, so every message looked ignored
  for a moment. They now show within a quarter of a second.

### Security

- **`devalue` updated to 5.9.2** (GHSA-9rgm-9g3h-6x36, Dependabot #26).
  A second copy of the library, pulled in by Svelte, was on a vulnerable
  version. The affected code path was not reachable in KinAI — the app
  ships as static files with no server-side rendering — but the fixed
  version is the only one that ships now.

## [0.2.133] — 2026-09-20

### Fixed

- **You can read a long answer from the beginning while it is still being
  written.** Scrolling up used to work only once an answer had grown to
  several screens; at the start — exactly when you want to catch the first
  lines — it dragged you back down every time. The reason: KinAI asked
  "are you near the bottom?", and three lines into an answer the bottom is
  only a few pixels away even when you have scrolled right to the top, so
  the answer was always yes. It now notices that you *moved* instead of
  measuring where you are, which works at any length. Scroll back to the
  bottom and it resumes following; asking a new question always follows
  again.

## [0.2.132] — 2026-09-17

### Fixed

- **"Install and restart" brings the app back where you can see it.** It
  did restart — it just came back invisible, into the menu bar, so from
  the outside KinAI closed and never returned. The relaunch re-runs KinAI
  with the arguments it was originally started with, and a copy that macOS
  started at login carries a flag meaning "stay in the background"; the
  new copy read that flag and stayed hidden. You pressed a button that
  says restart, so now it shows itself whatever that flag says. If this
  caught you, nothing was broken — the new version was already installed
  and opening KinAI again was enough.
- **A device's code, link and QR are on the screen with the device.**
  Manage family lists everyone who can reach the household, but re-reading
  the 6-character code for a device already on that list meant going to
  the Invites page, reached by a button marked **+ Invite** — the page for
  making new ones. Each row now shows when its invite expires, and a
  **Show code** button opens that device's code, join link and QR right
  there, for setting it up a second time or on another device. **+ Invite**
  is for new invitations, which is what it says.
- **Only revoked invites are put away, not expired ones.** The Invites
  page's new filter hid both — and hiding a row takes its QR, code, link
  and expiry date with it. An expired invite is still a record of who had
  what. Revoking is a decision you made about a device; expiring is time
  passing. The button now says what it does: **Show revoked** /
  **Hide revoked**.

## [0.2.131] — 2026-09-17

### Added

- **Rename a device on the Invites page.** The name beside an invite is
  your own note about whose device it is, and until now it was fixed the
  moment you created the invite — a phone that changed hands kept the old
  name for good. The pencil beside the name edits it. Nothing about the
  credential changes: the code, the link and the QR are untouched, so one
  already scanned or stuck on the fridge keeps working. The new name also
  reaches the name shown on a reported answer — from that device's next
  connection — which used to keep repeating whatever the device was
  called on the day it joined.
- **The Invites page opens on what still works.** Revoked and expired
  codes are kept for about a week as a record, and after a while they
  were most of what the page showed. They are one click away under
  **Show all**, and a line under the list says how many are hidden and
  whether they were revoked or expired. Reminder API keys stay in the
  list — they are live credentials and the Revoke button is here — but
  they are labelled as keys now, rather than looking like somebody's
  device. An invite whose expiry date cannot be read says so instead of
  showing "Invalid Date".

## [0.2.130] — 2026-09-15

### Fixed

- **Snoozing a repeating reminder now actually snoozes it.** Press "10 min"
  on a daily reminder and the card came straight back — the host marked
  the row "due" again the moment it was pushed away, so the popup, the
  Calendar's "due now" badge and KinAI's own list all disagreed with what
  you had just asked for. Escape on the popup is a ten-minute snooze, so a
  reflex keypress on a repeating reminder was the most likely way to hit
  it. A snoozed repeat now behaves exactly like a snoozed one-off: gone
  until the time you chose, back when it arrives, and the series itself
  is untouched — tomorrow's occurrence is still tomorrow's.
- **A repeating reminder can be stopped from the Calendar while it is
  snoozed.** The Stop button used to appear only while the reminder was
  due; between pokes the row offered nothing but Delete, whose warning
  does not mention that every future occurrence goes with it.

## [0.2.129] — 2026-09-14

### Fixed

- **The log no longer records what the family was reading or asking, even
  when something failed.** 0.2.126 stopped KinAI writing a tool's input
  into its log. The failure line was the gap: a page that refused to load
  wrote its full address, and a web search that timed out wrote the
  question itself — percent-encoded inside the address of the search
  engine, courtesy of the HTTP library's own error text, on a path no
  reader of this code would have found. Both are gone. Failures still say
  what went wrong — the status code, "timed out", which fallback failed —
  and never what was being looked up.
- **The same rule now covers every other line the host writes about
  itself.** An image search that fell back to Wikimedia logged the picture
  request; a fact-check that failed logged its query; a PDF that would not
  parse logged its filename; a saved memory that failed logged its label;
  a reported answer logged the reporter's name; and the network
  announcement logged the family's name. Each now records that the thing
  happened, and nothing about whom or what.
- **Error text from upstream services is capped before it is kept.** Some
  model servers echo the request back inside a 400 error; that could have
  put a prompt into the log wholesale. Three hundred characters is enough
  to see what broke.
- **A memory that failed to save no longer lands in the log on its way
  out.** When the model's list of things worth remembering came back as
  almost-valid JSON — a stray comma is enough — the whole list was written
  into the error, facts and all. The error now says how long it was.

## [0.2.128] — 2026-09-13

### Changed

- **The reminder card counts the ones behind it, and lets you look.** Open
  KinAI after five went off and the card now says "1 of 5", with arrows to
  move through them — the left and right keys work too. Reading is not
  deciding: moving between them changes nothing, and Escape still snoozes
  the one you are looking at for ten minutes. Before this, the only sign
  there were more was a grey line so faint it was easy to miss, and it was
  hidden altogether whenever the reminder was late — which is always the
  case for anything that went off before you opened the app. The only way
  to see the second one was to deal with the first.

### Fixed

- **A reminder already handled somewhere else no longer sits in the pile.**
  One dealt with on the Calendar page, over Telegram, or on another device
  stayed in the popup queue until you acted on it again — and acting on it
  showed you an error, because the host had already moved on.
- **A repeating reminder shows today's day, not tomorrow's.** While this
  morning's occurrence was still on screen, the card read the day from the
  next one, so a 7am daily reminder announced itself as "07:00 tomorrow".

## [0.2.127] — 2026-09-12

### Fixed

- **A long video is read to the end.** Ask KinAI about a YouTube video and
  it fetched the whole transcript — then passed the model only the first
  8,000 characters of it, roughly nine minutes of talking, and dropped the
  rest. It said so honestly ("I could only analyse the first ten minutes"),
  which is why this went unnoticed for a week: the answers were labelled,
  just thin. A transcript now travels whole, up to the same length the
  transcript reader itself allows. Nothing was ever wrong with the video,
  the captions, or the model.
- **The log now says when an answer was built on a shortened result**, and
  which limit shortened it. That warning existed but had never once fired
  on this host: a result cut by a tool's own ceiling reported itself as
  untouched, so the one line that would have shown the problem above was
  silent by construction.
- **A shortened result no longer blames the conversation's length when the
  conversation is short.** Both the log and the note handed to the model
  said "to fit the model's context" whatever the reason — so with the
  window nearly empty the model could still tell you the conversation had
  got too long, and suggest you start a new one for no reason.

## [0.2.126] — 2026-09-11

### Fixed

- **KinAI no longer writes your words into its own log.** Every time it
  used a tool it recorded the first part of what it was given — so the log
  file on the host had been quietly collecting the text of reminders you
  set and questions you asked it to look up, in plain text, for as long as
  those files are kept. It now records only that a tool ran, which one, and
  how long it took. Older log files still contain what was already written;
  this stops new ones. They live in `~/.kinai/logs` if you want to clear
  them out.
- **Calendar sits at the top of the menu**, above the host's own settings
  pages. It is the entry every family member has, and the only one that
  tells you something is waiting.

### Changed

- The reminder API added in 0.2.125 is now documented — how to create a
  key, what it can and cannot reach, and what each refusal means. The host
  guide's section on managing your family also describes Pause and
  Disconnect properly, rather than the single button it used to have.

## [0.2.125] — 2026-09-11

### Added

- **Reminders can repeat.** "Remind me every weekday at eight to take the
  pills." Daily, every weekday, weekly or monthly — ask in your own words.
  A repeating reminder keeps its clock time even when the clocks change,
  so nine in the morning stays nine in the morning through spring and
  autumn. **Done** handles the one in front of you and the next one is
  already waiting; **Stop repeating** is a separate button, because
  finishing today's is not the same as never wanting it again. Snoozing
  moves only the one you snoozed — tomorrow's stays where it was. If KinAI
  was switched off for three days you get one reminder, not three.
- **A way for a program to add a reminder.** Until now the only way in was
  to ask, which means KinAI had to understand you first. A script, a
  scheduled job on the Mac, or a phone Shortcut can now add one directly.
  Create a key on the Invites page; it can write reminders to your own
  calendar and nothing else — it cannot open a chat, read anyone's
  messages, or write to another family member's calendar.
- **Pause, next to Disconnect.** Two buttons instead of one, because
  stopping a device for the afternoon and removing someone are different
  things. **Pause** keeps a device out until you let it back in, and the
  invite still works when you do. **Disconnect** ends the session and
  revokes the code, so coming back needs a new invite — the confirmation
  now says so, because it cannot be undone.

### Fixed

- **Disconnect now actually disconnects.** It told the device its access
  had been revoked, removed it from Manage family, and stopped its
  reminders — but left the connection open, so the person could carry on
  chatting.
- **Manage family shows everyone who can reach your household**, not only
  the devices switched on at that moment. Someone whose laptop is shut used
  to be missing from the one page you would go to to look for them, and
  Disconnect could not reach them at all. Each row now says whether it is
  connected, paused, or simply not on right now. Invite codes are no longer
  printed on that page: they are working keys, and that page gets
  photographed.
- **The progress bar during an update was stuck near zero.** It was
  measuring each piece of the download against the whole file instead of
  adding them up, so it never climbed.
- **Downloading an update no longer uses a gigabyte of memory on the
  host.** Files were being held in memory whole; several devices updating
  at once could have taken the household's KinAI down.

### Security

- **Invite codes can no longer be guessed at speed, or in silence.** The
  address that turns a six-character code into a key was unlimited and left
  no trace, so a device already on your network could try codes for as long
  as it liked and nobody would know. It is now limited per device and every
  refusal is written to the log.
- **KinAI no longer tells the network who is home.** Anything on your
  network could ask how many family devices were connected, over and over,
  and read the household's comings and goings from the answer. It also kept
  giving out the family name after you had turned off the setting that
  advertises it.
- **An invite with an unreadable expiry date is now refused** rather than
  treated as never expiring.

## [0.2.124] — 2026-09-10

### Changed

- **The rules about when a reminder may be set now live in one place.**
  Asking KinAI was the only checked way into your calendar: the rules that
  refuse a time already gone, a date more than a year out, or text longer
  than about a hundred words were written into the chat tool itself, and
  anything else writing a reminder skipped every one of them. They have
  moved somewhere every way of adding a reminder has to pass through —
  which is the groundwork for letting a program set one later without that
  route being the careless one. Nothing about asking KinAI changes: the
  same requests work, and the same refusals come back word for word.
- **KinAI checking for an update no longer counts as a download.** Every
  install asked the releases page for the update file, and each of those
  asks was recorded as somebody downloading the release — about two thirds
  of the downloads this project has ever counted were copies of KinAI
  checking in with themselves. The check now reads a plain file kept to one
  side, so a download means an install that genuinely updated. Updates
  themselves arrive exactly as before.

## [0.2.123] — 2026-09-10

### Fixed

- **"Remind me about your last answer" now keeps the answer.** It used to
  save a label — "review the last response about X" — which tells you
  nothing hours later when it pops up. KinAI now writes what was actually
  said, and the reminder keeps the conversation it came from: both the
  popup and the Calendar offer **Open the conversation**, which takes you
  back to the exact point in the chat. This works for anything you point
  at rather than spell out, including "remind me about that".

## [0.2.122] — 2026-09-10

### Changed

- **The reminder popup was rebuilt.** The time it was set for now sits at
  the top next to the bell, with a badge saying how late it is that keeps
  counting while the popup is open, so a glance answers "when was this
  for?". The reminder itself is the largest thing on the card. The three
  snooze choices share one control instead of competing with the main
  button, which is now simply **Done**.
- **Reminders can hold a lot more.** The limit went from about thirty
  words to about a hundred, so you can ask to be reminded of something
  with the detail attached rather than a keyword. Anything past a few
  lines folds behind a "Show more" so the popup never grows taller than
  the window it interrupts.
- **A web address in a reminder is now a link you can tap.** It gets its
  own row, shortened in the middle so you can still see which site it
  goes to and what kind of file it is, and it opens in your normal
  browser. Reminders with several links show the first two.

## [0.2.121] — 2026-09-10

### Fixed

- **Links sent to Telegram no longer arrive broken.** If a web address
  contained an underscore — and plenty of PDFs and reports do — KinAI
  deleted every one of them on the way out, so the link it had just found
  for you led nowhere. One report's filename lost six. Addresses are now
  passed through to Telegram exactly as found, including the underscores,
  and the bold or italic markers a reply wraps around a link are still
  tidied away, even when the link ends a sentence. The same fix means
  ordinary words with underscores in them, like file names and settings,
  arrive intact rather than run together.

## [0.2.120] — 2026-09-09

### Added

- **Reminders.** Ask KinAI "remind me tomorrow at 9 to return the library
  book" or "remind me in twenty minutes about that" and it sets a reminder
  — in your own time zone, and about the thing you were actually
  discussing. When it's due, a popup appears in KinAI on your devices with
  **Acknowledge**, **Snooze 10 min**, **Snooze 1 h** and **Tomorrow 9:00**,
  a system notification goes out, and a message reaches your Telegram chat
  if you've paired it. A new **Calendar** entry in the side menu lists every
  reminder by day with the same buttons and a delete. Each family member has
  their own calendar; nobody sees anyone else's. A reminder that came due
  while a device was closed pops up on its next launch. Not in yet: repeats,
  and acknowledging straight from Telegram. The first reminder asks your
  system for permission to show notifications.

### Fixed

- **A malformed PDF can no longer take the host down.** The PDF reader had a
  flaw where a small file with deeply nested contents crashed the process —
  and KinAI reads PDFs both from your attachments and from pages it opens
  while researching. Updated to a fixed version, along with security patches
  to several other libraries the app is built on.

## [0.2.119] — 2026-09-09

### Fixed

- **A follow-up about a photo you just sent no longer answers blind.**
  After a photo, the next messages ("Continue", "can you do it?") were
  built from a stored copy of the conversation in which every picture had
  been replaced by a placeholder called "omitted" — so KinAI truthfully
  reported that the image had been omitted. The most recent photo now
  rides along for the next three exchanges; older pictures still stay out
  to keep requests small.
- **A photo whose caption needs a lookup now gets one.** When the model
  you are talking to cannot see images, the photo goes to the household's
  vision model. That path ran without tools, so a caption like "find where
  this comes from" ended after the model announced a search it could not
  make. When the vision model is one of the household's own chat models,
  its tools now stay available on photo turns and their follow-ups.

## [0.2.118] — 2026-09-06

### Fixed

- **A follow-up sent while KinAI is still answering no longer gets the
  previous question's answer.** On Telegram, every incoming message runs
  in its own task so one slow reply cannot stall everyone else — but that
  also let two messages from the same chat run at once. The second one
  built its view of the conversation before the first had been answered,
  saw an unanswered question followed by a new one, and answered the old
  one again. Found during a release test: a question sent thirty seconds
  into a slow answer came back with the earlier answer repeated. Turns in
  one chat now run strictly in order, so a follow-up always sees the reply
  it is following up on; other family members' chats are unaffected.

### Changed

- **Nothing of the household's is in the public source any more.** An audit
  of the repository found pieces of real family text that had been used as
  worked examples — a few first messages as test fixtures, one search
  query as a changelog example, first names and a device name in comments,
  internal ids, and the household's own network addresses. None of it was a
  credential, and none of it was a log; it was still their words in a
  public place. Every fixture is now an invented string of the same shape,
  comments name the pattern instead of the person, and addresses are
  documentation examples. No behaviour changes.

- **A privacy guard now stands between this repository and GitHub.**
  `scripts/privacy-guard.sh` refuses any commit, commit message, or push
  that contains a secret, a pasted log line, an email address, or anything
  on a household denylist that lives outside the repository and is never
  committed. It is wired into git's `pre-commit`, `commit-msg` and
  `pre-push` hooks on the host. Matching runs in Python rather than
  `grep`, because BSD `grep` silently rejected one pattern during testing
  and would have let a token through.

## [0.2.117] — 2026-09-06

### Fixed

- **The bot token stops being written into KinAI's log.** The secret that
  controls the family's Telegram bot was being copied into
  `~/.kinai/logs/` every time a call to Telegram failed. 0.2.116 fixed the
  one place that was known about — the check KinAI makes at startup — but
  that turned out to be the rarest of them. The message-fetching loop runs
  every thirty seconds all day, and it was the source of most of the
  copies actually found on disk: five of the last eight daily log files
  had the token in them.

  The reason is easy to miss. Telegram's web address contains the token
  itself, so any failure that quotes the address it was trying to reach —
  a dropped connection, a timeout, a photo that wouldn't download —
  quotes the secret along with it. Rather than remembering to strip it at
  each of the twenty-odd places that report such a failure, KinAI now
  strips it once, at the point where any Telegram failure is first
  created. Nothing downstream can leak it by forgetting, including the
  error text Settings → Telegram → Test shows on screen. The messages
  themselves are unchanged and still say what went wrong.

### Security

- **Existing log files still contain the token, and so does this
  project's public history.** This release stops new copies; it cannot
  remove the ones already written. Anyone who has had a copy of those
  files — or of the source, where 0.2.116 checked a real token in as test
  data — can control the bot. Regenerate the token with @BotFather and
  paste the new one into Settings → Telegram; the old one stops working
  the moment you do.

## [0.2.116] — 2026-09-05

### Fixed

- **Telegram no longer goes quiet after a restart.** KinAI checks in with
  Telegram once when it starts, to confirm the bot token and learn the
  bot's name. If that single check failed — a momentary network hiccup was
  enough — KinAI gave up on Telegram entirely and never tried again. The
  app looked perfectly healthy: the window worked, the family's computers
  worked, and messages sent from phones simply vanished. That happened
  today: one dropped connection during a restart left the household with
  no Telegram for sixteen minutes, and the only reason anyone found out is
  that someone said "KinAI doesn't answer".

  KinAI now keeps trying, waiting a little longer between attempts, until
  it gets through. This most likely also fixes the case nobody had pinned
  down before: when the Mac starts KinAI at login, the app can be ready
  before the network is, which is the same failed check and the same
  silence.

  A genuinely wrong token is different — no amount of retrying fixes that
  — so KinAI still stops for one, and Settings → Telegram → Test remains
  where a bad token is reported.

  Two smaller things fixed alongside, both found by reviewing the change
  before shipping it. The bot token — the secret that controls the family
  bot — was being written into KinAI's log file when this check failed; it
  no longer is. And if KinAI ever does end up stuck waiting, the log now
  says so in plain words instead of staying silent, which is exactly what
  made today's outage so hard to notice.

## [0.2.115] — 2026-09-05

### Fixed

- **Replies with a picture no longer flicker while they're being written.**
  As soon as a photo appeared in an answer, the window strobed — "like an
  old damaged TV", in the words of the person who hit it. While a reply is
  streaming, KinAI re-draws it from scratch on every word that arrives.
  That is invisible for text, but it meant each picture was thrown away and
  rebuilt dozens of times a second, and a picture that has just been
  rebuilt has no size and nothing to show yet — so it collapsed to nothing
  and sprang back, over and over, dragging the rest of the conversation up
  and down with it. KinAI now keeps a picture it has already loaded instead
  of rebuilding it, and redraws at most once per frame rather than once per
  word. The text still appears as it is written; the picture simply stays
  put.

  This was never new. It has been in the streaming code all along and
  nobody could see it, because image search had been returning no pictures
  for months — fixing that in 0.2.114 is what made it visible. Both the
  main window and the quick overlay are fixed.

  Redrawing less often also removes a real cost: every word used to re-run
  the full formatting pass over the whole answer so far, which on a fast
  local model left the app fighting itself to keep up.

## [0.2.114] — 2026-09-05

### Fixed

- **Asking for a picture returns pictures again.** "Find a photo of
  a film director" came back with nothing found and a suggestion to try
  Google Images — and it had been doing that for every picture request,
  of anyone or anything. The image search asks Exa to attach each result
  page's main photo, and Exa quietly stopped honouring the way KinAI was
  asking: it kept answering normally and simply left the photo out, so
  KinAI filtered away every result and truthfully reported finding none.
  Nothing failed, nothing was logged as an error, and the host's own
  record showed the search *succeeding* — which is why this survived
  unnoticed until someone asked for a photo of a person. KinAI now asks
  the way Exa still honours, and pictures come back: verified for a film
  director, a musician, a landmark asked for in German, and a red panda.

  Two further changes so the same silence cannot repeat. If Exa returns
  no pictures at all — a future API change, an empty result, or credits
  running out — KinAI now falls back to Wikimedia Commons instead of
  giving up, the same free source it already uses when the household runs
  DuckDuckGo or SearXNG. And the "I couldn't find any pictures" reply is
  now recognised as a past failure rather than a standing fact, so it
  stops being repeated in that conversation once pictures work again —
  the same protection added for search outages and video transcripts.

## [0.2.113] — 2026-09-04

### Added

- **KinAI can tell you what a video says.** Share a YouTube link and ask
  what it's about, and KinAI reads the captions instead of guessing from
  the title. Optional and off by default: it works only if the household
  runs the small transcript service (`services/transcriptd.py`, one file,
  no dependencies beyond yt-dlp) and pastes its address into Settings →
  Tools. Nothing leaves the house — the service runs on your own
  hardware, like SearXNG, and KinAI never runs third-party code itself.
  Transcripts are cached forever, so asking about the same video twice is
  instant.

  Honest limits, which KinAI states rather than papering over: captions
  are auto-generated so wording is imperfect and there are no speaker
  names; not every video has them; and YouTube changes periodically break
  the underlying tool, at which point new videos fail until it is updated
  (cached ones keep working). See `docs/TRANSCRIPT-SERVICE.md`.

## [0.2.112] — 2026-09-04

### Fixed

- **Links to sites that build their page in the browser now come back with
  something useful.** Pasting a YouTube link returned "the page only
  returned YouTube's standard footer" — the video's title was in the page
  the whole time, in the `<head>`, which KinAI stripped away along with
  the stylesheets and scripts. That was right for articles and wrong for
  everything else: on a JavaScript site the head *is* the content. KinAI
  now lifts the page's own title and description before discarding the
  rest, so that same link comes back as "Nvidia's RELEASING A New Flagship
  Gaming GPU!" instead of a list of footer links. This helps well beyond
  YouTube — news sites, social posts and shop pages all put their summary
  in exactly those tags. KinAI still cannot watch a video or read its
  captions; it can now tell you what the video is.

## [0.2.111] — 2026-09-03

### Fixed

- **Conversations on family devices are named after the topic again, not
  the device.** On a phone or laptop nearly every conversation in the
  sidebar was titled with the device's own name — over and over —
  while the same app on the host named them properly. Measured across the
  household: 1 of 133 conversations started on a family device ever got a
  real title, against 26 of 47 on the host. The cause is that a client's
  conversation only reaches the host when its first message arrives, so
  the rename the app sends a moment earlier lands on a conversation the
  host has not heard of yet and is quietly dropped; the host then created
  the row named after whoever sent it, and never renamed it. The host now
  takes the title from the message itself, using the same rules the app
  uses, so both agree. Existing conversations are repaired on first
  launch: 57 of them get their topic back, taken from the message that
  started them. Conversations you renamed by hand are left exactly as
  you named them, and so are the Telegram ones.

## [0.2.110] — 2026-09-02

### Security

- **Dependency patch pass — every open Dependabot alert and `pnpm audit`
  finding cleared, all patch-level.** The one that mattered is
  DOMPurify 3.4.12 → 3.4.14: it is the sanitiser for everything KinAI
  renders as HTML, which since 0.2.107 includes text the model quotes
  from fetched web pages. The specific advisory (IN_PLACE hook removal)
  was not on a code path KinAI uses, but one patch behind is the wrong
  place for that library to be. The rest were unreachable in the shipped
  app and fixed to keep the alert count honest: quinn-proto (in
  Cargo.lock only, never compiled), SvelteKit's Accept-header ReDoS (the
  app is prerendered with `ssr = false`, so that server code never runs),
  and nanoid / browserslist / cookie / postcss-selector-parser (build
  tooling). Transitive ones are pinned via `pnpm.overrides`; tailwind was
  deliberately left on 3.x.

## [0.2.109] — 2026-09-01

### Fixed

- **The "what I'm doing" status line now appears in the main chat window
  too.** 0.2.108 wired it into Telegram and the Quick Chat overlay but
  missed the main desktop window — the surface most people actually use —
  which kept showing a bare "Thinking…" through a 30-second research
  turn. Found by driving the real app rather than the test harness: the
  tool pill was visible while the label still said "Thinking…". The same
  pass fixed a double ellipsis, since the dots component appends its own
  and the phrases already carry one for Telegram.

## [0.2.108] — 2026-09-01

### Added

- **KinAI now says what it is doing while you wait.** A research turn can
  spend half a minute on searches before its first word, and until now
  that looked identical to a hung app — the phone showed only "typing…"
  and the desktop showed a raw tool id ("web search"). Both surfaces now
  show a varied, human status line: "Looking into it…", "Checking a few
  sources…", "Reading the document…". On Telegram the line appears in a
  bubble that is then edited into the answer, so nothing is left behind
  next to the reply. The wording always matches the tool that is really
  running — a search never claims to be reading a document — and a shared
  rotation means the parallel batch of searches one turn fires reads as
  three different lines instead of the same one three times.

## [0.2.107] — 2026-09-01

### Added

- **KinAI now knows which models it is running.** Asked which model it
  was, it had nothing to go on and guessed from training data — and on
  1 September it saved its guess to permanent memory ("Balanced:
  Laguna-XS-2", a model this house has never run), so the wrong answer
  was then fed back to it every turn as a stored fact. The system prompt
  now carries a roster built from the host's configuration on every
  turn: which slot is answering, every configured slot and its model,
  and which of them are local versus the paid cloud endpoint. Swap a
  model in Settings and the next message already knows — nothing to
  refresh, nothing to remember. The model is explicitly told never to
  save model names, and that this list outranks any stored fact. When
  slot failover moves a turn to a different model, the roster is
  retargeted so KinAI names the model that actually answered.

### Fixed

- **KinAI no longer claims "the search backend is down" long after it
  came back.** During the Exa-credits outage KinAI correctly told the
  family its search had come up empty — but that sentence then lived in
  the thread, and the model kept repeating it as a standing fact. On
  1 September it answered a bare "Test" with "I'm still not able to pull
  live web data since the search backend is down", hours after credits
  were restored, without attempting a single search. The existing
  poisoned-history guard only recognised claims about lacking *internet
  access*, never claims that the *search backend* had failed, so no
  correction was ever injected. Those phrasings are now recognised and
  answered with a correction that says the outage may have been real but
  is not a standing fact — never report search as down unless a call in
  the current turn actually failed.
- **The model no longer describes things the search did not confirm.** A
  12-question audit run through the real pipeline found every fabrication
  happening *after* a search: asked about an invented novel, treaty,
  study and letter, the deep model searched, got results corroborating
  none of them, and described all four anyway — inventing a verbatim
  Tesla quotation complete with a translator and museum archive that do
  not exist. The grounding note already said "if the results do not
  answer the question, say the search came up short", which does not
  cover results that arrive and simply confirm nothing. It now names
  that case explicitly and forbids presenting words as a quotation
  unless they appear in the results. Measured on the deep model: 9/12
  correct before, 11/12 after.
- **Live-list pages (trending topics, rankings, leaderboards) can now be
  answered.** These are JavaScript dashboards, so neither search snippets
  nor a plain page fetch contain the actual entries — "look up the latest
  Google trends" came back empty-handed. `fetch_page` reads XML/RSS, and
  the model is now told to reach for a site's feed when the page itself
  is a dashboard.

### Added

- **KinAI can now read links — including PDFs.** A new `fetch_page`
  tool downloads a URL the user gives (or one found in search results)
  and returns its readable text: web pages are stripped to prose, and
  online PDF papers/reports get full text extraction through the same
  parser that chat attachments use. Until now a linked 50-page paper
  reached the model as three search-snippet sentences — it honestly
  answered "I can't open PDF files". Enabled with the Web search
  toggle (same privacy surface).

  Safety, after an adversarial review of the first draft found real
  holes in it: only public http/https URLs are fetched; private and
  internal addresses are refused before any request, including the IPv6
  forms that merely wrap an IPv4 address (`::ffff:192.168.1.210` reached
  the family's own model servers in the first draft); every redirect hop
  is re-checked and the vetted DNS answer is pinned against rebinding;
  a fetched page is handed to the model fenced and labelled as untrusted
  data, so a page cannot instruct it to leak the conversation; and PDF
  parsing runs one-at-a-time under a timeout, since a crafted PDF can
  otherwise allocate gigabytes. The same review caught the feature
  under-delivering: the pipeline's per-result ceiling was cutting fetched
  documents to their first two pages, so a "full text" fetch reached the
  model as roughly 4% of the paper.

## [0.2.106] — 2026-08-31

### Fixed

- **Raw tool-call syntax can no longer appear as an answer.** Under
  round pressure a model sometimes writes its tool-call markup into the
  visible reply instead of calling the tool — a hallucination audit
  caught the deep slot doing exactly that. The syntax is now stripped
  from every final answer; when nothing substantive remains, an honest
  note explains it was a model quirk and a retry usually works.
- **Search keeps falling back when your own SearXNG comes up empty.**
  With Exa out of credits and SearXNG blocked by its upstream engines,
  a zero-result answer was treated as a rescue and the chain stopped —
  the family saw "no results" while DuckDuckGo and Wikipedia still
  worked. An empty SearXNG answer now continues down the chain.
- **Answers can no longer trail off mid-search.** A model that spent
  every tool round narrating ("let me look deeper…") without concluding
  used to just stop there. The turn now ends with a forced conclusion
  round: state the answer from the results found, or say plainly that
  they didn't settle the question.

## [0.2.105] — 2026-08-31

### Changed

- **Research questions got dramatically faster.** A question that needs
  several web searches used to run them one after another — 3–8
  searches at 4–15 seconds each meant one family member waited nearly
  five minutes for a first word. Searches in the same round now run in
  parallel (capped, with rate-limit jitter and one-at-a-time scraping
  so free search engines aren't spooked), so the wait is roughly the
  slowest single search instead of the sum of all of them. Memory
  writes still happen strictly in order, and the tool activity display
  now shows each call finishing as it actually finishes.

### Fixed

- **The file-drop highlight no longer flickers or sticks.** The
  composer's drop ring now follows the drag directly and fades the
  moment the drag leaves the window. Outside the chat, the cursor no
  longer advertises a drop that would do nothing.

## [0.2.104] — 2026-08-27

### Fixed

- **Image questions can search the web again.** 0.2.103's native image
  path removed all tools from image turns, so "here's a screenshot — is
  this real?" left the model wanting to search with nothing to search
  with: it wrote tool-call syntax into its visible reply and then claimed
  KinAI had no web access. The model handles tools on image turns
  cleanly (verified), so image turns keep the full toolset now — only
  *forced* search stays off, so a question-shaped photo caption can't
  drag the turn into a mandatory search round. The external Vision
  endpoint stays tool-free but is now told so, with instructions to
  point the user at a text follow-up instead of inventing tool syntax.
- **The menu-bar icon matches the system.** The tray icon rendered in
  KinAI teal while every neighbor was a white template glyph. On macOS
  it is now a proper template image — monochrome, tinted by the system
  to match light/dark menu bars like every other icon. Windows and
  Linux keep the colored icon: template tinting is a macOS concept, and
  a black glyph on a dark taskbar would be invisible.
- **Dropping a file outside the composer no longer hijacks the app.** A
  drag-and-drop that missed the message box — landing on the chat history
  instead — fell through to the webview's default behavior, which
  *navigates* to whatever was dropped: the whole KinAI window turned into
  the dropped file or web page, and only a restart brought the app back.
  Drops are now swallowed everywhere, and a file dropped anywhere in the
  chat — message list included — simply attaches, exactly as if it had
  been dropped on the composer.

## [0.2.103] — 2026-08-23

### Added

- **Models that can see answer image questions themselves.** KinAI used
  to decide "can this model see?" from a list of known model names, so a
  local model with a vision projector loaded (like the fast slot's
  Qwen3.8) was treated as blind and every image detoured through the
  Vision endpoint. Now KinAI asks a llama.cpp server directly whether it
  has a projector loaded, and each model card in Settings gets an "Image
  recognition" choice: Auto (ask the server — the new default), This
  model handles images itself, or Route images to the Vision endpoint
  (the old behavior). Cloud models keep using the name list under Auto.

### Fixed

- **The model-mismatch warning no longer cries wolf over file paths.** A
  llama.cpp server started without an alias reports its model as the full
  path on its own disk (`C:\models\Foo.gguf`); Settings compared that
  string to the configured `Foo.gguf` and warned about a mismatch that
  wasn't one. Ids are now compared by filename.

- **Fresh search results now outrank the model's memory.** Asked for live
  data, a model could run the search, get the right answer back, and still
  reply from its stale training data (one slot named Apple as QQQ's top
  holding straight over a result saying NVIDIA). Search results now carry
  an explicit instruction that they win over anything the model remembers.
- **Search falls back instead of failing when Exa doesn't respond.** A
  timed-out Exa call used to retry once and then give up, leaving the
  model to answer a live-data question with no data. Any Exa failure now
  falls back to your own SearXNG, then to the free public engines
  (DuckDuckGo, then Wikipedia), and the reply says which engine answered.
  This widens the existing "fall back" switch in Settings — previously it
  covered only exhausted credits and rejected keys, and only your own
  SearXNG; turn it off if a failed Exa search should stay failed.

## [0.2.102] — 2026-08-19

### Changed

- **Long conversations stay fast for everyone.** The speed-up in 0.2.101
  helped most when the same person kept chatting; the moment another
  family member spoke, the model had to re-read the first person's whole
  conversation again. KinAI now sends a bounded slice of recent history
  (roughly the last 25–40 turns) instead of everything it can fit, and
  moves that window in occasional steps rather than every turn — so
  switching between family members costs far less, and follow-ups stay
  as fast as 0.2.101 made them. Older parts of a conversation still
  reach the model through its saved notes.

### Fixed

- **A failed answer no longer confuses the next question.** When a turn
  ended in an error, the unanswered question stayed in the conversation
  and the model would answer *it* instead of what you asked next. Those
  orphaned questions are now left out of what the model sees.
- **Settings warns when the server has a different model loaded.** Swap
  the model on your server and KinAI kept displaying the old name under
  every reply. Settings now checks each configured server and shows a
  warning when the name in your config is not what the server actually
  has loaded.
- **Small models remember the conversation again.** On models with an
  8k context window, KinAI's own instructions could crowd out the entire
  conversation history — the model answered every message as if it were
  the first. The space split now scales with the window, so small models
  keep real history.

## [0.2.101] — 2026-08-18

### Changed

- **Answers start much sooner in ongoing conversations.** Most of the
  wait before a reply was KinAI re-reading the entire conversation on
  every turn — the model server keeps a memory of what it has already
  read, but two details in how KinAI assembled its instructions were
  invalidating that memory each time (a clock that changed every
  minute, and per-question memory notes placed ahead of the history).
  Measured on the family's own fast model: follow-up turns now
  re-process about 2% of what they used to, so the "thinking" pause
  before the first word shrinks accordingly. First messages in a fresh
  conversation still take the full time — there is nothing to reuse yet.

## [0.2.100] — 2026-08-13

### Fixed

- **The fast model stopped answering after a new model was installed.**
  Some models are stricter than others about the order KinAI sends its
  instructions in, and a newly installed one rejected every message with
  a "System message must be at the beginning" error — so the fast model
  replied with nothing but an error box. KinAI now always puts its
  standing instructions first, whatever model you point it at.
- **Telegram now lists every command KinAI actually has.** The Online
  model was missing from the command menu on your phone: typing
  `/online` worked, but Telegram never offered it. The menu is now built
  from the models you have configured, so it also stops offering image
  commands when no image server is set up, and stops offering model
  switches when there is only one model to choose from.

## [0.2.99] — 2026-08-12

### Fixed

- **"Look it up for today" now works on the Online model.** Asking the
  online model anything that needs fresh information — today's numbers,
  this week's news — came back as a raw error instead of an answer.
  KinAI was insisting the model use its web search, in a way DeepSeek's
  thinking mode refuses outright. It now asks rather than insists, and
  the model searches anyway, so the answer arrives as it should. Only
  the Online slot was affected; the models running at home were fine.

## [0.2.98] — 2026-08-12

*(0.2.97 was never released: a build carrying that number had already been
installed on this machine and served to Apple-silicon clients, and the
updater never re-offers a version it has already installed. Per the
release checklist's amendment rule the fixes ship under a new number.)*

### Changed

- **Questions about now or later always search the web.** Until now a
  question had to show two independent signals (a live topic plus a
  time word, say) before KinAI forced a search — "best flights this
  week to Belize" had only one, so whether it searched was up to the
  model's mood. New rule: a present- or future-anchored phrase (today,
  tonight, tomorrow, this week, this weekend, latest, currently, …, in
  English and German) — or any year at or after the current one
  ("world cup 2026", "Olympics 2028") — forces the search by itself.
  Greetings, quizzes, and creative requests ("write a poem about
  today") stay exempt, and past years stay historical. Travel words
  (flight, airfare, hotel, airline) now also count as live topics.
- Fixed along the way: "what's today's date?" could trigger a web
  search because the apostrophe split "today's" into words the
  date-question exemption didn't recognise. The exemption now covers
  the apostrophe-split shapes.

### Added

- **KinAI now tells you when your VPN is the reason it can't connect.**
  A family member turned on a VPN and KinAI simply went dark —
  "Connection timed out" and nothing else, while every other device in
  the house was fine. Most VPNs block your local network by default, so
  the app could no longer reach the family's own host. When a
  connection to a home address fails, KinAI now checks whether a VPN is
  involved and says so, with the setting to change — by name for
  Mullvad, Proton VPN, NordVPN and Tailscale, and in general terms for
  anything else.

### Fixed

- **Model names are shown as names, not file paths.** A model served by
  llama.cpp could appear as
  `/home/olares/models/Qwen3.6-35B-A3B-heretic-MTP-Q4_K_M.gguf` — a
  filesystem path from another machine — in the model picker, the
  slash-command menu, the Settings dropdowns and the reported-answers
  list. All of them now show the plain name.

## [0.2.96] — 2026-08-11

### Added

- **An Online model slot.** Settings → Models gains a fourth card: a
  hosted, OpenAI-compatible model (DeepSeek, OpenAI, Groq, …) reachable
  as `/online` in chat and from the model picker. It appears nowhere
  until you configure it — and it is never used automatically. Your
  local models cover for each other when one goes down; the online one
  is only ever reached when someone picks it, because what you send
  there leaves your home network.

### Fixed

- **Windows and Linux no longer get Mac instructions.** The "No KinAI
  hosts found" screen used to tell every platform to open macOS's
  System Settings. Each platform now gets the advice that actually
  applies to it: Local Network permission on a Mac, the firewall and
  the Private-network setting on Windows, the firewall on Linux. The
  same treatment for the microphone errors, keyboard-shortcut symbols,
  "this Mac" wording, and the tray/menu-bar naming throughout the app.
- **The app icon lost its white corners.** The rounded-corner icon had
  been exported onto a white square — most visible in the Windows
  taskbar, but the Mac Dock and Linux launcher icons had it too. All
  icons are regenerated from the original artwork with proper
  transparency.
- **"Scan again" no longer breaks the search it restarts.** Pressing it
  on the join screen silently stopped host discovery for the rest of
  the session — the opposite of what the button promises. Found while
  chasing the Windows report above.
- **A fresh install starts with setup, not release notes.** First
  launch used to open the "what's new" window on top of the setup
  wizard, describing changes to a version the new user had never run.
  Release notes now only appear after an actual update.
- **The macOS network-permission prompt explains itself.** When macOS
  asks about local-network access, the dialog now says what KinAI uses
  it for (finding your family's host — nothing leaves your home).

## [0.2.95] — 2026-08-08

### Fixed

- **Fact check often came back with "the checker model returned an empty
  report".** The checker is given a budget for its reply, and on a model
  that thinks before answering — DeepSeek's, among others — that budget
  covers the thinking too. It was set too low, so the model regularly
  used the whole allowance working the answer out and had nothing left to
  write the verdict with. Measured on the reply that failed: 3 of 4
  checks produced nothing. The budget is now four times larger, and a
  check that still runs out quietly tries once more. Same reply, after
  the fix: 6 of 6 produced a verdict.
- **When a fact check does fail, it now says what went wrong.** "Try
  again" was the same message whether the model ran out of room mid-
  thought or the API key was wrong — only one of those is worth retrying.
- **The host setup screen left a timer running every time you opened
  it.** The clock behind "last scanned 5 minutes ago" was never stopped
  when you left the screen, so a fresh one started on each visit and they
  all kept ticking. Harmless on a quick visit, wasteful over a long
  session.

### Added

- Fact checks are recorded in the host log (model, prompt and evidence
  size, how long it took, whether a verdict came back). None of this was
  logged before, which is why two failures in a row left nothing to
  diagnose.

## [0.2.94] — 2026-07-30

### Added

- **Choose SearXNG in Settings.** 0.2.93 added the engine but no way to
  select it. Settings → Tools now lists it alongside DuckDuckGo and Exa,
  with a field for your instance's address and a **Test** button that
  says what is actually wrong — a missing `http://`, nothing listening,
  or the JSON format not enabled (SearXNG ships with it off, which would
  otherwise show up as searches that quietly return nothing). On success
  it shows the first result and which engines answered.
- **A switch for the Exa fallback.** While Exa is selected you can now
  turn "use SearXNG if Exa runs out of credit" on or off. Settings also
  states plainly that KinAI does not install SearXNG — it is a service
  you run yourself, and nothing there is required.

### Fixed

- **Switching models no longer prints a file path.** `/fast` replied
  "Switched to the fast model (`/home/olares/models/Qwen3.6-35B-A3B-MTP-
  UD-Q4_K_S.gguf`)" because that is the name its server reports. The
  message now shows just the model name, the way the footer under each
  answer already did.

## [0.2.93] — 2026-07-30

### Added

- **Pick the model from a menu.** The `fast:` / `balanced:` / `deep:`
  label on the message box now opens a picker showing what each one is
  for and which model serves it, with a tick on the one in use. A slot
  your host can't reach is marked "Offline — auto-switches". Typing
  `/fast`, `/balanced` or `/deep` still works exactly as before.
- **SearXNG as a search engine.** If you run your own SearXNG, KinAI can
  use it: no API key, no cost, and — unlike the other options — your
  family's questions never leave your own hardware. Set the address in
  Settings → Tools. Your instance needs its JSON format enabled; if it
  isn't, KinAI now says so instead of quietly returning nothing.
- **Search keeps working when Exa runs out of credit.** When the paid
  search is unavailable — credits used up, key rejected — KinAI falls
  back to your SearXNG rather than failing the question, and says which
  engine answered so you know to top up. Brief outages still retry on
  Exa itself.

## [0.2.92] — 2026-07-30

### Fixed

- **A question needing many searches could fail outright.** Every search
  result is added to what the model has to read, and nothing limited how
  much piled up. One research question ran thirteen searches, and the
  request grew past what the model could accept — so the whole answer was
  lost at the last step, after all thirteen searches had been paid for.
  Results are now trimmed to fit, and clearly marked as shortened so the
  model tells you when it is working from a fragment rather than
  presenting a partial answer as complete.
- **KinAI showed "thinking" in conversations that weren't thinking.**
  Asking something in one conversation displayed the same live indicator
  in every other one. It now appears only where the question was asked.
- **A search tool that is out of credit no longer apologises four times.**
  When a lookup fails for a reason that cannot change — billing, a wrong
  API key, missing configuration — KinAI stops calling it for the rest of
  that turn and says once what is unavailable, instead of retrying the
  same error each round.

## [0.2.91] — 2026-07-30

### Added

- **The message box now tells you which model will answer.** It reads
  `fast:`, `balanced:` or `deep:` at the head of the input, so the model
  in force is visible *before* you type — not only in the footer of an
  answer that has already arrived. Typing `/deep …` switches the label
  immediately, so it always shows what pressing Enter will actually do.
  It turns amber when your host reports that slot as unreachable, because
  KinAI will quietly answer with a different model in that case.

### Changed

- The message box centres its text vertically. With a single line of
  input the caret used to sit against the bottom edge with empty space
  above it.

## [0.2.90] — 2026-07-29

### Fixed

- **"I don't have real-time data" — asked for the Bitcoin price, the
  balanced model refused, and refused every time after that.** It was not
  forgetting it had a search tool. Measured against the live model with
  an identical prompt: 8/8 searches with a clean conversation, 8/8 after
  a good answer, and **0/8 once a single refusal sat in the history**. The
  model copies its own previous turn, so one bad answer latches the whole
  thread — which is exactly why telling it to search fixed things for the
  rest of that session and why the next session started badly again.
  KinAI now takes the decision away from the model: for a question that
  plainly needs live data, the request goes out with web search as the
  only available tool and the call *required*. On the exact conversation
  that scored 0/8, it now searches 12/12. Questions that don't need the
  web are untouched — a definitional question forced 0 searches in 6
  runs.
- **A search that failed silently dropped its warning.** The 0.2.89
  banner ("every web lookup for this answer failed") only appeared when
  the model exhausted its tool rounds. If it wrote an answer normally
  after the lookups failed — the common case — the warning was skipped
  and the answer looked grounded. Found by a new test, not in the field.
- **Pressing Stop no longer blames your model server.** Stopping a reply
  before any text appeared reported "the model returned an empty
  response … may be offline". It now says it was stopped.
- **Date and time questions stay local.** "What time is it?" is answered
  from the clock KinAI already puts in every prompt instead of going to
  the web.

### Added

- Web searches are logged with the tool, query, duration and result size,
  so a misbehaving lookup can be diagnosed from the host log afterwards.

## [0.2.89] — 2026-07-27

### Fixed

- **A failed web search could come back as "I can't browse the web".**
  When a lookup failed, the model was told only that the tool "failed" —
  and models rationalise that as a limitation of themselves. One field
  report answered a hardware question with "I can't provide a direct
  link, as my knowledge doesn't include live web browsing", which is
  false: the search tool exists, works, and had just failed once. The
  tool-failure payload now states explicitly that web access works and
  that claiming otherwise is wrong. Independently of what the model
  says, an answer whose every lookup failed now carries a banner saying
  so — the model can no longer quietly pass its own memory off as a
  fresh result.
- **Transient search failures now retry once.** Measured Exa latency for
  KinAI's request ranges from 0.1s to ~7s against a 15s ceiling, so a
  slow moment cost the entire turn. Timeouts, dropped connections, 5xx
  and 429 get one more attempt; wrong-API-key and bad-request errors do
  not (they fail identically, and retrying only delays telling you).
- **The model answered "give me a link" without searching.** Asked for a
  source, it would lift a URL from an earlier reply in the same thread and
  present it as the official page — turning that reply's hedge ("typically
  2.5GbE or 1GbE") into a stated fact, and sometimes landing on the wrong
  number outright. Measured on the old prompt: only 8 of 15 such turns ran
  a search, 4 cited a page they never opened, and one reported the wrong
  Ethernet speed. The tool-discipline rules now say that an earlier reply
  is not a source and that only pages a search actually returned may be
  cited: 14 of 15, then 10 of 10 through the live pipeline, with the fake
  citations and the wrong number gone. Guarded by
  `tests/search_discipline_live.rs`.
- **A "thinking" model no longer gets blamed on your server.** The deep
  slot's reasoning model regularly ends a round having written only to
  its hidden reasoning channel. KinAI returned that empty result as
  "the model server may still be loading… or may be offline" — about a
  server that was healthy and had just streamed hundreds of characters
  of thought. That case is now named for what it is.

### Added

- **Tool calls are logged.** Every call records the tool, its arguments,
  duration and result size; failures log at WARN with the underlying
  error. Until now a failed search left no trace anywhere, so the only
  surviving account of it was the model's own invented explanation —
  which is precisely how the bug above went unexplained.

## [0.2.88] — 2026-07-25

### Fixed

- **Answers could silently render with text crossed out and numbers
  missing.** A lone `~` means "approximately" to every model — "~540
  minutes", "~29.7 AU" — but Markdown also reads it as a strikethrough
  delimiter, so two of them in one paragraph struck out everything in
  between *and swallowed the tildes*. A fact-check verdict quoting
  `"~540 minutes (9 hours)"` was displayed as a crossed-out `540 minutes
  (9 hours)`, which no longer matched the answer being checked and read
  like the checker had invented the claim. A single `~` is now always
  literal text; deliberate `~~strikethrough~~` still works, and `~/paths`
  in code spans were never affected. Applies everywhere KinAI renders
  text: chat, streaming, fact-check panels, and the changelog window.

### Changed

- **Fact-check verdicts now say where the problem is.** The verdict line
  must name which part of an answer is wrong — the table, the notes
  below it, the summary — and each bullet must quote the claim verbatim
  instead of paraphrasing it. Previously a verdict could flag a figure
  that only appeared in a footnote while the reader was scanning the
  table, with no way to tell the two apart.

## [0.2.87] — 2026-07-25

### Fixed

- **Windows and Linux devices could briefly not update at all.** For the
  30–60 minutes between a new version being installed on the host and its
  Windows/Linux bundles being staged, the host offered those devices a
  version it had no download for — and because the updater resolves the
  download before comparing versions, their update check failed outright
  instead of falling back. They could not even install a version that was
  ready for them. The host now answers each platform with the newest
  version staged *for that platform*, so a device is never offered
  something it can't install. Macs are unaffected and keep updating
  immediately.

## [0.2.86] — 2026-07-24

### Fixed

- **Deleted conversations stay deleted on family devices.** Deleting (or
  renaming) a conversation on a joined device only changed that device's
  own copy — the host still had the original and sent it back on the next
  launch, so everything reappeared. Those actions now go to the host,
  which owns the conversation, and the device says so plainly if the
  change couldn't be saved instead of hiding it and forgetting. The host's
  own conversations were never affected. Requires host and device on
  0.2.86+.

## [0.2.85] — 2026-07-24

### Added

- **Report a bad answer.** Every reply now has a small **report** button.
  When an answer doesn't make sense, one tap tells the host — who gets a
  new **Reported answers** entry in the sidebar (with a badge for the ones
  still needing a look) showing the question, the answer, and which model
  produced it, plus Reviewed / Reopen / Delete.
  Your privacy is unchanged: a report shares **only that one question and
  answer** — the rest of your conversation stays invisible to the host,
  and the button says so before you tap it.

### Changed

- The buttons under a reply (speak, copy, fact check, regenerate, report)
  now sit on their own line under the message details instead of being
  pushed onto a second line only when the details row ran out of space.

## [0.2.84] — 2026-07-23

### Fixed

- **No more "would you like me to search?"** When asked about a person,
  place, or fact a model doesn't recognize, it now searches immediately
  instead of asking permission (or worse, inventing an answer). Verified
  live on all three model slots with the exact question that exposed it
  ("Who was Adam Riese?") — every slot now searches and answers
  correctly with sources.

## [0.2.83] — 2026-07-23

### Fixed

- **Fact check now works with every OpenAI-compatible provider.** The
  checker no longer relies on the provider's function-calling dialect
  (DeepSeek V4 answered in its own tool markup, which surfaced as raw
  `DSML` fragments in the panel). KinAI now runs the verification web
  searches itself and hands the checker the evidence to judge — more
  robust, faster, and cheaper. Settings example updated to the current
  `deepseek-v4-flash` model name.

## [0.2.82] — 2026-07-23

### Added

- **Fact check any answer with one click.** A new button in the reply
  toolbar (next to speak/copy) sends the answer to an independent
  ONLINE model — configured under Settings → Models → "Fact-check
  model" with any OpenAI-compatible API (DeepSeek, OpenAI, Groq, …).
  The checker verifies claims with fresh web searches and returns a
  verdict card (✅ / ⚠️ / ❌ with corrections and sources) right under
  the message. The card is never saved and never enters the chat
  context. The button only appears once API credentials are set, works
  on the host and on family devices, is rate-limited per person, and
  the checker is never used for normal chat.

### Fixed

- **Security hardening:** all rendered markdown is now sanitized
  (DOMPurify) before display — web content quoted by any model can no
  longer inject HTML into KinAI windows.
- Windows release CI died at test startup (comctl32 v6 manifest issue
  introduced by 0.2.81's new tests) — fixed; this also unblocks the
  Windows/Linux rollout of 0.2.81's failover features, which ship
  publicly with this version.

## [0.2.81] — 2026-07-22

### Added

- **No more silent dead models.** When a model's server is unreachable
  (offline, still loading, or not answering), your message no longer
  disappears into nothing:
  - The turn **automatically switches to another available model** and
    the reply starts with a clear notice — "⚠️ The fast model isn't
    responding (server unreachable) — answering with balanced
    (Laguna-XS-2.1) instead." Works identically in the app, on family
    devices, and in Telegram. Your `/fast`-style choice is kept — the
    conversation returns to your model as soon as it's back.
  - If **no** model answers, you get one honest, actionable error
    instead of silence.
  - The slash menu marks a configured-but-offline model ("offline right
    now, auto-switches") on both host and family devices.
  - Switching to an offline model with `/fast` etc. warns you
    immediately instead of letting the next message fail.
- **Failed turns now show an inline error bubble** in the chat (host
  and family devices) instead of a 5-second toast that was easy to miss
  — no more "the AI just ignored me" moments.

## [0.2.80] — 2026-07-22

### Fixed

- **Family members now see the model switches.** The chat's slash menu
  builds its `/fast` / `/balanced` / `/deep` entries from the local model
  settings — which are empty on family (client) installs, so the switches
  never appeared there even though typing them worked. The host now
  advertises its active model slots when a client connects, and the client
  menu is built from that list. Requires host and client on 0.2.80+ (older
  pairings simply keep the old behavior).

## [0.2.79] — 2026-07-22

### Fixed

- **No more confident answers from failed searches.** When a web search (or
  any tool) errored, the model was still told to "answer from the results" —
  so it invented answers from stale memory and presented them as current
  (the World Cup incident: every search failed, and the 2022 final was
  recited as 2026 news). Now: failed tool results explicitly forbid
  substituting memory, and when *every* lookup in a turn fails the model is
  instructed to say so plainly and suggest retrying.
- **Searches now target the current year.** Models anchor "recent" to their
  training years when composing queries (searching "winner 2022 2023 2024"
  in mid-2026). The current year is now baked into the search tool's
  description and the tool-use rules, so time-sensitive queries search the
  actual present.
- **Earlier thread answers are no longer treated as sources.** The model is
  told that prior replies in a conversation may be outdated or wrong — for
  current events it must search fresh each time, not repeat an old answer.

## [0.2.78] — 2026-07-16

### Added

- **A third model slot: `/balanced`.** Alongside fast and deep there's now a
  balanced slot — the middle ground: smarter than fast, quicker than deep.
  Type `/balanced` in chat (app or Telegram) to switch a conversation to it;
  `/help`, the slash menu, and the Telegram mode-switch messages all know
  about it. Configure it in Settings → Backend & model, same as the others.

### Fixed

- **Each model slot now gets its own context budget.** Prompt trimming and
  the generation-token budget followed the *fast* slot's context window even
  when a turn routed to deep — a 32k deep model was budgeted as if it had
  fast's window. Every turn now budgets against the slot actually serving it.
- **Fresh installs no longer start with a phantom deep model.** A defaulting
  bug marked the deep slot active (pointing at the fast model) on brand-new
  configs before any wizard ran; extra slots now start empty and disabled.

## [0.2.77] — 2026-07-03

### Added

- **A real first-run setup wizard.** New installs now open with a welcome
  screen — headline promise: every family member's conversations are sealed to
  them, invisible to everyone else including whoever runs the host — followed
  by a guided, installer-style setup: family & names, connect your AI
  (auto-detects Ollama/LM Studio/llama.cpp/vLLM on this machine and the LAN,
  with a real "send a test message" check), deep model, vision, web search &
  tools, image generation, Telegram bot, voice, Quick Chat & appearance, and
  a first family invite (QR + code). **Every step is skippable**, explains
  itself in plain language, spells out the consequence of skipping, and saves
  the moment you continue — quitting mid-setup loses nothing. The finish
  screen lists everything configured or skipped with the exact Settings page
  for each; skipping the AI step ends on a clear warning that KinAI can't
  answer until a model is connected, with the fix path. The welcome screen
  never appears again once setup completes — and existing installs are
  auto-marked complete, so **nobody already running KinAI ever sees the
  wizard**.
- **"Send a test message" backend check** (`test_llm_endpoint`) — the wizard
  proves your model actually answers before you commit to it.

### Fixed

- **`pnpm dev` (browser dev mode) works again** — Vite's dependency
  pre-bundler was still targeting 2020-era browsers, which esbuild 0.28 can
  no longer downlevel to; dev mode hard-errored on modern Svelte syntax.
  Dev-mode browser sessions also get an in-memory IPC mock now, so the UI can
  be exercised without a running Tauri shell (dev-only; stripped from real
  builds).

## [0.2.76] — 2026-07-03

### Added

- **KinAI now keeps log files.** Everything the host logs is written to daily
  files under `~/.kinai/logs` (self-pruning: 7 days / 50 MB), so a problem
  from yesterday is diagnosable today — previously logs went to a console
  nobody could see. Settings → About has a new **"Open logs"** link; attach
  the latest file to bug reports.

### Fixed

- **Small-context models get their memory back.** On models with an 8k
  context window (like the README's suggested starter model), the prompt
  budget could collapse to zero — the model saw no history or memory at all
  and seemed inexplicably forgetful. The prompt now always keeps at least a
  quarter of the context window.
- **Private files are now private.** `~/.kinai` (config with API keys and the
  Telegram token, the chat database, signing keys — including the update
  signing key) was world-readable on multi-user systems. Permissions are
  clamped on every launch, including the first.
- **Turns in image-heavy threads are much lighter.** The context builder was
  re-reading and re-parsing every image ever sent in a thread (measured:
  75 MB of an 81 MB database) on each turn, only to discard them. History
  image payloads are now stripped at the database layer — PDFs still pass
  through so follow-up questions about uploaded documents keep working, and
  thumbnails in the chat are unaffected.
- **Staged updates no longer accumulate forever.** The host keeps the newest
  two versions (plus anything still referenced for slower-updating platforms)
  instead of every release ever staged — measured 3 GB reclaimed.

## [0.2.75] — 2026-07-02

### Fixed

- **Watching the deep model think no longer lags or freezes the app.** The
  expanded "Thinking…" panel re-rendered the entire chain-of-thought (often
  hundreds of KB) on every incoming token, which bogged the window down until
  the panel was collapsed. While streaming, the panel now updates at most a few
  times per second and renders only the newest slice of the trace (the full
  text appears once thinking finishes) — smooth no matter how much the model
  thinks.
- **The thinking view now follows the newest thought.** The trace used to grow
  faster than you could scroll ("can't reach the end"). The panel stays pinned
  to the bottom while streaming; scroll up to read something and it stops
  following, scroll back down and it re-engages.
- **Family members no longer get a blank reply when the deep model
  over-thinks.** The fixes for empty completions (0.2.74) and fabricated image
  links (0.2.73) applied to the host's own chat and Telegram, but not to
  connected family clients — a deep turn that spent its whole budget reasoning
  landed as no answer at all on a client. Client conversations now get the same
  treatment: a clear retry note instead of nothing, and dead image links are
  recovered.

## [0.2.74] — 2026-06-30

### Fixed

- **Clearer messages when a model isn't ready or can't answer.** Raw backend
  errors are now plain-language and actionable, especially for the big `/deep`
  model as it starts up:
  - Still loading (HTTP 503) → "⏳ The model is still loading — give it a few
    seconds and try again."
  - Server unreachable → "🔌 I couldn't reach the model server — it may be
    starting up or offline. Check that it's running, then try again."
  - Timed out / went silent → "⏱ The model didn't respond in time…"
  - An **empty completion** no longer forwards as Telegram's cryptic
    "Bad Request: message text is empty" (or a blank bubble in the app) — it
    shows a short retry note.
  - The "ran tools but never produced an answer" note is now plain language
    ("I searched but couldn't pull together a clear answer…") instead of
    mentioning "max-rounds limits" and "tool-calling loops."

## [0.2.73] — 2026-06-30

### Fixed

- **"Show me a picture of X" no longer shows a broken image.** Small chat models
  often fabricate a plausible-looking image URL instead of calling the
  `image_search` tool, so the link 404'd. The host now verifies every image the
  model embeds and, when a URL is dead, recovers a real one via `image_search`
  on the caption (dropping it only if nothing can be found) — in the app and on
  Telegram. The model is also told more firmly to use the tool and never invent
  image URLs.
- **Voice messages get a real answer again.** The transcript was handed to the
  model with a 🎙 emoji prefix, which a small model reads as "audio I can't
  process" and refuses ("I can't interpret voice messages"). The model now gets
  the plain transcript; the Telegram echo still shows it came from voice.
- **Questions you ask in the KinAI app now mirror to Telegram.** Telegram→app
  already worked, but app→Telegram silently didn't: the echo only fired for the
  deterministic `telegram-…` thread id, while the bridge actually routes into
  the peer's *active* thread (often a normal app thread). The echo now keys off
  the same active thread the router uses, so the conversation stays in sync both
  ways.
- **The voice-input "Enabled" toggle is no longer impossible to find.** It was
  shown only when STT was already enabled-and-downloaded — a catch-22 that left
  it hidden while disabled, so you couldn't turn it on. It now appears whenever
  a voice model is downloaded.

## [0.2.72] — 2026-06-30

### Fixed

- **"Show me a picture of X" now sends a real photo on Telegram.** A web
  `image_search` result is embedded as `![](url)` markdown — the app renders it
  inline, but Telegram strips image markdown, so you only got the caption text.
  The bridge now downloads the image on the host and sends it as an actual
  Telegram photo (validating it's really an image first, trying a few hits if
  some are page URLs). `/pic` already worked; web image results now match it.
- **Voice input turns on when you download the model.** Downloading a Whisper
  voice model now auto-enables voice input (and selects that model), instead of
  leaving it downloaded-but-disabled — which silently rejected Telegram voice
  messages. The bot's "I can't listen yet" message also now points to the
  correct place (Settings → **Voice input**, not Voice replies).

## [0.2.71] — 2026-06-30

### Fixed

- **Drag-and-drop a photo into chat now works.** The drop was being swallowed
  by Tauri's native file-drop handler (you'd see the green "+" cursor but the
  image never landed) instead of reaching the chat's drop zone. KinAI now
  hands drops to the in-app handler, so images attach. Paste already worked;
  drag-drop now matches it.
- **Vision turns only send the image you just attached.** KinAI was re-sending
  *every* image in the thread on each vision turn, so a handful of pictures
  piled into a request that 413'd hosted providers (Groq's size cap) and made
  local models grind for minutes in multi-image prefill before any output —
  surfacing as "no reply" or a failover that then went silent. A vision Q&A now
  carries just the current image; earlier images are summarized away.
- **Large photos are downscaled before sending.** Images are resized to
  ≤1568 px on the longest edge (the resolution every major vision model treats
  as full detail) before base64-encoding, keeping individual requests well
  under cloud size caps. Local backends are unaffected; already-small images
  and PDFs pass through untouched.

### Changed

- **Vision failover is smarter.** A primary vision endpoint that fails with a
  retired-model error (decommissioned / not found) or a too-large rejection
  now falls over to the configured failover endpoint instead of returning
  nothing — so a cloud model getting pulled out from under your config
  auto-falls-back to, say, your local model.
- **Vision/LLM turns that produce no content are now logged on the host**, so a
  silent failure is debuggable from the log instead of invisible.

## [0.2.70] — 2026-06-29

### Added

- **Fully-local vision is now first-class.** Point the vision endpoint at any
  OpenAI-compatible server on your LAN — llama.cpp (`llama-server`), LM Studio,
  Ollama, or vLLM — and images never leave your network. The vision settings
  now **explain each field inline** (Base URL, Model, API key) instead of
  pre-filling provider presets: you configure your own endpoint with no
  guesswork, and the API-key field is optional — leave it blank for a local
  server. Qwen-VL (Qwen2.5-VL / Qwen2-VL / Qwen3-VL) is also recognized as a
  vision-capable *chat* model now, so a single local multimodal model can
  answer both text and image questions.
- **Settings can't be left unsaved by accident.** When you have unsaved
  changes, the "Back to chat" button in Settings turns into a highlighted
  **"Save & close"** button — clicking it saves first, then returns you to the
  chat, so edits can't be lost by navigating away. It reverts to "Back to chat"
  once everything's saved.
- **Swap vision endpoints with one click.** A "Swap with primary" button on the
  failover endpoint flips the primary and failover vision models, so you can
  promote your backup to the main model (or demote the main one) without
  retyping any URLs, models, or keys.

### Changed

- **Vision settings no longer ship quick-fill presets.** The provider preset
  buttons (which pre-filled specific cloud/local endpoints) were removed from
  both the Settings page and the host setup wizard in favor of clear per-field
  explanations. Nothing is hardcoded; every user enters their own endpoint.

### Fixed

- **"What's new" update notes are now readable on Linux.** The modal card was
  only 5% opaque and relied on a backdrop blur that WebKitGTK (Linux) doesn't
  render, so the chat showed through and the text was hard to read. The card
  now uses a solid, theme-aware background.
- **A blank API key no longer sends a broken `Authorization` header.** KinAI
  now omits the header entirely when the key is empty (vision *and* chat
  endpoints), so local servers that reject `Bearer ` with no token work out of
  the box.
- **Revoked and expired invite codes no longer pile up forever.** The invite
  list kept every code you'd ever revoked — greyed out, with no way to clear
  them. Now a code that has been revoked or expired for more than a week is
  swept automatically the next time the invite page loads. A freshly revoked
  code still lingers for the grace week as a visible "this is dead" record,
  then disappears. (Internally: a new `revoked_at` column measures the grace
  window from when you revoked the code, not when it was first issued, so
  revoking an old never-expiring invite doesn't make it vanish on the spot.)

## [0.2.69] — 2026-06-27

### Added

- **"Test vision" button for the failover endpoint** in Settings → Vision.
  The primary vision endpoint had one; the failover didn't, so there was no
  way to verify your backup vision model (key + URL + model) without actually
  triggering a failover. Each slot now shows its own independent ✓/✗ result.
- **Groq Llama-4 Scout vision preset** — free, multimodal, OpenAI-compatible.
  One tap fills in the right base URL (`https://api.groq.com/openai`) + model
  (`meta-llama/llama-4-scout-17b-16e-instruct`); just paste a free key from
  console.groq.com/keys.

### Fixed

- **Vision via Groq now works in chat.** KinAI was passing the chat model's
  large `max_tokens` (derived from a 32k context) to the vision endpoint;
  Groq's Llama-4 vision caps output at 8192 and rejected it
  (`max_tokens must be less than or equal to 8192`). Vision turns now cap
  output at 4096 — ample for image Q&A, and under every provider's ceiling.
- **Vision test probe** uses an 8×8 image instead of 1×1 — Groq rejects a
  1-pixel image (`Image must have at least 2 pixels in each dimension`), which
  made the new test button report a false ✗ even on a working endpoint.
- **"Claude 3.5 Haiku" vision preset** base URL corrected to
  `https://api.anthropic.com` — the old `…/v1` double-pathed into a 404 once
  KinAI appended `/v1/chat/completions`.

## [0.2.67] — 2026-06-26

### Fixed

- **Deep model no longer dies mid-answer on long replies.** The LLM client
  had a 180-second total-request cap, so a slow reasoning model (the deep
  slot) that ran past three minutes got its stream killed —
  `error decoding response body`. Streaming requests are now uncapped;
  liveness is enforced by a per-chunk inactivity timeout (5 min of silence =
  treated as a stalled connection) and the Stop button. Non-streaming calls
  keep a finite ceiling.
- **A reply that's cut off mid-stream is kept, not thrown away.** If the
  connection breaks after the model already streamed part of an answer, KinAI
  now shows that partial answer with a "reply cut off" note instead of
  replacing the whole turn with an error.

### Changed

- **Readable Telegram replies.** Telegram renders no markdown on our sends,
  so tables came through as unreadable walls of `|` and `-`. KinAI now
  flattens markdown for Telegram: tables become `• Header: value` bullet
  lists, headings/bold/italic markers are dropped, and `[text](url)` becomes
  `text (url)` so sources stay tappable.
- **Less made-up information.** Web search now pulls 10 results (was 5), and
  the system prompt explicitly tells the model to ground every fact in the
  tool results, never invent URLs, and say so plainly when the search didn't
  answer the question — rather than filling gaps with plausible-sounding
  (fabricated) scores, dates, and sources.

## [0.2.66] — 2026-06-25

### Added

- **⌨ Ask while it's thinking — messages queue.** Typing a second question
  while a reply is still streaming no longer does nothing. The follow-up is
  shown as a "Queued · sends next" chip and goes out automatically the
  moment the current turn finishes; queue as many as you like and they send
  in order. Each chip has an × to drop it, and pressing **Stop** clears the
  queue (Stop never kicks off a new turn on its own). Works in the main
  window and the Cmd/Ctrl-Space quick-chat overlay. Queued messages remember
  which conversation they were typed in, so switching threads while one
  waits still delivers it to the right place.
- **↑ / ↓ recalls earlier prompts.** Press ↑ in the message box to step back
  through prompts you've sent this session and ↓ to come forward — the same
  history navigation you get in a terminal or Claude Code. ↑ only triggers
  when the cursor is at the start of the box, so multi-line editing still
  works. Available in both the main composer and the overlay.

- **⏹ Stop button everywhere.** You can now halt a running reply — and
  break a runaway/looping generation — without restarting the app.
  Previously Stop only worked in the host's main window; now:
  - The **overlay** (Cmd/Ctrl-Space quick chat) has a Stop button.
  - **Client apps** (Mac, Windows, Linux) can stop too: Stop now
    forwards a cancel to the host over the WebSocket, which aborts the
    in-flight turn (the host registers a cancel token per client turn).
    Before, a client's Stop did nothing to a host-side loop.
  - Cancellation aborts mid-stream — including a degenerate token loop —
    not just between tool rounds.

### Fixed

- **Linux clients update from the host over the LAN**, like Mac and
  Windows (raw AppImage served + auto-staged); GitHub remains the
  off-LAN fallback. All three platforms now share one update model.
- Release CI builds the platform jobs serially so they can't clobber
  each other's uploads (which had left past releases missing assets /
  an incomplete update manifest).

## [0.2.64] — 2026-06-18

### Added

- **🐧 Linux client (beta).** KinAI now builds a Linux client
  (AppImage / .deb / .rpm) that joins a host and chats like the Mac and
  Windows clients — verified connecting + chatting on Fedora KDE
  (Wayland). The host serves Linux clients their LAN updates like the
  others. Voice input/replies remain host-only (macOS). Beta caveats:
  the global-hotkey overlay (`Ctrl+Space`) and the tray icon may not
  work under Wayland (platform restrictions) — the main window is
  unaffected.
- **Linux rendering hardening.** WebKitGTK's Skia renderer crashes on
  COLRv1 color-emoji glyphs; KinAI now disables the DMABUF renderer and
  rejects color fonts on Linux (emoji render monochrome) so a reply
  containing emoji can't take down the window.

### Security

- Build toolchain: forced esbuild ≥ 0.28.1 and bumped Vite to 6.4.3,
  clearing three Dependabot advisories (all dev-tooling only — none
  present in the shipped binary). Build target raised to safari16.

## [0.2.63] — 2026-06-11

### Added

- **🔊 Voice replies on family Macs (clients).** The speak button,
  auto-speak, and the `/voice` toggle now work in every Mac client's
  chat window — replies are synthesized and played locally with that
  Mac's own voices (each member picks theirs in Settings → Voice
  replies, with previews). Nothing routes through the host; it's
  fully private to the machine. Telegram voice notes are unchanged
  (toggle with `/voice` in Telegram). Windows clients: not yet — the
  Windows speech engine is a future addition.

## [0.2.62] — 2026-06-10

### Added

- **🎙 Voice input — talk to KinAI on Telegram.** Send the bot a voice
  message and it answers like a typed question: the audio is
  transcribed **on the host Mac** with Whisper (fully local, German and
  English auto-detected, Metal-accelerated on Apple Silicon). The bot
  echoes what it understood («…»), the exchange lands in the KinAI
  thread, and with `/voice` on, the answer comes back as a voice note —
  a complete spoken conversation with your own local AI.
  - Setup is one click: Settings → Voice replies → Voice input →
    **Download** (Standard ~190 MB or High-accuracy ~574 MB; switch
    anytime). Nothing else to install — audio decoding uses macOS
    built-ins.
  - Family members need nothing: they just hold the mic button in
    Telegram and talk.

### Fixed

- **Slash commands can be sent with the keyboard again.** The
  autocomplete menu kept re-completing the command on every Return, so
  bare commands (`/help`, `/newchat`, `/voice`, …) could only be sent
  by clicking SEND. Now the first Return completes the command and the
  second Return sends it.

### Added

- `/voice` appears in the slash autocomplete menu.

## [0.2.61] — 2026-06-10

### Added

- **🔊 Voice replies.** KinAI can now speak its answers — fully local,
  powered by macOS speech synthesis on the host, no cloud and no extra
  installs. `/voice` toggles spoken replies **for the chat you're in**:
  - **Telegram:** send `/voice` to the bot and answers arrive as text
    plus a real voice note (OGG/Opus waveform bubble; per family
    member, from any phone). Turning it on confirms with a spoken
    voice note. `/voice on` / `/voice off` set it explicitly.
  - **KinAI chat (host Mac):** type `/voice` and replies are read
    aloud automatically from then on — the ON confirmation speaks
    itself, the OFF one stays silent. A "speak/stop" button on every
    reply plays any answer on demand either way. Same switch as
    Settings → Voice replies → "Speak automatically".
  - **Settings → Voice replies (host):** master switch, separate
    English and German voices with ▶ preview buttons, and step-by-step
    instructions for downloading Apple's free Premium voices (they
    sound far better than the defaults).
  - Replies are auto-detected as German or English and use the
    matching voice; markdown/code is stripped before speaking, and
    `/pic` photo replies are never read aloud.
- **Voice messages get a real answer.** Sending a recorded voice
  message no longer disappears into silence — the bot explains it
  can't transcribe yet, and the exchange shows up in the KinAI app's
  thread like everything else. (Speech-to-text is on the roadmap.)

### Changed

- **Settings closes itself after saving.** "Save changes" shows ✓ saved,
  then returns to the chat automatically.

## [0.2.60] — 2026-06-10

### Added

- **Regenerate a reply.** A "regenerate" button on the last assistant
  message re-rolls the answer — the old reply is replaced by a freshly
  streamed one. (Host mode)
- **Edit & resend.** An "edit" button on your own messages opens an
  inline editor (⌘↩ to save, Esc to cancel); saving rewrites the message,
  drops everything after it, and re-runs the conversation from there.
  (Host mode)
- **Cross-thread search.** A search box at the top of the sidebar finds
  any message across all your conversations — full-text, ranked, and
  matching as you type ("inve" finds "investment"); clicking a result
  jumps straight to that message and highlights it. Each family member
  can only ever search their own messages. (Host mode)
- **Telegram replies now stream.** Instead of waiting for the full
  answer, the bot posts a draft and live-edits it as the model writes —
  the familiar ChatGPT-style build-up.
- **Telegram `/pic` shows "🎨 Creating a picture…"** while the image
  generates (5–110s), and the note disappears the moment the photo
  lands — replacing the misleading built-in "sending a photo…" label.

### Fixed

- **Replies no longer get silently truncated.** The stream parser could
  slice a buffer at a byte offset landing inside a multi-byte character
  (emoji / CJK / accented Latin — common in normal output), panicking the
  pump task and cutting the answer short (or blank) on every chat surface.
  Now char-boundary-aligned.
- **A crafted `/pic` no longer crashes the Telegram bot.** `parse_slash`
  derived a slice index from a lowercased copy; a character whose
  lowercase has a different byte length (e.g. `İ`) underflowed and
  panicked, killing the bot's poll loop for the whole family. Fixed.
- **Overlay no longer spins "Thinking…" forever.** It now handles a
  dropped host connection and backend errors (clears the busy state),
  and `/newchat` aborts if the new thread can't be created instead of
  sending your "fresh" question into the old conversation.
- Telegram pairing poll is cleared on leaving Settings (was firing for
  up to 11 minutes); tool-status pills update reliably.
- **Telegram `/pic` no longer goes silent during generation.** The slash
  path returned before the chat typing keep-alive was set up, so the
  user saw no "working…" signal at all (superseded by the
  "creating a picture…" placeholder above).
- The assistant message footer keeps `prompt · copy · regenerate` together
  on one line instead of scattering when the metrics row wraps.
- **One slow command no longer freezes the whole Telegram bot.** The poll
  loop awaited each update inline, so a slow `/picHQ` (ComfyUI generation,
  up to minutes) blocked `getUpdates` entirely — every other family
  member's messages piled up unanswered until it finished. Each update is
  now handled in its own task, so the bot stays responsive (and a panic in
  one update can't tear down the loop).

### Performance

- Context trimming on long threads is now O(n) instead of O(n²)
  (token costs computed once, not re-tokenized every loop iteration);
  hot-path regexes are compiled once; the fact extractor no longer does
  a table scan per candidate fact.

### Internal

- Host now prefers the NSIS Windows installer over the MSI when serving
  updates (the MSI could no-op on a matching version).

## [0.2.59] — 2026-05-30

### Fixed

- **`/newchat` now appears in the Telegram slash menu.** 0.2.58 added
  the command and its `/help` entry but not the bot's registered command
  list (`setMyCommands`), so it didn't show in Telegram's `/`
  autocomplete. Added it to `default_command_menu()`; the menu
  re-registers when the host's bot restarts. (The menu is per-bot, so
  every family's own bot shows it automatically once their host runs
  this build.)

## [0.2.58] — 2026-05-30

### Added

- **`/newchat` — start a fresh conversation.** A new question shouldn't
  inherit the previous one's context, but the quick-chat overlay reuses
  your most-recent thread and Telegram keeps one thread per person, so
  stale context leaked in. `/newchat` now opens a brand-new thread with
  no prior context (your saved memory / facts are kept — they're
  persistent, not conversation context). Works in all three surfaces:
  the overlay (Option+Space), the main chat window (also in the slash
  autocomplete), and the Telegram bot. Add a question to ask it right
  away in the clean thread: `/newchat what's the capital of Japan?`

  Telegram tracks the active thread per peer (new `telegram_active_thread`
  table) so the rotation persists; existing pairings keep their history
  (no row = the previous deterministic thread). Tests:
  `src/telegram/router.rs` (`newchat_tests`).

## [0.2.57] — 2026-05-30

### Added

- **Updates now reach overlay-only users.** The update banner only ever
  rendered in the main window, so anyone who lived in the Option+Space
  quick-chat bar would never be told about — or able to install — a new
  version. The overlay now shows its own **"Update available — vX.Y.Z ·
  click to install & restart"** pill (same install-and-restart flow as
  the main banner, with download progress).

### Changed

- **Updates surface without a restart.** The background update check ran
  only at launch and every 4 hours, so a long-running window could sit
  on a stale version until restarted. Now both the main window (on focus)
  and the overlay (each time it opens) re-check for updates — throttled
  to once a minute — so a new release shows up promptly.

## [0.2.56] — 2026-05-30

### Fixed

- **Windows auto-update no longer loops on the same version.** Windows
  clients were stuck (e.g. on 0.2.48) while the banner kept advertising
  the latest version: the host advertised the newest *staged* version
  but served a **stale, older installer** under that version's folder,
  so Windows Installer saw the same version already installed and
  no-op'd. Root cause: nothing built a current-version Windows installer
  per release — `release.yml` was macOS-only and `test-windows.yml` only
  ran on manual dispatch, so `deploy.sh` fell back to a stale artifact.

  Fixes:
  - **`release.yml`** now builds, signs, and publishes the Windows
    installer for every tag (added a `windows-latest` job), and
    `tauri-action` merges it into the release's `latest.json` — so the
    updater serves a correctly-versioned, signed Windows build from the
    same manifest as macOS.
  - **`deploy.sh`** stages the Windows bundle only from the matching
    release (the stale `test-windows.yml` fallback that caused the skew
    is gone), prefers the NSIS `-setup.exe` installer, clears any
    previously-staged installer, and adds a `stage-windows` re-stage
    mode for the post-publish step.

## [0.2.55] — 2026-05-29

### Changed

- **Settings polish.** Tidied the Settings header/footer so it reads
  like a shipped product: the build line drops the raw target and the
  informal relative time — `macos-aarch64 · … (58 min ago)` becomes
  `macOS · Apple silicon` with the commit + a clean date on a quiet
  second line (clicking it still copies the full build identifier for
  support). Project links are now consistent and uncluttered —
  `Website · GitHub · @gogo6969` instead of the raw Replit domain and a
  wordy "Follow on X" label.
- **Overlay setting wording.** Renamed the toggle "Auto-hide when I
  click elsewhere" → "Auto-hide when clicking elsewhere" (drops the
  casual first-person phrasing).

## [0.2.54] — 2026-05-29

### Added

- **Global hotkey is now a recorder, not a text field.** In Settings →
  Overlay, click the Global hotkey field and just *press* your
  combination — it's captured and shown as a valid accelerator (e.g.
  `CmdOrCtrl+Shift+K`) instead of having to type it character by
  character. Uses the physical key code so a held Option/Alt on macOS
  doesn't turn the key into a stray character; requires a modifier
  (or a standalone function key); Esc cancels. A "Type manually" toggle
  keeps raw text entry for power users / unusual keys.

### Security

- **Bumped `tar` 0.4.45 → 0.4.46** (GHSA-3pv8-6f4r-ffg2, "PAX header
  desynchronization", moderate). Pulled in transitively via
  `tauri-plugin-updater`. Lockfile-only, semver-compatible.

### Changed

- **Clearer, correct image-generation setup help.** The Settings →
  Image generation hint was both Olares-One-centric (misleading —
  ComfyUI is cross-platform and runs on Linux, Windows, or any Mac) and
  incomplete: it listed only the two `z_image` diffusion models, but the
  `/pic` and `/picHQ` workflows also require the shared text encoder
  (`qwen_3_4b.safetensors`) and VAE (`ae.safetensors`) — without them
  ComfyUI fails with node errors. The hint now states ComfyUI is
  cross-platform and includes an expandable "What needs to be
  installed?" guide listing all four model files with their target
  folders, the `--listen 0.0.0.0` bind requirement, and a note that no
  custom nodes are needed (just a recent ComfyUI).

## [0.2.53] — 2026-05-28

### Fixed

- **Network scan now finds LLM servers running on "the next port over."**
  Discovery TCP-scanned a sparse, hand-picked list of 27 ports, so a
  backend on any port between the picks was invisible — e.g. a second
  llama.cpp instance on `8083` (the old list had `8082` then jumped to
  `8088`). The port set is now generated from dense contiguous ranges
  around each backend's base — Ollama `11434–11439`, LM Studio
  `1234–1237`, vLLM `8000–8010`, llama.cpp `8080–8095`, text-gen/Kobold
  `5000–5005` — plus well-known defaults it never probed: SGLang
  `30000`, Jan `1337`, TGI `80`, Aphrodite `2242`. Phase-1 scan
  concurrency was raised 64 → 256 so the larger set doesn't slow the
  scan down. Verified against a live LAN: KinAI now discovers backends
  on `8083` (and the other dense-range ports) that the old scan walked
  right past.

- **Network scan no longer exhausts file descriptors and finds
  nothing.** macOS launches GUI apps with a 256 open-file soft limit,
  and KinAI already holds ~100+ fds (webview, DB, WebSocket clients)
  at idle. A wide scan fan-out then blew past 256 and every probe
  failed with `EMFILE` — the scan silently returned zero results. The
  scanner now sizes its concurrency to the fd budget actually in
  effect, and KinAI raises its own `RLIMIT_NOFILE` toward 8192 at
  startup (which also protects a busy host serving many family
  clients). Verified under a simulated 256-fd limit: the scan backs
  off and still discovers every backend.

  Tests: `src/llm/detect.rs` (`port_coverage_tests`, incl. concurrency
  bounds) and an `#[ignore]`d live probe `tests/discovery_live.rs` that
  runs the real `scan_local_network()`.

## [0.2.52] — 2026-05-28

### Fixed

- **KinAI now knows what day it is.** Local models have a training
  cutoff and no built-in sense of "now," so KinAI would insist a
  recent or in-progress event "hasn't happened yet" — e.g. reporting
  the French Open currently underway as still "scheduled." The system
  prompt now injects the host's current date and time on every turn
  and instructs the model that everything up to today has already
  happened, and to use `web_search` for live facts (results, news,
  prices) instead of guessing from stale knowledge. The `datetime()`
  tool alone wasn't enough — a model that wrongly believes it already
  knows the answer never thinks to call it.

  Test: `src/context/mod.rs` (`system_prompt_tests`).

## [0.2.51] — 2026-05-28

### Fixed (image handling)

- **Sending an image to analyze on Telegram works again.** The
  Telegram router only ever read a message's text/caption — it
  silently dropped `msg.photo`, so photos sent to the bot did
  nothing. Inbound photos are now downloaded (highest-resolution
  size), wrapped as an image attachment, and routed through the
  same vision pipeline the desktop app uses (configured Vision
  endpoint — e.g. Gemini 2.5 Flash with Claude failover). A photo
  with no caption gets a default "What's in this image?" prompt.

- **`/deep` no longer dies in a thread that earlier contained an
  image.** This was the real cause behind "Something went wrong"
  on the long deep thread (on top of the v0.2.50 budget fix). The
  router/route only inspects the CURRENT turn's attachments, so a
  text follow-up correctly routes to the chat model — but
  `build_context` still carried the earlier image from history and
  serialized it into multipart content, which a non-vision backend
  (llama.cpp without an `mmproj` projector — exactly the deep
  slot's Qwen3) rejects with `500: image input is not supported`.
  Historical images are now replaced with a short text marker
  before a non-vision model sees them, so the turn succeeds and the
  conversation still notes an image was there.

  Tests: `src/vision.rs` (`image_strip_tests`) and
  `src/telegram/router.rs` (`photo_tests` — largest-size selection).

## [0.2.50] — 2026-05-28

### Fixed

- **Switching to `/deep` deep into a long thread no longer fails
  silently.** v0.2.49 reserved a flat 8192 generation tokens, which
  fixed fresh threads but a long thread still starved the reasoning
  model — 8k tokens isn't enough to think over ~24k of context AND
  answer. `build_context` now reserves HALF the context window for
  generation (≈16k on a 32k window), capping the prompt near 16k.
  Verified: a window-filling 60-message thread now leaves 16786
  tokens of generation headroom (was ~0 originally, ~8k in v0.2.49).
  Switching from fast to deep mid-conversation works regardless of
  how long the thread has grown.

- **Bare `/deep` (and `/fast`) now switches models instead of
  doing nothing.** Typing `/deep` and Enter — with no prompt after
  it — used to send an empty message to the model and produce junk
  or silence. Now it's a proper mode switch: it flips the thread to
  the deep model (sticky for follow-ups), replies with a
  confirmation naming the model ("Switched to the deep model
  (`Qwen3.6-35B…`)…"), and skips the LLM turn entirely. Same for
  `/fast`. You can switch with just `/deep` ⏎ the way you used to.

  Tests: `tests/routing.rs` (bare switch is sticky; `/deep test`
  still runs a normal turn; confirmation names the model) and
  `tests/context_budget.rs` (half-window headroom holds on a full
  thread).

## [0.2.49] — 2026-05-28

### Fixed (the actual deep-model bug)

- **The deep model no longer "thinks for a second then goes silent."**
  This was a generation-budget collapse, distinct from (and on top of)
  the v0.2.47 `reasoning_content` fix.

  `build_context` trimmed the prompt to `context_window - max_tokens`.
  With `max_tokens = 0` (auto — the default, and what reasoning models
  need), that's the FULL context window, so once a thread accumulated
  enough history the prompt packed right up to the limit and left ~0
  tokens for generation. `compute_max_tokens` then floored at 256.

  A non-reasoning model (gpt-oss on the fast slot) survives a 256-token
  budget — it emits the visible answer immediately. A reasoning model
  (Qwen3 on the deep slot) spends its entire budget on the `<think>`
  phase, hits `finish_reason=length`, and produces EMPTY visible
  content. Same prompt, same budget, opposite outcome — which is
  exactly why the fast slot worked and the deep slot didn't, and why
  it only broke after the thread grew long.

  Fix: `build_context` now reserves 8192 tokens of generation headroom
  when `max_tokens` is auto, instead of letting the prompt consume the
  whole window. The deep model now gets ~8k+ tokens to think and
  answer.

  Proven with four tests (see `tests/deep_model_live.rs` and
  `tests/context_budget.rs`):
  - live: deep model streams reasoning + a real answer through the
    full pipeline, with and without tools
  - live: 64-token budget → empty (the bug); 8064-token budget →
    "144" (the fix) — isolates the budget as the cause
  - offline: build_context with a window-filling thread leaves 8351
    tokens of generation headroom (was ~0)

## [0.2.48] — 2026-05-28

### Fixed

- **Auto-update now actually reaches everyone stuck on 0.2.47, and the
  Settings version chip shows the correct commit.** Two coupled
  build-system bugs:

  1. **`build.rs` cached the git commit hash.** It only declared
     `cargo:rerun-if-changed=src`, so the embedded short-hash was
     re-queried *only* when a file under `src/` changed. Committing
     doesn't change file mtimes, so a rebuild right after `git commit`
     embedded the PREVIOUS commit's hash. That's how a v0.2.47 binary
     ended up reporting commit `458a300` (the v0.2.46 commit) despite
     having v0.2.47's source compiled in. Now build.rs also watches
     `.git/HEAD` and the ref it points to, and `scripts/deploy.sh`
     touches `src/main.rs` before building as belt-and-suspenders.

  2. **The fix couldn't ship via auto-update.** The broken-hash 0.2.47
     binary reports version `0.2.47`; GitHub's latest was also
     `0.2.47`. Tauri's updater compares semantic versions, sees
     `0.2.47 == 0.2.47`, and concludes "up to date" — so it never
     pulled the corrected build. Bumping to **0.2.48** is the only way
     to make the version comparison trip and the update download. If
     you were stuck on a 0.2.47 that didn't behave right, 0.2.48 is
     what unsticks you.

  No functional code change beyond the build script — 0.2.48 carries
  the same deep-model `reasoning_content` fix as 0.2.47, now with a
  version number that auto-update will actually act on and a commit
  hash that tells the truth.

## [0.2.47] — 2026-05-26

### Fixed

- **The deep model (`/deep`) works again — KinAI now reads the
  `reasoning_content` streaming field.** Reasoning models served via
  recent llama.cpp builds (Qwen3, DeepSeek-R1, etc.) split their
  chain-of-thought into a separate `reasoning_content` delta field
  instead of inlining it in `content`. KinAI's stream parser only
  recognized a field named `reasoning`, so every thinking token was
  silently dropped by the JSON deserializer — the model would spend
  30–60 seconds reasoning while KinAI showed nothing but pulsing
  dots, then the final answer (which DOES arrive in `content`) would
  appear after the dead air. That dead air read as "the deep model
  is broken."

  This wasn't a KinAI regression — it surfaced when the host's
  llama.cpp server was rebuilt/updated to a newer build that defaults
  to `--reasoning-format deepseek` (separated reasoning), versus
  older builds that kept it inline. Either way the right fix is on
  KinAI's side: added a serde alias so the `reasoning` field accepts
  both `reasoning` (vLLM-style) AND `reasoning_content` (llama.cpp /
  DeepSeek / Qwen3). The reasoning now streams live into the
  collapsible thinking panel for the deep slot, same as the fast
  slot.

  Three parser tests added (`reasoning_field_tests`) so a future
  backend using yet another field name fails CI loudly instead of
  silently swallowing the model's output.

## [0.2.46] — 2026-05-26

### Fixed

- **Pasting an image into the overlay (Cmd+Space quick chat) now
  works.** The main app has handled paste-as-attachment since v0.2.32,
  but I never wired the same handler into the overlay. Pasting just
  produced empty text for a blob clipboard. Now the overlay has the
  same image / PDF paste path, a thumbnail strip beneath the input
  with hover-X to remove, the same 25 MB and PNG/JPG/GIF/WEBP/PDF
  limits as the main chat, and the window auto-resizes to fit the
  thumbnails. Attachments ride along with the prompt when you press
  Enter.

- **Mic "Speech recognition is blocked" no longer fires when there's
  simply no mic plugged in.** macOS WKWebView's Web Speech API
  reports `not-allowed` for both "permission denied" AND "no audio
  input hardware available" — same error code, very different fixes.
  Users (rightly) hit the alarming permissions message and toggled
  System Settings panes they didn't need to touch. Added a pre-flight
  check via `navigator.mediaDevices.enumerateDevices()`: if zero
  audioinput devices are visible, show "No microphone detected. Plug
  one in (or enable your built-in mic) and try again." instead. The
  permissions message now fires only when there ARE audio devices but
  the SR engine still refuses — i.e. the actual permission case.
  Also softened the wording on the permissions message itself ("likely
  a missing permission" instead of "blocked") so it sounds less
  scary if it's wrong for some other reason.

## [0.2.45] — 2026-05-26

### Fixed

- **Memory now refuses to silently store physically impossible claims.**
  You told KinAI "I am 10 feet tall" and it dutifully saved
  `height: 10 feet` — no skepticism, no pushback. That's because the
  system prompt I shipped in v0.2.32 instructed the LLM to remember
  any stated fact unconditionally, and the passive extractor prompt
  did the same with even less context. Both have been updated:

  **Conversational path (the `remember` tool):** the system prompt now
  includes a "PLAUSIBILITY CHECK" section before the model is allowed
  to call `remember`. It must reject heights outside ~50–230 cm,
  ages outside 0–120, weights outside ~2–350 kg, supernatural identity
  claims ("I am Batman"), and hyperbolic numbers. When it spots one
  it pushes back in plain prose with the reason and waits for the user
  to confirm or correct. Only an explicit "yes, save it anyway"
  overrides — and even then it acknowledges it's storing something
  unusual.

  **Background extractor (passive pass):** the extractor prompt
  gains a "PLAUSIBILITY GATE" with the same ranges. Critically, the
  extractor cannot ask follow-up questions, so when in doubt it now
  excludes the fact entirely. False negatives (a real fact gets
  missed) are recoverable — the user can just say it again, or call
  `remember` through the chat. False positives (junk getting stored)
  corrupt the Memory page and require manual cleanup.

  Existing junk facts from before this release? Open Settings →
  Memory and click the trash icon on anything wrong. The model
  trusts what's stored, so cleaning the list improves all future
  conversations.

## [0.2.44] — 2026-05-26

### Fixed (regression — silently broke microphone for CI-distributed
builds since v0.2.32-ish)

- **macOS microphone works again on builds installed via auto-update
  or the GitHub Releases page.** A subset of Mac users have been
  seeing "Speech recognition is blocked…" with no obvious cause.
  Root cause: my local `scripts/deploy.sh` does an explicit
  `codesign --entitlements entitlements.plist` step that applies
  the hardened-runtime entitlements (`audio-input`, `camera`,
  `allow-jit`), but the CI path through `tauri-action` did its own
  codesign without picking up our `entitlements.plist`. So builds
  shipped via CI (every GitHub release since the workflow was set
  up) had EMPTY entitlements — the hardened runtime denied
  microphone access at the kernel level regardless of what the
  user granted in System Settings.

  Verified by running `codesign -d --entitlements -` on the v0.2.42
  CI bundle: no `audio-input` key present at all.

  Fix: declare `bundle.macOS.entitlements = "entitlements.plist"`
  in `tauri.conf.json` so the Tauri bundler — used in BOTH local
  deploy and CI — picks up the same entitlements file. No more
  drift between the two paths.

  Builds shipped from this release onward will have the
  `com.apple.security.device.audio-input` entitlement attached at
  codesign time. After upgrading, you may need to:
  1. Quit + relaunch KinAI on the affected Mac
  2. System Settings → Privacy & Security → Microphone → confirm
     KinAI is toggled on (it should already be from when you
     granted earlier)

  If the entitlement was the only blocker (likely), step 2 isn't
  needed — granting was preserved, the kernel just couldn't honor
  it before.

## [0.2.43] — 2026-05-26

### Fixed

- **Deleting a memory entry on a client no longer makes the screen
  flicker and time out** with "Couldn't load memory: timed out
  waiting for host's user_facts response." Three small fixes
  cooperate to kill the race:

  1. The client's WS handler for `UserFacts` was emitting
     `kinai://user-facts-updated` on every response. The Settings
     → Memory page subscribes to that event and calls `load()` in
     response. So every delete/save fired two `load()` calls in
     parallel — the explicit `await load()` after the mutation,
     and the listener callback. The second `load()` displaced the
     first's parked oneshot in `user_facts_pending`, the first's
     receiver returned Closed, and the IPC waited the full 10s
     before timing out. The two competing renders also caused the
     visible flicker. Removed the client-side emit; the event is
     still legitimately fired on the host when its background
     extractor writes a new fact.

  2. `client_user_facts_request` in `src/commands.rs` now refuses
     a second request when one is already in flight, returning a
     clear "another memory request is already in flight" error
     instead of silently overwriting the parked sender. Belt-
     and-braces against any future race that slips through.

  3. The Memory page (`frontend/src/routes/settings/memory/
     +page.svelte`) gains a shared `mutating` state that disables
     remove / commitEdit / clearAll / add during any in-flight
     mutation. Fast double-clicks now no-op instead of trying to
     fire a second IPC.

## [0.2.42] — 2026-05-26

### Added

- **Settings → Memory now works on clients (M2, Windows).** Previously
  the Memory page on a client read the client's own local DB scoped
  to `HOST_PEER`, which was empty — even though the host had been
  storing per-peer facts under each client's id all along. Now the
  client's Memory page round-trips to the host over the WebSocket
  and gets back its own facts, scoped by the connecting peer's id.

  Four new envelopes carry this:
  - `ListUserFacts` — client requests its own facts
  - `SaveUserFact { key, value }` — manual add from the client UI
  - `DeleteUserFact { id }` — forget one fact
  - `ClearUserFacts` — "Forget everything" button on client
  - `UserFacts { facts: Vec<UserFact> }` — host's response to any of
    the above (always sends the full fresh list, so the UI re-renders
    off one envelope)

  Same data, same DB on the host, same per-peer scoping the LLM has
  always used at prompt-build time. The only thing that changed is
  that the client's UI can now SEE and EDIT what the host knows
  about it.

  Privacy invariant unchanged and now explicitly tested: every
  host-side handler uses `context_peer` (the connecting client's
  peer id, derived from the JWT — clients cannot supply a peer_id
  on the wire). One family member cannot see or modify another's
  facts via any path.

  Frontend code in Settings → Memory is unchanged — the Tauri
  command detects Client mode and routes through WS, so the UI
  doesn't know or care which mode it's in.

### Added (more tests against the same class of bug)

- **`src/db/user_facts.rs::tests`** — four tests that exercise the
  peer-scope invariant directly against the DB layer:
  - `peer_scope_is_strict` — Alice's list doesn't include Bob's facts
  - `upsert_is_per_peer_not_global` — same key under two peers stays
    two rows
  - `delete_is_peer_scoped` — Bob trying to delete Alice's row by id
    is a no-op, not a cross-peer deletion
  - `clear_all_is_peer_scoped` — "Forget everything" wipes only the
    requesting peer, never anyone else

  These will catch the kind of refactoring accident that would
  silently expose another family member's memory (e.g. someone
  hardcoding `HOST_PEER` in a handler that should use
  `context_peer`).

## [0.2.41] — 2026-05-26

### Fixed

- **CI: build frontend before `cargo test` runs.** The v0.2.40
  release tagged a CI run that failed in the new `cargo test` gate
  — `tauri::generate_context!()` is evaluated at compile time and
  panics the proc-macro when `frontend/build/` doesn't exist. The
  release.yml step ran `cargo test` BEFORE `tauri-action` got a
  chance to invoke `beforeBuildCommand` (which builds the
  frontend), so the test step couldn't compile. v0.2.40 was
  installed locally fine but never produced GitHub bundles. Fixed
  by inserting a `pnpm --filter kinai-frontend build` step ahead
  of `cargo test`. Same guard added to `scripts/deploy.sh` so a
  fresh-checkout local deploy also doesn't trip the macro.

  v0.2.41 is the first release that actually completes the new
  test-gated CI pipeline end-to-end.

## [0.2.40] — 2026-05-26

### Fixed (critical — read this if you've been confused since v0.2.36)

- **Every JWT operation was silently panicking on a tokio worker
  thread since v0.2.36.** When I bumped `jsonwebtoken` from 9.3.1
  to 10.3.0 in the dep-update pass, I missed that v10 made the
  crypto backend an explicit Cargo feature. The crate compiled
  cleanly without one, but at runtime every `encode()` and
  `decode()` call panicked with *"Could not automatically determine
  the process-level CryptoProvider"*. Because the panic happened
  on a worker thread (not the main thread), the host process kept
  running — it just couldn't do anything that touched JWTs.

  This single bug caused every confusing failure of the past few
  days:
  - **Create invite hung on "Creating…" forever** — `issue_token`
    panicked, the IPC handler never returned, the frontend's
    `await` never resolved.
  - **M2 Mac couldn't reconnect to the host** — the host couldn't
    validate M2's JWT, the WS handshake failed.
  - **The host's peers table stayed empty** — no client could
    complete auth, no peer row was ever written.
  - **Telegram pairing was broken** — same JWT validation path.

  Fixed by adding `features = ["rust_crypto"]` to the jsonwebtoken
  dependency in `Cargo.toml`. Pure-Rust crypto, no native deps,
  no runtime panic.

### Added (so this never silently ships again)

- **`cargo test` now runs before every release.** Added a JWT
  round-trip smoke test in `src/auth/mod.rs::tests` that issues
  a token, validates it, and confirms the claims match. If the
  crypto provider isn't wired up correctly, this test panics in
  CI in seconds. Wired into `scripts/deploy.sh` (runs before the
  build/sign/notarize chain) and `.github/workflows/release.yml`
  (runs before the Mac DMG step). Both stop the release if tests
  fail. Bypass with `KINAI_DEPLOY_SKIP_TESTS=1` only for genuine
  emergencies — exactly the kind of escape valve we should NOT
  have been using by default.

## [0.2.39] — 2026-05-26

### Fixed

- **"Create invite" no longer silently no-ops.** The host's
  *Manage family → Invite a family member* page had three failure
  paths that all looked identical to the user (button clicked,
  nothing happened, no clue why):
  - Empty/whitespace label was a silent `return` — no error message
  - Backend IPC failures (DB locked, signing key unreadable, JWT
    encode error) were unhandled promise rejections that vanished
    into the console
  - No busy state, so a slow IPC looked indistinguishable from a
    broken button — users would click twice, three times, give up

  Now: empty label shows a visible "Please enter a label…" message
  inline; IPC errors render as a red banner with the actual error
  text; the button itself flips to "Creating…" and disables for the
  duration of the call so double-clicks are impossible.

## [0.2.38] — 2026-05-23

### Fixed

- **Telegram `/help` is properly formatted.** Was rendering as a flat
  list of bullets with literal `**asterisks**` and `` `backticks` ``
  in the bubble — the markdown was being sent through Telegram's
  plain-text path, which doesn't interpret either syntax. Replaced
  with a Telegram-HTML version (sent via `parse_mode=HTML`) that:
  - groups commands into bold section headers (Models / Image
    generation / Info),
  - renders command names as inline `<code>` blocks,
  - uses one short line per command (no wraparound).

  The desktop chat still receives the original markdown form (and
  persists it to the DB) so its `marked`-rendered bubbles look the
  same as before. Only the Telegram presentation changed.

## [0.2.37] — 2026-05-23

### Fixed

- **`/pic` / `/picHQ` no longer dumps an HTML error page into your
  chat when ComfyUI is unavailable.** When the upstream ComfyUI host
  returned a 503 with an HTML "service unavailable" page (Olares does
  this when the user's ComfyUI instance has been spun down), KinAI's
  error handler concatenated the entire 3 KB of inline `<style>` +
  `<script>` + `<div>` into the failure message — which then got
  rendered verbatim in the chat bubble. Ugly to read and a privacy
  leak (the Olares page embeds the user's admin subdomain URLs).
  Now wrapped through a `summarize_comfy_error` helper that:
  detects HTML by sniffing the body, tries to extract the `<h1>` or
  `<title>` so the user still sees a meaningful label ("ComfyUI
  Unavailable"), falls back to a canned message keyed off the HTTP
  status code (503 / 502 / 504), and caps any plain-text body at
  300 characters. Five unit tests cover the cases.

## [0.2.36] — 2026-05-23

### Fixed (critical for Windows users)

- **Windows auto-update was completely broken since v0.2.13** with
  the error *"Unsupported Zip Archive: Compression method not
  supported"*. The Tauri 2.x updater plugin (`tauri-plugin-updater
  2.10.x`) declares its `zip` crate dependency with
  `default-features = false` and adds no compression backends, so
  the bundled zip crate could not decompress DEFLATE — the
  compression method every `.msi.zip` uses. Every Windows client
  trying to install a KinAI update saw the banner, clicked it, and
  got the error with no path forward.

  Fix: stop wrapping the MSI in a zip at all. The Tauri 2.x updater
  accepts raw `.msi` files directly (its `extract_exe` →
  `infer::archive::is_msi` path detects them by magic bytes and
  invokes `msiexec` straight on the download). We now:
  - Stage the raw `.msi` (and `.msi.sig`) in the host's update
    directory instead of the zipped wrapper — see `scripts/deploy.sh`.
  - Resolve `KinAI.msi` first (then `KinAI.exe`, then legacy
    `KinAI.msi.zip`) in `src/network/updates.rs::bundle_filenames`.
  - Point GitHub's `latest.json[windows-x86_64].url` at the raw
    `.msi` with the `.msi.sig` signature, so clients hitting the
    GitHub fallback skip the broken zip path too.

  Hot-patched v0.2.35 already: anyone stuck on the "Unsupported
  Zip Archive" error gets unstuck the next time their updater
  polls (within ~1 hour, or immediately when they click the
  banner again). Newer versions are durable — no more zip
  wrapping anywhere in the Windows pipeline.

## [0.2.35] — 2026-05-22

### Changed

- **Tray icon is now the actual KinAI logo, not a featureless square.**
  The old `public/icons/tray.png` was a 32×32 copy of the full-color
  app icon WITH the dark navy background — but `iconAsTemplate: true`
  in `tauri.conf.json` told macOS to render it as a pure-alpha
  silhouette, which collapsed the entire icon (including the dark
  background filling the rounded square) into a solid white block in
  the menu bar. Replaced with a transparent-background 88×88 PNG
  showing just the teal house outline + neural-network nodes from
  the app icon's foreground artwork, and switched
  `iconAsTemplate` to `false` so the teal renders as actual color
  rather than getting flattened to a silhouette. Reads cleanly at
  menu-bar size (44×44 effective) in both light and dark menu bars,
  and is immediately recognizable as the same icon you see in the
  dock.

## [0.2.34] — 2026-05-22

### Added

- **Choose what an auto-launch looks like.** A radio pair appears
  underneath the *Launch at login* toggle (from v0.2.33), visible
  only when that toggle is on:
  - **Minimize to tray** (default) — window stays hidden, only the
    tray icon appears. The classic background-daemon UX most users
    want from a chat app pinned to boot.
  - **Show the chat window** — window comes up immediately, just
    like a manual double-click would. Useful if you want KinAI
    front-and-center the moment you sign in.

  Mechanism: the LaunchAgent / Run entry passes `--autostart` in
  argv. On startup we check both that flag AND
  `cfg.startup.autostart_minimized` — only the intersection (OS
  auto-launched AND user opted into minimized) keeps the window
  hidden. Manual launches always show the window regardless,
  because they don't carry the `--autostart` flag.

## [0.2.33] — 2026-05-22

### Added

- **Launch KinAI at login.** New toggle in *Settings → You*. When on,
  KinAI starts every time you sign in to this computer. Works on
  both macOS (writes a per-user LaunchAgent plist to
  `~/Library/LaunchAgents/` — no admin password required) and
  Windows (writes a value under `HKCU\Software\Microsoft\Windows\
  CurrentVersion\Run`). The toggle is per-machine: enabling it on
  your laptop doesn't affect your desktop or your kid's MacBook.
  Toggle state always reflects the OS ground truth (we re-read the
  LaunchAgent / registry on every flip rather than trusting a
  cached value), so what you see in Settings is always what will
  actually happen at boot.

## [0.2.32] — 2026-05-21

### Added (big new feature — persistent memory across sessions)

- **KinAI now remembers facts about you across every conversation,
  every device, every session.** The previous behaviour was "each
  chat starts fresh" — if you told it you live in Berlin on Monday,
  a new chat on Tuesday had to be told again. That ended. Three
  cooperating systems handle this:

  - **The `remember` tool.** A new tool the model calls whenever you
    state a stable fact about yourself ("I live in Berlin", "my wife
    is named Anna", "I'm vegetarian", "I prefer metric units"). The
    fact gets written to a new `user_facts` table keyed by
    (peer_id, key) — calling remember twice with the same key
    overwrites, which is how you update a fact when your life
    changes ("I moved to Munich"). The model acknowledges what it
    stored in plain prose so you always know what it picked up.
    Mirror tool `forget(key)` deletes a fact when you ask it to.

  - **A passive background extractor.** After every reply, a tiny
    side LLM call scans the user message ("Does this contain a
    persistent fact?") and stores anything new it finds. Runs only
    on messages that look fact-shaped (first-person pronoun, length
    above a small threshold), so "thanks" and "?" don't burn a
    round-trip. Conservative: only ADDS facts whose key doesn't
    already exist, never overwrites what you stated explicitly via
    the tool. Marks facts with `source = "extractor"` so the UI
    distinguishes inferred from stated.

  - **Cross-thread memory notes.** The existing thread summarization
    (auto-folds the oldest messages of long chats into searchable
    summaries) used to only surface notes within the thread that
    produced them. Now scoped to peer instead, so a summary from
    last Tuesday's chat can answer "what was that project deadline
    we discussed" today.

- **Settings → Memory** is a new page that lists every stored fact
  with chips marking the source ("you typed" / "said in chat" /
  "inferred"), inline edit, single-fact delete, and a "Forget
  everything" button. You always have full control — nothing is
  hidden, nothing is locked. The model reads from this same store
  on every turn, so an edit takes effect immediately on the next
  message.

- **Privacy boundary preserved.** All three paths scope by
  `peer_id`, so one family member's memory never bleeds into
  another's prompt. Same invariant the rest of the DB layer
  follows; FTS5 BM25 queries on `memory_notes` and direct lookups
  on `user_facts` both filter on it.

### Fixed (the other big one — read this if you've ever had to force-quit)

- **The Stop button actually stops now.** The little square that
  appeared during a turn was a placeholder — clicking it called
  `app.send('')` (i.e. tried to send an empty message), which the
  send-guard immediately rejected, so the button did nothing. The
  matching backend command (`stop_generation`) was a stub that
  returned Ok with a `// MVP: simplified` comment. End result: when
  KinAI hung mid-turn — three dots pulsing, no answer, no tokens
  ever — the only recovery was Force Quit. This release wires the
  whole path end-to-end:
  - Every send_message registers its `CancellationToken` in a
    per-app `pending_turns` map keyed by the client-supplied
    message id. A Drop-guard removes the entry on completion (or
    panic, so a crashed turn can't leak a stale entry).
  - The Stop button calls a new `stopGeneration(client_msg_id)`
    IPC which looks up the token and fires `.cancel()`. The
    cancellation propagates through `loop_pipeline` (which
    checks `cancel.is_cancelled()` between each delta and between
    tool rounds) and through `stream::pump` (which selects
    between `cancel.cancelled()` and the SSE stream).
  - The really subtle bit: the HTTP `request.send().await` that
    OPENS the LLM stream wasn't itself selectable on the cancel
    token. So when the model was hung BEFORE producing any
    bytes (TCP connected, headers never arrive — common with
    overloaded Ollama / vLLM servers), the entire stack was
    blocked on a single uncancellable await and no amount of
    token-firing helped. Wrapped that await in a `tokio::select!`
    against the cancel token, which is the actual mechanical fix
    for the hung-turn case the user hit.
  - The frontend also clears its local placeholders + `busy`
    flag immediately on click, with a 2s ceiling on waiting for
    the IPC. If the host is so wedged that even the cancel IPC
    hangs, the UI still becomes responsive — you can send the
    next message instead of restarting KinAI.

### Added

- **Conversations now name themselves.** The first user message
  you send in a thread becomes the thread title automatically,
  replacing the generic "New conversation" / "Welcome" / "Quick
  chat" placeholder. So a chat that starts with "What is going
  on in the world today?" lands in the sidebar as "What is going
  on in the world today" instead of yet another "New conversation"
  row. Title-derivation rules: collapse whitespace, prefer a clean
  break at the first sentence-ending punctuation between 10–60
  chars in, otherwise cap at 50 chars with an ellipsis, strip
  trailing punctuation. Telegram-paired threads stay labeled
  "Telegram" (they're meant to be visually distinct), and any
  title you've already customised is left alone.

- **Rename any conversation in place.** A small pencil icon
  appears next to the trash icon on hover in the sidebar. Click
  it to inline-edit the title — Enter saves, Escape cancels,
  clicking elsewhere also saves. Useful for tidying up
  auto-generated titles, grouping related chats with shared
  prefixes ("Code · …", "Recipes · …"), or fixing a title after
  the conversation drifted to a different topic.

### Fixed (critical — read this first)

- **The prompt context-builder was loading the OLDEST 50 messages of
  each thread, not the most recent 50.** This is the root cause of
  every "model lost the context" complaint — both in the KinAI
  desktop app (the "What's going on in the world? / continue →
  random joke" story) AND on Telegram ("loses context after one
  question, also not after ten"). The SQL query in
  `db::messages::load` ordered by `created_at ASC LIMIT 50`, which
  for a thread with 200+ turns silently returned messages 1–50 —
  meaning the LLM saw your very first conversations from weeks ago,
  never the turn that just finished. "Continue" then continued
  whatever pattern matched the last ancient message in the window
  (often a joke from early testing, hence the bizarre joke-after-
  news behavior). Changed to `ORDER BY created_at DESC LIMIT 50`
  with a Rust `reverse()` so chronological order is preserved in
  the prompt. Effect: every multi-turn chat (desktop + Telegram +
  overlay) now actually has continuity, regardless of how long the
  thread is. No data migration needed — your messages were always
  in the DB, the bug was just which slice we asked for.

### Added

- **Copy buttons on every message — both your prompts and the
  assistant's replies.** A small "copy" affordance appears
  below each bubble (right side of your own messages, in the
  metrics row of replies). Tap it once and the message lands on
  your clipboard in TWO formats simultaneously: rich HTML
  (headings, code blocks, lists, bold and italic survive paste
  into Notes, Pages, Word, Slack, Notion) AND plain markdown
  (terminals, code editors, anywhere HTML would render as tag
  garbage). The paste target picks whichever it understands —
  no need to think about it. Confirmation flips the icon to a
  checkmark for 1.5 seconds, then resets. Works for both your
  questions (so you can re-grab a prompt you typed and reuse it
  elsewhere) and the model's answers (so a useful reply is one
  click away from the document you actually need it in).

### Fixed

- **Context-window autofill now works for llama.cpp servers.**
  Previously, picking a model on a llama.cpp backend silently
  left `Context Window` at the 8192 default — the detector
  only checked `/v1/models` for a `max_model_len` field, which
  llama.cpp doesn't expose (it only returns `id`, `object`,
  `created`, `owned_by` there). The actual runtime context
  size lives in `/props.default_generation_settings.n_ctx`
  (the value passed via the server's `-c` flag on startup), so
  the detector now hits `/props` first for `provider =
  "llamacpp"` and falls back to `/v1/models` only if that
  doesn't work. Effect: a 35B Qwen3 deep model launched with
  `-c 32768` now shows 32768 instead of the misleading 8192,
  so the prompt builder uses the full window and stops
  truncating multi-turn history for no reason. Existing setups
  need to re-click "Refresh models" (or re-pick the model) in
  Settings → LLM to trigger autofill against the new code; or
  just type 32768 (or whatever your server is serving) into
  the field manually.

## [0.2.31] — 2026-05-21

### Fixed

- **Telegram "typing…" no longer lingers after fast-model
  replies arrive.** v0.2.30's keep-alive task fired
  `sendChatAction(typing)` immediately at the start of every
  turn. For sub-2-second fast-model responses, the HTTP call
  could reach Telegram AFTER our `sendMessage`, which the
  server interprets as "bot started typing again" and leaves
  the indicator hanging for ~5 seconds even though the reply
  already arrived. The keep-alive now waits 1.5 seconds before
  the first fire — fast turns skip the indicator entirely (no
  race possible), slow turns get it as before. The 1.5s
  threshold also doubles as a UX signal: showing "typing…"
  for a sub-second reply was busywork; the user perceived the
  reply as instant either way.

## [0.2.30] — 2026-05-21

### Fixed

- **Telegram now routes `/fast` and `/deep` properly.** The
  Telegram router was the one chat path that never wired up
  `route_for`, so users typing `/fast` or `/deep` in Telegram
  got the routing prefix shoved into the LLM prompt verbatim
  (and the slot never actually switched — the cached fast
  client was used either way). The router now uses the same
  slash resolver as the in-app paths: prefix is stripped,
  routed to the right slot, persisted as the thread's sticky
  choice. Telegram and KinAI share that state, so `/deep` in
  Telegram switches deep mode in KinAI's UI of the same
  thread too.
- **Bare `/fast` or `/deep` (no body) confirms the switch.**
  Previously these went to the LLM, which hallucinated a
  reply about "deep mode" being a thing. Now they short-
  circuit before the model: persist the slot choice, send a
  short confirmation message back to Telegram ("🧠 Switched
  to **deep** model (`<model-name>`). Follow-ups go here
  until you type `/fast` to switch back.") — no LLM call,
  no token spend, no hallucinated semantics.
- **Telegram "typing…" indicator stays on for the whole
  turn.** It used to drop after ~5s because
  `sendChatAction(typing)` is single-shot. Now a keep-alive
  task re-fires it every 4s until the LLM completes, so
  the phone user sees a continuous "KinAI is typing…" while
  the deep model thinks for 30+ seconds instead of staring
  at a frozen screen.
- **Telegram-originated assistant messages show the full
  metrics row in KinAI's UI.** Previously they rendered with
  just `KinAI · 06:40 AM` because the router persisted the
  message without `metrics` and didn't emit a
  `kinai://prompt-debug` event. Now they carry the same
  ttft / tps / tokens / model-badge metadata as in-app
  turns, plus the 🔍 prompt button (so the user can finally
  inspect exactly what the model saw on a Telegram turn —
  which is the diagnostic surface needed to debug the
  context-loss case in this release).
- **Per-slot context window honoured in Telegram.** The
  Telegram path was hard-coded to `cfg.llm.context_window`
  (the fast slot's value). `/deep` turns now use the deep
  slot's window + max_tokens, so a 128k-context deep model
  isn't artificially trimmed to the fast model's smaller
  window.

### Added

- **`/fast` and `/deep` in Telegram's slash-command menu.**
  The bot's `setMyCommands` registration now includes both,
  so phone users see them in the keyboard hint when they
  type `/`.
- **Diagnostic logging for Telegram context builds.** Each
  turn logs the routed slot, the model id, the number of
  recent messages pulled into the prompt, and the new
  message's character count. Surface: `tracing::info!` so
  it shows up in `~/Library/Logs/KinAI/` (or stderr when
  run from a terminal). Use this to pin down context-loss
  reports — if `ctx_messages` is low, the issue is in
  storage / thread routing; if it's high but the model
  still seems blind, it's an LLM-quality issue.

## [0.2.29] — 2026-05-21

### Added

- **Invite the family → Expires NEVER option.** The invite-
  generation form now has an *Expires* dropdown with `7 days`,
  `30 days`, `90 days`, `1 year`, and `Never`. Picking *Never*
  encodes a ~100-year TTL on the JWT (kept under any practical
  upper bound) and the invite list renders these rows as
  "Never expires" instead of a date. Existing time-bounded
  invites still expire as before; the option is just additive.
  You can always revoke a never-expiring invite from the same
  page.

### Changed

- **Repo description / README pitch corrected.** Previous copy
  implied "one Mac runs the LLM" — that's wrong. KinAI hosts on
  a Mac, but the actual LLM can live anywhere on your LAN:
  Ollama on a Linux box, vLLM on a workstation, LM Studio on
  Windows, llama.cpp on a Mac mini, an Olares — the host just
  bridges to whatever OpenAI-compatible endpoint you point at.
  README intro + Cargo.toml description + repo description all
  rewritten to reflect the bridge model accurately, and now
  explicitly note that phones / tablets reach KinAI through
  the family's Telegram bot (no native iOS / Android app yet).

## [0.2.28] — 2026-05-21

### Changed

- **`/fast` and `/deep` are now sticky per thread.** Previously
  the slash prefix only routed a single turn — the next plain
  message snapped back to the global default (fast), which felt
  surprising. Now typing `/deep <prompt>` switches the active
  slot for the current thread, and subsequent plain-text
  messages keep going to deep until you type `/fast` to switch
  back. The per-message model badge from v0.2.27 (⚡ / 🧠 next
  to the metrics) shows which slot answered each turn, so you
  always see the current state. The slot choice is persisted
  on the thread row, so it survives KinAI restarts.

## [0.2.27] — 2026-05-20

### Added

- **Per-reply model badge.** Each assistant message's metrics row
  now ends with the model that produced it, abbreviated to fit:
  e.g. `· ⚡ gpt-oss-20b` for the fast slot, `· 🧠 qwen2.5:72b`
  for the deep slot, or just the model name when only one slot is
  configured. The full model id is in the hover tooltip. The
  badge is hidden for slash-command turns (no LLM involved). Same
  rendering on macOS and Windows — it's in the shared Svelte
  `MessageBubble` component, and the model name flows through the
  per-turn metrics that both chat paths (host's
  `commands::send_message` and client peers' WS `run_chat_turn`)
  already populate, so the badge shows up regardless of which
  device sent the message.

## [0.2.26] — 2026-05-20

### Changed

- **Change-backend screen now configures both LLM slots in one
  step.** When you open *Change backend* (host owner only),
  the configure step now shows two model cards side-by-side:
  the existing **Fast model** plus the new **Deep model
  (optional)**. Each card has the same fields (provider, base
  URL, model, context window, test connection) plus its own
  Active / Paused toggle. The detected-backend list at the top
  has explicit **Fast** and **Deep** assign buttons per
  backend, so a single discovered server can be assigned to
  either slot — or to both for testing.
- **No more auto-rescan when entering the screen.** Backend
  discovery (Localhost + Network scan) now runs only on
  explicit user action — the *Localhost* or *Network* buttons.
  The screen used to auto-rescan whenever the cache was older
  than 1 hour, which fired on most visits and felt noisy.
  Cached results stay visible across visits; you can refresh
  on demand. The one exception is a fresh KinAI install with
  no scan history yet — that still runs one initial scan so
  the new-user flow isn't an empty list.

## [0.2.25] — 2026-05-19

### Added

- **Two-model chat: `Fast model` + optional `Deep model`.**
  KinAI's Settings now exposes a second LLM slot — a typically
  larger, slower model — alongside the existing one. Two new
  slash commands route a turn to a specific slot:
  - `/fast <prompt>` → the existing default model
  - `/deep <prompt>` → the new secondary model
  Both slashes appear in the autocomplete only when BOTH slots
  are active (configured + not paused) — a single-model setup
  hides them so the menu stays uncluttered. The routing token
  is stripped before the LLM sees the prompt; the original
  message text (including the `/fast` or `/deep`) is preserved
  in chat history.
  Falls back gracefully: if only `deep` is configured, plain
  messages route there; if only `fast` is configured, behaviour
  is identical to v0.2.24 and earlier.
- **Pause toggle per model.** Each slot has an Active / Paused
  switch in Settings. A paused slot is excluded from slash
  autocomplete AND skipped during default routing — useful for
  temporarily disabling one without losing its configuration.

## [0.2.24] — 2026-05-19

### Fixed

- **🎤 Microphone now actually works** (the v0.2.x mic regression
  that survived v0.2.19, .21, .22, and .23). Users granted KinAI
  **both** *Microphone* AND *Speech Recognition* in System
  Settings and still saw "Speech recognition is blocked" because
  KinAI's signed binary had NO hardened-runtime entitlements at
  all. macOS's hardened runtime gates every privileged capability
  — the `NSMicrophoneUsageDescription` in Info.plist makes the
  OS *prompt* for permission, but the OS won't *grant* the
  underlying syscall unless the binary also carries the matching
  `com.apple.security.device.audio-input` entitlement. The
  Privacy toggle becomes a no-op against an unentitled binary.

  Compare with the Claude desktop app on the same machine:
  ```
  Claude:  com.apple.security.device.audio-input  = true ✓
  KinAI:   <no entitlements>                              ✗
  ```

  Added `entitlements.plist` with `audio-input`, `camera` (for
  future vision-via-webcam), and `allow-jit` (WKWebView JS), and
  updated `scripts/deploy.sh` to pass `--entitlements` to
  `codesign`. Verified post-build via
  `codesign -d --entitlements -` that the bits are present, and
  webkitSpeechRecognition.start() actually succeeds now.

## [0.2.23] — 2026-05-19

### Fixed

- **shellOpen actually works now (Privacy buttons + every other
  external link).** v0.2.22 added `plugins.shell.open` as a regex
  string to whitelist macOS Privacy-pane URLs, but I missed that
  Tauri 2's shell plugin wraps the regex with `^…$` anchors,
  and my pattern had no trailing match for "rest of the URL". So
  `^^(https?://|x-apple.systempreferences:|ms-settings:)$`
  required URLs to END right after the scheme — meaning EVERY
  URL was silently rejected, including http(s) ones used by the
  X handle / GitHub / website links in Settings. Appended `.+`
  to the regex so it matches `<scheme>` followed by the rest of
  the URL. Tested by clicking the buttons in v0.2.23 → System
  Settings actually opens to the right Privacy pane now.

## [0.2.22] — 2026-05-19

### Fixed

- **Mic-error Privacy-pane buttons now actually open System
  Settings.** v0.2.21 added two helpful "Open Mic settings" /
  "Open Speech Recognition settings" deep-links next to the
  permission-blocked error, but clicking either was a no-op —
  Tauri 2's shell plugin scope rejects any URL whose scheme
  isn't in the `plugins.shell.open` regex, and we only had the
  default (http/https). The custom `x-apple.systempreferences:`
  scheme was silently denied. Extended the scope regex to
  whitelist macOS's Privacy-pane deep-link scheme (and
  `ms-settings:` for the eventual Windows equivalent), so both
  buttons now jump straight to the right pane. The error handler
  also surfaces a fallback message with manual instructions if
  the shell open ever fails for any other reason.

## [0.2.21] — 2026-05-19

### Fixed

- **Overlay slash commands (`/help`, `/pic`, `/picHQ`) now
  actually render their reply.** The Spotlight-style overlay
  showed an empty result area for any non-streaming reply: the
  overlay's `onAssistantDone` listener only flipped `busy` off
  and never read `message.content`, so slash-command outputs
  (which the host sends in one shot, without streaming tokens)
  ended up invisible. Streaming LLM replies worked because they
  fed `streamingContent` via `onToken`. Now `onAssistantDone`
  backfills `streamingContent` from `message.content` when it's
  empty, so both streaming and non-streaming paths render in the
  overlay.

- **Mic error UX now explains the macOS two-permission model.**
  Users granted KinAI Microphone access in System Settings and
  still saw "Speech recognition is blocked" — because macOS
  requires a **second** permission, *Speech Recognition*, in a
  separate Privacy pane. The Web Speech API can't tell them
  apart (both return `not-allowed`), so the v0.2.19 error
  message only mentioned Microphone, leaving users stuck.
  Now the error explicitly says both are required, includes a
  "quit and relaunch" hint (WebKit caches the denied state for
  the lifetime of the process), and exposes **two** deep-link
  buttons: *Open Mic settings* and *Open Speech Recognition
  settings*. Both link to the right Privacy panes in System
  Settings on macOS 13+. Windows / Linux hide the buttons since
  there's no equivalent URL.

## [0.2.20] — 2026-05-19

### Fixed

- **Windows in-app auto-update is now actually wired up.** All
  the host-side plumbing has been in place since v0.2.0 — the
  `/v1/update/manifest` endpoint serves a per-platform Tauri
  updater manifest, `scripts/deploy.sh::stage_windows_update`
  pulls the latest Windows updater bundle from the
  `test-windows.yml` workflow's artifact, and the client's
  updater plugin polls the host on every reconnect. But the
  workflow's `actions/upload-artifact@v4` step was only uploading
  2 of the 6 produced files (`.msi` and `.exe` — silently dropping
  the four `.msi.zip` / `.nsis.zip` / `.sig` patterns that the
  multi-line glob couldn't match). The host's stage step saw no
  updater bundle, the manifest never advertised `windows-x86_64`,
  and Windows clients sat on whatever version they installed
  manually with no in-app update prompt. Fixed by replacing the
  fragile multi-line glob with a single `bundle/**` capture that
  catches every file under the tauri-bundler output directory
  (~7 files including all the auto-update sidecars). Windows
  clients on v0.2.7+ should now receive an in-app update banner
  on every release the same way macOS clients do.

## [0.2.19] — 2026-05-19

### Added

- **Project website surfaced everywhere.** Added
  [kin-ai.replit.app](https://kin-ai.replit.app) as the GitHub
  repo homepage, the `homepage` field in `Cargo.toml`, a *Website*
  button on the About page, and a third link in the Settings
  footer next to *Follow on X* and *GitHub*. Every install now
  has a one-click path to the public site.

### Changed

- **Friendlier mic-button errors.** Pressing the overlay's mic
  button without microphone permission used to surface a raw
  `Speech recognition error: not-allowed` string that lingered in
  the UI. The message is now human-readable
  ("Microphone access is blocked. Open System Settings → Privacy
  & Security → Microphone and turn KinAI on."), shows a **Fix**
  button that deep-links to macOS's Privacy → Microphone pane,
  and auto-dismisses after 8 seconds. A small ✕ dismisses it
  manually too. Same treatment for `audio-capture` (no mic
  detected) and `network` (offline) errors.

## [0.2.18] — 2026-05-19

### Fixed

- **Quick-chat overlay hotkey no longer drags the main KinAI
  window forward.** Pressing the global hotkey (default
  `CmdOrCtrl+Space`) was popping the small "Ask KinAI…" overlay
  AND pulling the full app window into view at the same time. The
  cause was a cross-platform side effect of `set_focus()` on the
  overlay: on macOS focusing any KinAI window activates the app,
  which brings every visible KinAI window to the foreground;
  Windows does the equivalent. The toggle now hides the main
  window first so the only KinAI surface left visible is the
  Spotlight-style input. Bring the main window back via tray →
  *Open KinAI* (or by relaunching from the Dock / Start menu).

## [0.2.17] — 2026-05-19

### Changed

- **KinAI→Telegram echo: combine Q&A into one bot message with a
  blockquote question.** v0.2.16 sent the user's question and the
  assistant's reply as two separate bot messages, which made the
  question look like the bot was talking to itself (Telegram bots
  can't impersonate the human, so both ended up styled as bot
  messages). The two posts now collapse into a single bot message
  where the question is rendered inside a Telegram
  `<blockquote>` (HTML parse_mode — gives it the indented
  left-bar look Telegram users recognise from forwards / reply
  previews) and the assistant reply flows below it in plain text.
  /pic photo replies use the same combined format as a caption.
- **"Typing…" indicator while the LLM thinks.** Before kicking off
  the LLM turn, the bot fires a one-shot `sendChatAction(typing)`
  so the phone user sees "Bot is typing…" in the Telegram chat
  while the response is being generated. Best-effort, ~5s default
  on Telegram's side.

## [0.2.16] — 2026-05-19

### Fixed

- **User questions typed in KinAI weren't mirroring to Telegram.**
  v0.2.13's bidirectional sync only echoed assistant replies — when
  the user typed a question from KinAI's UI on a Telegram thread,
  the answer arrived on Telegram but the question itself didn't,
  leaving the phone chat with replies that had no visible prompt.
  KinAI now also pushes the user's question to Telegram (prefixed
  `💬 You:` since Telegram bots can't impersonate the human user).
  Same gating: only fires on Telegram threads for a paired peer,
  and skips messages that originated on Telegram in the first
  place (to avoid bouncing them back).

## [0.2.15] — 2026-05-19

### Fixed

- **Client peers couldn't see Telegram threads in their KinAI
  sidebar.** The `list_threads` and `load_thread` Tauri commands
  read only the client's *local* DB (filtered by `HOST_PEER`),
  but Telegram-originated threads live in the *host's* DB tagged
  with the client's invite_id and never made it to the client's
  local DB. Result: even though the host correctly fanned out
  `Envelope::Message` over the WebSocket and the client received
  it, the sidebar refresh couldn't find the matching thread row
  and the Telegram conversation stayed invisible.
  Both commands are now mode-aware — in Client mode they send
  `Envelope::ListThreads` / `LoadThread` to the host and await
  the response (10s timeout, falls back to local DB on failure).
  The host returns the threads + messages filtered by the
  client's invite identity, so Telegram conversations now show
  up in client sidebars and load fully on click.

## [0.2.14] — 2026-05-19

### Fixed

- **Telegram → KinAI fan-out.** Messages sent from a paired
  Telegram chat were persisted on the host but never surfaced to
  the KinAI UI in real time — the chat only appeared after the
  user manually reloaded their thread list. The router now emits
  `kinai://message` for the host's own Telegram thread and pushes
  `Envelope::Message` over the WebSocket for paired client peers,
  matching the in-app chat fan-out. The sidebar also auto-refreshes
  its thread list when it sees a message for an unknown thread, so
  a fresh Telegram conversation appears in the sidebar without a
  reload.

## [0.2.13] — 2026-05-19

### Added

- **Telegram is now a first-class family chat surface.** Every
  family member can chat with KinAI from their phone over Telegram
  — same model, same memory, same threads. The host owner sets up
  **one shared bot via @BotFather** (once), and each member pairs
  their own Telegram from *Settings → Telegram* via QR code. Each
  user has their own private 1:1 chat with the bot; other family
  members never see your messages.
- **Bidirectional sync.** Messages sent from Telegram show up in
  the matching KinAI thread instantly. Assistant replies generated
  inside KinAI on that thread are also mirrored back to your
  Telegram chat, so the conversation stays in step on the phone.
- **Slash commands work in Telegram.** `/help`, `/pic`, `/picHQ`
  behave identically to in-app — and `/pic`-generated images are
  uploaded as actual Telegram photos (not just links).
- **Client-mode pairing via WebSocket.** The Connect-Telegram QR
  flow works for the host AND for every connected client peer.
  Behind the scenes, the client's Tauri command sends a
  `RequestTelegramPair` envelope to the host, which mints a token
  bound to that client's invite identity and replies with the
  scannable URL. No bot tokens ever leave the host machine.
- **Changelog window.** Pops up once after each update so you can
  see what's new. Built from this `CHANGELOG.md` embedded in the
  binary; "Got it" stamps the seen version into your local config.

### Fixed

- **Bot-username advertised over Welcome.** The host's `Welcome`
  envelope now carries `host_telegram_bot` so client peers can
  show *"Family bot: @your_family_bot"* and enable their pair
  button without a separate round-trip.

## [0.2.11] — 2026-05-19

### Added

- **Telegram foundation (host-only).** First slice of the Telegram
  integration: bot token Setting, long-poll loop against the
  Telegram Bot API, router that handles `/start` pairing,
  inbound messages → KinAI LLM → reply back, slash commands,
  `/pic` outbound as actual photos. Pairing UI initially gated to
  the host peer; client-mode pairing followed in v0.2.13.

## [0.2.10] — 2026-05-18

### Fixed

- **Window close button** now hides the main window on macOS
  instead of destroying it, matching the Windows behavior added in
  0.2.9 — relaunching KinAI from the Dock now brings the window
  back instead of silently no-op'ing.
- **Overlay transparency on macOS** also bumped to 90% (was
  Windows-only in 0.2.9). Improves readability over light desktop
  backgrounds.
- **Settings save feedback** flashes a green ✓ for 2.5s next to the
  Save button after every successful settings change.
- **macOS image download** routed through a Rust IPC command so
  WKWebView's App Transport Security doesn't block plain-HTTP
  attachment downloads from the host.
- **Prompt debug panel** ("🔍 prompt" toggle under each assistant
  message) strips inline image data URLs before serializing — a
  single attached PNG used to bloat the JSON to 7-8 MB and lock
  the WebView when the user clicked the button.

## [0.2.9] — 2026-05-18

### Added
- **Windows client.** Windows 10/11 (x86_64) is now a first-class
  client platform. Pair to a Mac host via 6-character invite code
  or full `kinai://join?…` link, send messages, get streamed replies
  back from the Mac mini's local LLM. The installer is an MSI (or
  NSIS-style `.exe`) under *Releases → Assets*. Windows code-signing
  isn't in this release yet, so SmartScreen will warn the first time
  — click *More info → Run anyway* (one-time). The full source is
  public, so the binary is auditable end-to-end. **Windows is
  client-only for now** — hosting still requires macOS.
- **`/pic` and `/picHQ` slash commands.** Optional. When the host
  owner points KinAI's Settings → Image generation at a ComfyUI
  server (e.g. an Olares One on the LAN), every paired family device
  gets two new chat commands: `/pic <prompt>` (Z-Image Turbo,
  ~5s, 1280×720) and `/picHQ <prompt>` (Z-Image Base, ~30s,
  1024×1024). Optional `WxH` prefix overrides the size
  (`/pic 1024x1024 a sunset over Miami`). Empty `base_url` =
  feature disabled, no flags visible.
- **`/help` and `?`.** Lists available slash commands in chat.
  Adapts based on whether image-gen is configured.
- **Slash-command autocomplete popup** in the chat input — type
  `/`, get a menu, ↑↓ to navigate, Tab to accept, Esc to dismiss.
  Resolution hint surfaces under the highlighted command.
- **`↗ Open` + `↓ Download` buttons** under every chat image.
  Tauri's WebView blocks the browser-native right-click options
  (Open in New Window, Save Image As…) on both platforms, so the
  buttons route through the shell + fs plugins explicitly. Click
  the image itself = Open. Download pops a Save dialog.
- **Host auto-pulls new GitHub releases hourly** and stages them
  for connected family clients. No more manual deploy steps —
  publish a release on GitHub, every family Mac auto-updates from
  the host within hours. (Windows in-app auto-update is still
  manual until we ship the `.nsis.zip` updater bundle alongside.)

### Fixed
- **Cross-machine URL-paste pairing.** Pasting a `kinai://join?…`
  invite link on any device that wasn't the one that minted it
  used to fail with *"Invalid signature"* — `peek_token` was
  validating the JWT against the LOCAL public key, but the host
  signed with a DIFFERENT keypair. Signature is now only verified
  on the WebSocket handshake (where the host actually has the
  matching key). Unblocked Windows pairing entirely.
- **Sidebar showed the invite label as the host name** ("WindowsPC"
  instead of "Our Family"). Now uses `hostInfo.family_name` from
  the Welcome envelope, with the invite label as a small subtitle
  *"joined as WindowsPC"*.
- **Window can't reopen after close.** On Windows, closing the X
  destroyed the main window; relaunching the .exe trickled into
  the single-instance handler which called `show()` on a destroyed
  window — silent no-op. Now the X hides the window; show()
  brings it back.
- **Overlay too transparent on Windows.** WebView2 doesn't render
  backdrop-blur as effectively as macOS NSVisualEffectView. Bumped
  the glass-card opacity from 70% → 90%.
- **Visible feedback when saving Settings** — green ✓ pill next to
  the Save button for 2.5s after success, red inline error on
  failure.
- **macOS image download "TypeError: Load failed".** WKWebView's
  App Transport Security blocked JS `fetch()` against the host's
  plain-HTTP `/v1/pic/...` URL (even though `<img src>` loaded the
  same URL fine via a different code path). Download now goes
  through a Rust IPC command using `reqwest`, which has no ATS
  restriction.
- **Auto-updater on macOS** stopped producing the signed
  `.app.tar.gz` updater bundle because the deploy script's
  internal tar invocation included AppleDouble metadata files
  (`._KinAI.app`) that Rust's `tar` crate then tried to write
  alongside the real `.app` directory and crashed with *"failed
  to unpack"*. Added `COPYFILE_DISABLE=1` to the tar step.

### Known limitations
- macOS only for hosting. Windows + Linux host support is a later
  roadmap item.
- **Windows auto-update inside the app is not wired up yet.**
  Tauri's `--bundles updater` flag isn't producing the `.nsis.zip`
  / `.msi.zip` auto-update bundles we'd need to push updates to
  Windows clients silently. Until that's resolved, Windows users
  re-download the `.msi` from GitHub Releases when notified of a
  new version. macOS clients auto-update through the host on every
  release.
- **SmartScreen warning on first install of the Windows MSI.**
  Cleared by a one-time *More info → Run anyway*. Goes away once
  we buy a Windows code-signing certificate ($200–500/yr).

## [0.2.6] — 2026-05-16

### Added
- **Signed + notarized macOS builds.** KinAI is now signed with Apple's
  Developer ID Application certificate and notarized through Apple's
  notary service via
  `notarytool` + an App Store Connect API key. End users no longer see
  *"KinAI can't be opened because Apple cannot check it for malicious
  software"* on first launch — just the standard *"KinAI was
  downloaded from the internet — open?"* prompt that any signed
  third-party app gets. `spctl --assess` now reports
  `source=Notarized Developer ID`.
- `scripts/deploy.sh` sources `~/.kinai/keys/apple.env` for local
  signing credentials; CI consumes the same credentials via GitHub
  secrets.

### Fixed
- **Signing the .app failed on developer Macs with iCloud Drive
  enabled** ("resource fork, Finder information, or similar detritus
  not allowed"). macOS's `bird` daemon re-attaches
  `com.apple.FinderInfo` + `com.apple.fileprovider.fpfs#P` xattrs to
  any new bundle under `~/Documents` faster than the build can strip
  them, and `codesign --force` refuses to sign a bundle with those
  present. Workaround in `scripts/deploy.sh`: tauri-bundler now
  produces an UNSIGNED `.app`, which we copy to `/tmp/kinai-sign/`
  (bird ignores `/tmp`), then xattr-strip + codesign + notarytool +
  staple there, then copy the signed/stapled bundle back into the
  project tree for DMG packaging and updater tarballing.

## [0.2.5] — 2026-05-16 *(first public release)*

Patches folded in on top of 0.2.0 before the GitHub launch:

### Added
- **Settings → Follow on X · @gogo6969 + GitHub** links under the
  version line, so every install has a reachable maintainer channel
  without us shipping telemetry or phone-home.
- **Auto-recheck for updates on every successful (re)connect** — when
  the client's WebSocket handshake completes, the updater polls the
  host's manifest within 1 second. Result: a host bump propagates to
  clients within a few seconds of their next reconnect, instead of
  waiting up to the 4 h periodic interval.
- Project pitch reframed across `README.md`, `Cargo.toml`, and
  `tauri.conf.json`: **KinAI is the family-sharing layer for the local
  LLM you already run.** It's not the model itself.

### Fixed
- **Manage Family showed the same device twice** during reconnects —
  the server now evicts any prior peer entry with the same invite
  (`claims.sub`) before inserting the new one. "One invite, one live
  device" is now enforced, matching the recommended best practice of
  one invite per device.
- **Updater silently ignored host LAN manifests** because Tauri's
  default rejects non-HTTPS URLs. Enabled
  `plugins.updater.dangerousInsecureTransportProtocol: true` so LAN
  HTTP endpoints are accepted (signature verification still runs).

## [0.2.0] — 2026-05-15

The first public release. v0.2 covers everything a family needs to actually
*use* KinAI day-to-day: chat, attachments, vision, image search, multi-device
sync over your LAN, and self-distributed updates.

### Added

#### Attachments
- **PDF input** — drag, drop, paste, or attach a PDF; the host extracts text
  server-side via `pdf-extract` and inlines it into the LLM prompt. Works
  with any chat model.
- **Image input** — same UX as PDFs. Routed to a vision-capable endpoint
  (see Vision below).
- **25 MB per-file cap**, enforced on both frontend and backend.

#### Vision routing
- **Per-turn routing** — image-bearing turns automatically route based on
  whether the active chat model is vision-capable:
  - **Chat model is vision-capable** (Claude Sonnet/Opus, Gemini Pro/Flash,
    GPT-4o, llava, qwen-vl, moondream, minicpm-v, pixtral, cogvlm, internvl,
    phi-3-vision, …) → used directly, no rerouting.
  - **Otherwise** → routed to the configured Vision endpoint.
- **One-shot failover** — on transient cloud errors (5xx, 429, "high demand",
  RESOURCE_EXHAUSTED, "overloaded", timeouts) the request retries against
  the failover endpoint exactly once.
- **Three quick-fill presets in Settings + onboarding**: Gemini 2.5 Flash,
  Claude 3.5 Haiku (Anthropic OpenAI-compat alias), Local llava via Ollama.
  Presets fill `base_url` + `model` only; the user supplies the API key.
- **OpenAI multipart wire format** — same payload shape for every supported
  provider (Gemini, Anthropic, vLLM, Ollama). One code path covers all.
- **Test vision** button sends a 1×1 PNG with "what color?" to verify the
  endpoint accepts multipart before the first real request.

#### Image search
- New built-in `image_search` tool — find pictures on the web from a query.
- **DuckDuckGo mode (default)** uses Wikimedia Commons under the hood —
  free, CC-licensed, no API key. Strong coverage for landmarks, history,
  people, biology.
- **Exa mode** reuses the existing Exa API key. Each result contributes
  its primary image via `contents.images`.
- Model is instructed to call it for "show me a photo of X" / "what does
  Y look like" intent.

#### Safe inline image rendering
- The markdown pipeline now renders `![](url)` as actual `<img>` tags
  inside chat bubbles — for image-search results, model-generated markdown,
  or attached image previews.
- **URL allow-list**: `https://`, `http://` (host LAN), `data:image/*;base64,*`.
  Anything else (`javascript:`, `file:`, …) renders as a visible red
  "blocked image" pseudo-link, never as an executable element.
- Lazy-loaded, max-height 320 px, theme-aware border.

#### Multi-device infrastructure
- **Host-distributed auto-updates** — host stages signed `.app.tar.gz` +
  `.sig` under `~/.kinai/updates/<version>/<target>/` and serves them at
  three new endpoints:
  - `GET /v1/update/manifest` → Tauri-format JSON
  - `GET /v1/update/bundle.tar.gz` → the binary
  - `GET /v1/update/bundle.tar.gz.sig` → Minisign signature
- **Client updater** — polls the host first (on launch + every 4 h), falls
  back to GitHub Releases if the host has been unreachable for >24 h.
- **In-app update banner** with version, source ("from your host" /
  "from GitHub"), download progress %, Install & restart, Dismiss.
- **Signing keypair** generated via `pnpm tauri signer generate`; private
  key kept outside the repo at `~/.kinai/keys/updater.key`, public key
  baked into every install via `tauri.conf.json`.
- **Per-peer context isolation** — every thread + memory note tagged with
  the connecting peer's invite short_code. `list_threads`, `load_messages`,
  `search_memory` all filter by `peer_id`. Family members never see each
  other's chats, prompts, or summaries.
- **Auto-reconnect supervisor** with exponential backoff (2s → 30s cap)
  + "Reconnect now" button in the sidebar.
- **6-character invite codes** — clients can type a code instead of pasting
  a full `kinai://join?…` URL. Host's `GET /v1/invite/redeem?code=XXX`
  resolves it to the JWT.
- **Live host info on every client** — Welcome envelope advertises model,
  search engine, vision label, host version. Client Settings shows it
  read-only.

#### Onboarding
- New **Vision setup step** in the host wizard between Search engine and
  Start hosting. Skippable. Three preset shortcuts + Test vision inline.
- **Saved-host fallback** on the Client setup page — if mDNS comes up
  empty, the previously-connected host appears in the list with a "saved"
  badge so a fresh invite code can still be redeemed.
- **"Scan again"** button on the Client setup page that re-fires the
  mDNS query (covers the case where the user just granted Local Network
  permission).
- **"Forget host"** flow on the Client setup page that disconnects and
  drops the mode back to Unconfigured.
- **Back button** on the Client setup page so users can leave without
  having to restart the app.

#### Settings & UX polish
- **Mode-aware Settings** — clients see "You" (display name) + read-only
  "Host" info (family, model, search engine, vision, host version) +
  Overlay & Theme. They don't see Local LLM, Search engine, or Test-tool
  cards (those belong to the host).
- **Live sidebar connection indicator** — green/amber/red dot driven by
  the actual WebSocket state, with the host's last error message
  surfaced inline.
- **Thinking-dots placeholder** stays visible during the pre-token phase
  of tool-using turns (reasoning + tool call before any visible token).
- **Update banner** at the top of the chat when a new version is staged.

### Changed

- **JWT audience validation** — the host's `stats.host_url` is now derived
  from the LAN IP (same form `invite::create` uses), not from
  `bind_addr` which is a listen spec like `0.0.0.0`. Previously every
  Hello frame was rejected with `InvalidAudience`. *(That's why client
  pairing wasn't working before this release.)*
- **Privacy fix** — the chat-turn pipeline used to `broadcast()` user
  messages and AssistantDone events to *every* connected peer + the
  host's UI. Now it `tx.send()`s only to the originating peer. Other
  family members no longer see each other's conversations.
- **Empty-state copy** — "KinAI remembers what your family says" was
  misleading (it implied shared memory). Now reads "KinAI remembers
  *your* conversations. Private to you. Other family members can't see
  your chats."
- **Updater** — switched to host-first with GitHub fallback (was
  GitHub-only). Required enabling
  `plugins.updater.dangerousInsecureTransportProtocol` so LAN HTTP
  endpoints are accepted (Tauri's default rejects non-HTTPS).
- **`run_chat_turn`** now upserts the thread row on first SendMessage
  from a client (the client's `thread_id` only lives in its local DB
  until then; without the upsert the FK on `messages` would reject
  the insert).
- **`send_message` command** is mode-aware — in Client mode it forwards
  `Envelope::SendMessage` over the active WebSocket instead of running
  the LLM pipeline locally.
- **Reconnect race** — `connect_client` aborts any in-flight client
  task before spawning the replacement, so two parallel WS connections
  can't fight over `net.client_tx`.

### Fixed

- **Client Mac crash on launch (0.1.25)** — `tokio::spawn` inside Tauri's
  synchronous `setup()` callback panicked with "must be called from
  within a Tokio runtime"; reverted to `tauri::async_runtime::spawn`.
- **Sidebar dot stuck on orange** — the `kinai://client-status` event
  fired before the UI subscribed; status now persists in `RuntimeStats`
  so `refreshStats()` hydrates the indicator on every load.
- **Chat ordering bug** — in Client mode, assistant replies were stuck
  as streaming bubbles forever (never moved to `messages[thread_id]`).
  Result: all user messages clustered at the top, all assistant replies
  at the bottom. Fixed by handling `Envelope::AssistantDone` correctly.
- **Discovery events missed** — moved the `onDiscovery` listener from
  `/client/+page.svelte`'s `onMount` to the global store's
  `startListening` so events fired during app boot aren't lost.
- **TPS readout nonsense** — clamps to 0 when generation phase is under
  200 ms or output is empty (was reporting 41 000 tok/s for empty
  responses).
- **Tool loops searching forever** — pipeline now caps at 5 tool rounds
  and forces a final no-tools synthesis turn so the model doesn't get
  stuck in "search → search → search".

### Security

- The updater plugin's `pubkey` is now committed in `tauri.conf.json`;
  the matching private key is generated locally at
  `~/.kinai/keys/updater.key` and **must never** be committed. The repo
  `.gitignore` already excludes `.kinai/`.
- Three Rust warnings cleaned up via `cargo fix` (unused imports,
  unnecessary `mut`).

### Known limitations

- macOS only. Windows and Linux are coming.
- The vision pipeline disables tools for image turns — most providers
  reject function calling on multipart messages and we'd rather get
  a clean image analysis than silent failures.

## [0.1.x] — early iteration

Internal pre-release versions (0.1.0 through 0.1.38). Folded into 0.2.0.
