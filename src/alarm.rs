//! The alarm of an alarm reminder: a red frame that blinks around every
//! screen and/or an alarm sound that repeats, until the member reacts to
//! the reminder (acknowledge, snooze, stop) in KinAI's popup.
//!
//! One see-through window per screen, always on top, without a title bar,
//! that lets every click fall through to whatever is underneath — the
//! alarm must be impossible to miss, not impossible to work under. The
//! page in it (`frontend/static/alarm.html`) is plain HTML that draws the
//! frame and plays the sound; it talks to nothing.
//!
//! The window that holds the member's due reminders (the main window)
//! decides: it calls [`set_alarm`] with what is wanted right now, and this
//! module makes the screens match. Calling it again with the same wish does
//! nothing; `false, false` takes everything away.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewUrl, WebviewWindowBuilder};

const LABEL_PREFIX: &str = "alarm-";

/// The usable part of one screen, in that screen's own pixels:
/// (x, y, width, height).
type Area = (i32, i32, u32, u32);

/// What is on the screens right now.
struct Shown {
    frame: bool,
    sound: bool,
    /// The screens the windows were fitted to.
    areas: Vec<Area>,
    /// The alarm's windows, one per screen, in the order of the screens.
    labels: Vec<String>,
    /// Goes up with every change of the wish, so that the watcher of an
    /// earlier alarm knows it is no longer wanted.
    turn: u64,
}

static SHOWN: Mutex<Shown> =
    Mutex::new(Shown { frame: false, sound: false, areas: Vec::new(), labels: Vec::new(), turn: 0 });

fn shown() -> std::sync::MutexGuard<'static, Shown> {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Only one arrangement of the windows at a time (a new wish and the
/// watcher must not open and close windows in between each other).
static ARRANGING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Counts the windows ever opened, for their names. A name of its own for
/// every window: one that is being closed keeps its name for a moment, and
/// a new window under the same name is refused.
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// How often a running alarm looks whether the screens have changed.
const WATCH_EVERY: Duration = Duration::from_secs(2);

/// The page address for one window. Only the first window rings — two
/// windows playing the same pattern a few milliseconds apart sound broken.
pub(crate) fn page_for(index: usize, frame: bool, sound: bool) -> String {
    format!(
        "alarm.html?frame={}&sound={}",
        u8::from(frame),
        u8::from(sound && index == 0)
    )
}

/// How many windows a wish needs on these screens. A frame goes around
/// every screen. Sound alone has nothing to draw, and a frame with no
/// screen to show it on (display asleep) still has to ring: one window.
pub(crate) fn windows_needed(frame: bool, screens: usize) -> usize {
    if frame {
        screens.max(1)
    } else {
        1
    }
}

/// The usable part of every screen. Not the whole screen: macOS pushes a
/// full-screen window down by the height of the menu bar, and the lower
/// edge of the frame then hangs off the screen (seen on a real Mac); the
/// Dock and the Windows taskbar would cover it as well. Empty while the
/// display sleeps.
fn screen_areas<R: Runtime>(app: &AppHandle<R>) -> Vec<Area> {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let a = m.work_area();
            (a.position.x, a.position.y, a.size.width, a.size.height)
        })
        .collect()
}

/// Make the screens match the wish. Async on purpose: creating a window
/// from a synchronous command deadlocks on Windows.
#[tauri::command]
pub async fn set_alarm<R: Runtime>(app: AppHandle<R>, frame: bool, sound: bool) -> Result<(), String> {
    let _one_at_a_time = ARRANGING.lock().await;
    let (turn, old) = {
        let mut shown = shown();
        if (shown.frame, shown.sound) == (frame, sound) {
            return Ok(());
        }
        shown.frame = frame;
        shown.sound = sound;
        shown.turn += 1;
        (shown.turn, std::mem::take(&mut shown.labels))
    };
    if !frame && !sound {
        // Everything of the alarm goes, also a window the list has lost.
        for (label, window) in app.webview_windows() {
            if label.starts_with(LABEL_PREFIX) {
                let _ = window.destroy();
            }
        }
        keep_main_in_front(&app, false);
        tracing::info!("alarm: off");
        return Ok(());
    }

    let areas = screen_areas(&app);
    let labels: Vec<String> = (0..windows_needed(frame, areas.len()))
        .filter_map(|index| open_window(&app, index, frame, sound, areas.get(index)))
        .collect();
    let opened = labels.len();
    {
        let mut shown = shown();
        shown.areas = areas;
        shown.labels = labels;
    }
    // A different alarm was on (say frame and sound, now only the frame):
    // its windows go once the new ones are up. In this order and with a
    // pause — closing first and opening straight after lost the new window
    // on a real Mac.
    if !old.is_empty() {
        tokio::time::sleep(Duration::from_millis(400)).await;
        close(&app, &old);
    }
    // The popup with Acknowledge and Snooze is how the alarm is stopped, so
    // it has to be on screen, in front of whatever else is open.
    keep_main_in_front(&app, true);
    tracing::info!("alarm: on frame={frame} sound={sound} windows={opened}");

    // An alarm has no time limit, so the screens can change under it: the
    // display wakes up (an alarm that came due while it slept found no
    // screen at all), a second screen is plugged in, the Dock moves. A
    // frame that is wanted follows the screens.
    if frame {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(WATCH_EVERY).await;
                let _one_at_a_time = ARRANGING.lock().await;
                let now = screen_areas(&app);
                let labels = {
                    let shown = shown();
                    if shown.turn != turn {
                        break;
                    }
                    if shown.areas == now {
                        continue;
                    }
                    shown.labels.clone()
                };
                let labels = follow_screens(&app, frame, sound, labels, &now);
                tracing::info!("alarm: the screens changed, windows={}", labels.len());
                let mut shown = shown();
                shown.areas = now;
                shown.labels = labels;
            }
        });
    }
    Ok(())
}

