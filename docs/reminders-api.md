# The reminder API

Since 0.2.125 a program can add a reminder without going through a
conversation. Until then the only way in was to ask KinAI, which means a
model had to understand you first — fine for a person typing a sentence,
useless for a cron job, where the same words can produce a reminder, a
clarifying question, or nothing at all. These three routes are
deterministic.

It is **not** a calendar API. There are no events, no durations, no
all-day, no location, no attendees. A reminder is one piece of text and one
moment, belonging to one person. "Calendar" is the name of the page that
lists them.

---

## Getting a key

**Manage family → API keys.** Give it a name, press Create, copy the
token. That token is the credential — there is no code to type, and the
key's own six-character code is deliberately *not* redeemable over the
network, because a guessed code resolving to it would grant more than any
family invite does.

The key lands in the same table as your invites, so the **Revoke** button
on that page covers it like anything else.

What a key can and cannot do:

| | |
|---|---|
| write reminders to **your own** calendar | yes |
| read and act on **your own** reminders | yes |
| open a chat socket | **no** — refused at the handshake |
| read anyone's messages | **no** |
| write to another family member's calendar | **no**, and the request body has no field for it |

The peer written to comes from the token, never from the request. There is
no way to name somebody else: one member scheduling notifications onto
another's phone is not something this household wanted.

---

## Endpoints

Base URL is the host on your LAN, e.g. `http://YOUR-HOST:4847`. Every
request needs `Authorization: Bearer <your key>`.

### `POST /v1/reminders`

```bash
curl -X POST http://HOST:4847/v1/reminders \
  -H "Authorization: Bearer $KINAI_KEY" \
  -H "Content-Type: application/json" \
  -d '{"text":"Bins out","in_minutes":540}'
```

| field | required | notes |
|---|---|---|
| `text` | yes | up to 2,000 characters; longer text is kept up to the last whole sentence or word that fits and ends in "…" (not refused) |
| `in_minutes` | one of | minutes from now, 1 to 366 days |
| `due_local` | one of | `YYYY-MM-DDTHH:MM` in your own timezone |
| `repeat` | no | `daily`, `weekdays`, `weekly`, `monthly` |
| `alarm` | no | `frame`, `sound` or `both` — see "Alarm reminders" below |

Give exactly one of `in_minutes` or `due_local`. `201` returns the stored
reminder, including the `id` you need for the action route.

A repeating reminder keeps its **clock time** through a daylight-saving
change — 9am stays 9am. If you set one for a time the clocks skip, it fires
at the first minute that exists that morning and is back to its usual time
the next day.

### `GET /v1/reminders`

Your own live reminders, soonest first.

### `POST /v1/reminders/:id/action`

```bash
curl -X POST http://HOST:4847/v1/reminders/$ID/action \
  -H "Authorization: Bearer $KINAI_KEY" \
  -H "Content-Type: application/json" \
  -d '{"action":"delete"}'
```

| action | meaning |
|---|---|
| `ack` | done with this one. On a repeating reminder the next occurrence stays scheduled. |
| `snooze` | come back in `snooze_minutes` (default 10). Never moves a repeating series. |
| `stop` | end a repeating series. Different from `ack`. |
| `delete` | remove the row entirely. Idempotent. |
| `alarm` | change how an open reminder announces itself: send `"alarm"` with it — `frame`, `sound`, `both`, or `off`. Nothing else about the reminder changes. |

Note `cancel` is **not** a verb here — the one that removes a row is
`delete`, and the one that ends a series is `stop`.

---

## When it says no

Refusals are `422` with a stable `code` and a sentence. Branch on the code;
the sentence is for a human reading a log.

| code | meaning |
|---|---|
| `empty` | nothing but whitespace |
| `too_soon` | less than a minute away |
| `too_far` | more than a year out |
| `in_past` | already gone, and not a repeating one |
| `bad_due_local` | unreadable time, including an hour the clocks skip |
| `no_when` | neither `in_minutes` nor `due_local` |
| `ambiguous_when` | both of them |
| `bad_repeat` | not one of the four words |
| `bad_alarm` | not `frame`, `sound` or `both` (on an `alarm` action also `off`); or an `alarm` action that names no alarm at all |

These codes are an API surface. Changing one is a breaking change.

Other statuses: `401` no or bad key, `404` no such reminder,
`429` you hold 200 unfinished reminders already. That last one is a
runaway guard rather than a quota — every reminder that fires is a
notification on your devices *and* a Telegram message, so a script stuck in
a loop spends the household's attention. Finish or delete some.

---

## Worth knowing

**LAN only.** The host listens on your local network. Do not port-forward
4847 to reach this from outside; use Telegram or a VPN.

**Validation is shared with the chat path.** The same code checks a
reminder whether it arrives from a cron job or from someone asking out
loud, so this route cannot be the careless way in.

**The log records that you wrote something, never what.** Reminder ids and
peer ids only — the text is yours.

## Alarm reminders

Send `"alarm": "frame"`, `"sound"` or `"both"` with `POST /v1/reminders` and
the reminder does more than pop up when it is due:

| value | what happens on every computer of that member where KinAI is running |
|---|---|
| `frame` | a red frame blinks around every screen (inside the menu bar and the taskbar), once a second, on top of every other window; clicks pass through it |
| `sound` | an alarm sound repeats |
| `both` | frame and sound |

It keeps going until somebody reacts to the reminder — acknowledge, snooze
or stop, in KinAI's popup, on the Calendar page, over Telegram or through the
action route below. There is no time limit; answered on another device, it
stops here within about 20 seconds. A snoozed alarm reminder rings
again when the snooze is over, and a repeating one rings at every occurrence.
An alarm that comes due while the display is asleep rings at once; the frame
is there when the display wakes.

```sh
curl -X POST "$HOST/v1/reminders" -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' \
  -d '{"text":"take the cake out of the oven","in_minutes":40,"alarm":"both"}'
```

### Changing the alarm of a reminder that already exists

An open reminder — still to come, or waiting for an answer right now — can
get an alarm, another kind of alarm, or lose it:

```sh
curl -X POST "$HOST/v1/reminders/$ID/action" -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' \
  -d '{"action":"alarm","alarm":"sound"}'
```

`"alarm"` is `frame`, `sound`, `both` or `off`, and it has to be there: an
`alarm` action without it is a `422 bad_alarm`, never a silent "off". The
answer carries the updated reminder. A reminder that is finished, or an id
that is not yours, is a `404 no_such_reminder`.

On a reminder that is waiting right now the change is heard and seen
within about 20 seconds on every computer showing it: `sound` starts the
ringing, `off` ends it without answering the reminder.

In the app the same switch — Off, Frame, Sound, Both — is in the reminder's
popup, on its row of the Calendar page, and in the alarm list behind the
small arrow at the top right of the chat. That list shows every alarm
reminder, the finished ones struck through.

In a chat the same thing is asked for in words, typed or spoken through the
microphone button: "remind me in 40 minutes **with an alarm** to take the cake
out". Telegram shows an alarm reminder as an ordinary reminder message; a
phone cannot be made to blink from here. A device running an older KinAI
shows the normal popup without the alarm.
