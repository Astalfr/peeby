# 0028: Tabs dragged along the bar, out to a window of their own and back

- Status: accepted (the five steps done: along the bar, several windows, out to a new window,
  back into another, the torn-out window following the pointer)
- Date: 2026-11-07

## Context

The user wants tabs as in a browser: hold a tab and move it along the bar, pull it out of the
bar to open it in a new window, and drop a tab on another window's bar to merge them.

Peeby has one main window. Its root, `Shell`, keeps the bar's order of tabs (`TabRef`s); the
tabs themselves, their histories and pages belong to the spaces, one entity per service for the
whole app (ADR 0015). That part already fits several windows: a second `Shell` over the same
spaces would show other tabs of them, and the session (the rotated cookies, Twitch's single-use
refresh token) would still exist once. A playing video already moves between windows without
restarting: the mini-player draws the page's own `VideoView` (ADR 0008).

What assumes one window:

- the app quits when the main window closes (`main.rs`); the notification area icon, the
  single-instance launches, closing to the notification area, the mini-player and F5 all reach
  that window;
- `SpaceEvent`s (a tab opened, a tab to show, the settings) go to the one shell;
- a space keeps one "tab it shows", while two windows could each show a tab of the same space.

GPUI's drag and drop (`on_drag`, `on_drop`) works inside a window only, and ends at its edge.
The patched GPUI captures the mouse while a button is held (`SetCapture` in
`vendor/gpui-pre-windows/src/events.rs`), so the window still gets the moves and the release
anywhere on the screen.

## Decision