/// While an alarm is on, the main window — it holds the popup that stops
/// the alarm — is out of the tray and stays above the windows of every
/// other app, on every desktop. Showing it was not enough: a window that is
/// shown while another app is in use opens behind that app's windows (seen
/// on a real Mac, where the popup sat behind a browser while the frame
/// blinked). A window that is already open is held on top without being
/// made the active one, so what the member is typing does not land in
/// KinAI; one that has to come out of the tray becomes the active window,
/// as it always did. When the alarm ends the window is an ordinary window
/// again, back in its place among the others.
fn keep_main_in_front<R: Runtime>(app: &AppHandle<R>, on: bool) {
    let Some(main) = app.get_webview_window("main") else {
        return;
    };
    if on {
        let _ = main.unminimize();
        let _ = main.show();
    }
    let _ = main.set_always_on_top(on);
    let _ = main.set_visible_on_all_workspaces(on);
}

/// Fit the alarm's windows to the screens as they are now: the windows that
/// exist are moved (never closed and reopened — the first window is the one
/// that rings), missing ones are opened, and those of a screen that is gone
/// are closed.
fn follow_screens<R: Runtime>(
    app: &AppHandle<R>,
    frame: bool,
    sound: bool,
    mut labels: Vec<String>,
    areas: &[Area],
) -> Vec<String> {
    let needed = windows_needed(frame, areas.len());
    let surplus = if labels.len() > needed { labels.split_off(needed) } else { Vec::new() };
    for index in 0..needed {
        let existing = labels.get(index).and_then(|label| app.get_webview_window(label));
        match existing {
            Some(window) => {
                if let Some(area) = areas.get(index) {
                    fit(&window, area);
                }
            }
            None => {
                if let Some(label) = open_window(app, index, frame, sound, areas.get(index)) {
                    if index < labels.len() {
                        labels[index] = label;
                    } else {
                        labels.push(label);
                    }
                }
            }
        }
    }
    close(app, &surplus);
    labels
}

/// Open one window of an alarm; its name when it came up.
fn open_window<R: Runtime>(
    app: &AppHandle<R>,
    index: usize,
    frame: bool,
    sound: bool,
    area: Option<&Area>,
) -> Option<String> {
    let label = format!("{LABEL_PREFIX}{}", SERIAL.fetch_add(1, Ordering::Relaxed));
    let url = WebviewUrl::App(page_for(index, frame, sound).into());
    let built = WebviewWindowBuilder::new(app, &label, url)
        .title("KinAI alarm")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build();
    let window = match built {
        Ok(w) => w,
        Err(e) => {
            tracing::warn!("alarm: could not open a window: {e}");
            return None;
        }
    };
    if let Some(area) = area {
        fit(&window, area);
    }
    // Clicks go to whatever is underneath.
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.show();
    Some(label)
}

fn fit<R: Runtime>(window: &tauri::WebviewWindow<R>, area: &Area) {
    let &(x, y, width, height) = area;
    let _ = window.set_position(PhysicalPosition::new(x, y));
    let _ = window.set_size(PhysicalSize::new(width, height));
}

fn close<R: Runtime>(app: &AppHandle<R>, labels: &[String]) {
    for label in labels {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.destroy();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{page_for, windows_needed};

    #[test]
    fn a_frame_goes_on_every_screen_and_an_alarm_always_gets_a_window() {
        assert_eq!(windows_needed(true, 1), 1);
        assert_eq!(windows_needed(true, 3), 3);
        assert_eq!(windows_needed(false, 3), 1, "sound alone draws nothing");
        assert_eq!(windows_needed(true, 0), 1, "display asleep: it still has to ring");
    }

    #[test]
    fn only_the_first_window_rings() {
        assert_eq!(page_for(0, true, true), "alarm.html?frame=1&sound=1");
        assert_eq!(page_for(1, true, true), "alarm.html?frame=1&sound=0");
        assert_eq!(page_for(0, false, true), "alarm.html?frame=0&sound=1");
        assert_eq!(page_for(0, true, false), "alarm.html?frame=1&sound=0");
    }
}