The drag is Peeby's own: a tab's left button down records it (`shell::tab_drag`), and window
listeners, registered at each paint while the button is held (as the mini-player's move and the
player's seek bar do), follow the pointer and the release over the whole screen. Built in
five steps, each one shippable:

1. **Along the bar** (done). Past 4 px, the tab shows (as a browser does), its slot stays empty
   and a copy of it follows the pointer's x, opaque and over the others, kept over the row of
   tabs. Each canvas measures its tab at layout (`TabLayout`); when the copy's middle passes a
   neighbor's, the tab moves to after it in `Shell::tabs`. The release leaves it there. Nothing
   is saved: the tabs are not restored at startup yet.
2. **Several windows** (done). The main window becomes one of several shells over the same
   spaces (`shell::windows`):
   - A registry of windows replaces the single main window, and the window used last (the
     last activated) takes what has no window of its own: the notification area's icon, a
     launch's arguments, a toast's click, a live of the list, a tab a space opens without a tab
     to follow (`after: None`), the settings a page asks for.
   - The spaces' events go through one router for the app (`windows::route_events`), not one
     subscription per shell: `Activate(tab)` goes to the window holding the tab, which comes
     to the front (shown again if hidden); `Opened { after: Some(tab) }` to the window holding
     `tab`; the rest to the window used last.
   - A space renders, in each window, the tab that window shows (`Tabs::show(tab, window)`,
     `Tabs::shown_in`; a tab shown in a window leaves the one it was in); `Tabs::shown` stays
     the tab shown last in any window, where a notification opens. YouTube's notification
     opens in its tab of the window used last, else its tab shown last. A tab nobody looks at
     still builds nothing and never plays (ADR 0019); `minute-watched` follows the
     player that started last in each window (`NowPlaying`, one sound per window: videos in
     different windows play together).
   - **A window is never destroyed while Peeby runs.** Closed while another is open, its tabs
     close (their pages and videos), as a browser's do, and it hides as a spare that the next
     new window reuses. Their mpv goes first (`PlayerView::release`): hidden, the window draws
     no new frame, so its last one still holds the page shown and its player, which played on
     out of reach until then. A page that goes by any other way (back, replaced, a
     multistream's tile) releases its own player (ADR 0019). A page keeps what it was built with: subscriptions through its window
     (`subscribe_in`: the YouTube queue's next video, Jellyfin's player events and their
     account reports), gpui-component's inputs and focus callbacks. A tab moved to another
     window would lose them with the window it was built in; hidden, that window keeps them
     going. What they show through that window (a focus, a gpui-component notification) shows
     there, out of sight: a known limit. A page that replaces itself (the YouTube queue's next
     video, Jellyfin's next episode) is built in the window holding its tab at that moment
     (`windows::in_window_of`), since it takes the focus there and may enter fullscreen; and
     Jellyfin's player events, which send the account reports, no longer go through a window.
   - The last window in use behaves as the single one did: closed, it hides in the
     notification area (setting "Stay in the background"), else Peeby quits. Peeby quits when
     any of its windows really closes, since only the last one does.
   - Each shell has its own mini-player, for its own tabs. Each window has its own accent,
     its tab's space's (2026-11-07; it was the app's, following the window brought to the front,
     so a click in a YouTube window turned a Twitch one red): gpui-component's theme is one
     global, so each window's render starts by putting its accent in it (`theme::enter_window`,
     in place, no refresh), and its `Root`'s background, painted before, is set per window.
   - A tab's right-click menu has (first in place of the drag-out, kept since) "Move to a new window" ("Déplacer dans une
     nouvelle fenêtre", disabled on a window's only tab): the tab leaves with its pages and its
     video (not to the mini-player), into a window of the same size 32 px right and down, or a
     spare.
3. **Out to a new window** (done). Pulled 32 px above or below the bar, or out of the window, the
   tab detaches: its slot closes (the tabs after it slide over the gap, and back if it returns),
   and its copy follows the pointer over the whole window, a little transparent. Outside the
   window nothing follows it (a window draws only inside itself; step 5). Released off every
   window's bar, it opens in a window of the source's size placed so that the tab is under the
   pointer where it was held, on the display under the pointer (`display_id`, see the gotcha),
   with its pages and its video. The window's only tab does not tear out: released, it goes back
   to its slot. The tab's menu item "Move to a new window" stays, for the keyboard-less way.
4. **Back into a window** (done). Released over another window's bar (its row of tabs, 32 px
   above and below it, and 160 px right of "+"), the tab joins that window where the pointer is
   (after the tabs whose middle is left of it) and shows, and that window comes to the front. Each
   shell keeps its window's place on the screen with its bar's layout (`TabLayout::origin`), so
   the release's screen position is matched against every bar without updating the other
   windows. A window whose last tab leaves this way hides as a spare. The windows are tried in the
   order they opened, not by depth: two overlapping bars take the tab in the older window. The
   target shows nothing while the tab hovers it.
5. **The window follows, and slides into bars, as in Chrome** (done). The tab tears out as soon
   as it detaches, into its window (new or spare) under the pointer. **The window that holds the
   tab drives the drag**: the torn-out window takes it, with the mouse's capture
   (`desktop::sys::capture`, `SetCapture`; the vendored GPUI reads the held button from each
   message, so the new window's listeners see the moves and the release), and carries itself as
   a window's only tab does: from the first move it follows the pointer (its corner plus the
   pointer's position in it is the pointer on the screen, which holds while the window moves, as
   for the mini-player's move; `ui::set_window_bounds`).
   - Carried within 8 px of another window's bar (the source's included; less than the 32 px a
     tab detaches at, so the edge does not flip), the tab leaves its window, which hides as a
     spare, and slides into that bar where the pointer is (`windows::hand_over`): that window
     comes above the others, takes the drag and the capture, and the tab moves along its bar,
     changing places; pulled off it, it tears out again, into the spare.
   - Released, the tab stays where it is, and the window holding it takes the focus. A torn-out
     window opens without it (`focus: false`, a spare shown with `SW_SHOWNOACTIVATE`), raised to
     the top without being activated (`desktop::sys::raise`, `SetWindowPos(HWND_TOP,
     SWP_NOACTIVATE)`; else Windows leaves it under the active window). A window opened from the
     tab's menu is raised and activated at once.
   - Windows are placed by their client area (`windows::place`, `desktop::sys::set_client_bounds`):
     GPUI's bounds are the client area's, while `SetWindowPos`, behind `ui::set_window_bounds`,
     places the whole window with its invisible resize borders, so a framed window moved with it
     shrank and shifted at each move. The difference is measured (`GetWindowRect`,
     `GetClientRect`, `ClientToScreen`) and added back; a carried window is only moved, its size
     kept. A torn-out window is carried from the corner it is being placed at, not from its own
     bounds, which a spare placed by a task may not have updated yet.
   - The handovers are deferred: `SetCapture` tells the window losing it at once, and a window
     hides, neither from inside its own event.
   - A maximized window is not carried: its only tab detaches as a copy over the window, and can
     still be dropped on another window's bar (32 px reach). Superseded by step 6: Windows' move
     loop restores it (2026-11-11).
6. **A carried window snaps, as one dragged by its title bar** (done). Placing the window
   ourselves at each move, Windows never saw a window being moved, so neither the top of a screen
   (maximize, Snap layouts) nor its sides did anything: the tabs are no title bar. From the
   window's first carried move, Windows' own move loop carries it instead
   (`desktop::sys::drag_move`: `ReleaseCapture`, then `WM_SYSCOMMAND` `SC_MOVE | HTCAPTION` with
   the pointer's position, as Chrome's tab drag does), until the release or Escape.
   - The loop has the mouse and pumps the messages (GPUI draws and runs its tasks on its
     `WM_ENTERSIZEMOVE` timer), so it runs from a task, outside any update. Each `WM_MOVE` reaches
     the shell through `observe_window_bounds` (`Shell::os_moved`), which reads the pointer
     (`GetCursorPos`, in the window's logical pixels): within 8 px of another window's bar, it ends
     the loop (`desktop::sys::end_move`, `WM_CANCELMODE`, from a task) and, once the loop has
     returned, the tab slides into that bar still held, as before. Handing over after the loop
     keeps it from releasing the capture the other window just took.
   - At the release the window keeps the place (or the maximized, snapped state) Windows gave it,
     and takes the focus; released within 32 px of another window's bar (not maximized), the tab
     joins it.
   - The loop swallows the button's release, so the tab's mouse listeners never see it: the end
     of the loop (`Shell::end_os_move`) drops the tab, and the listeners leave a drag in the loop
     alone. Without a Win32 handle, the window is still placed by hand, without Snap.
   - A maximized window's only tab carries it too (2026-11-11, docs/features-plan.md item 11):
     not placed by hand, the move loop starts at once, and Windows restores the window under the
     pointer as when its title bar is dragged (its restored size, the pointer at the same place
     along its width), then Snap applies.

## Consequences

- Reordering needs no state beyond the bar, and steps 3 and 4 reuse its listeners for the release
  position.
- Step 2 touches the start, the notification area and the mini-player: each later step depends
  on it, and it is the one to test first in the app.
- The tabs passed slide to their new place in 150 ms (ease out), drawn shifted by the distance
  they jumped and easing back (`tab_drag::Slide`); the released tab slides from the copy into
  its slot. None with reduced motion.
- Restoring the tabs at startup (roadmap) will have to save each window's tabs and bounds.
