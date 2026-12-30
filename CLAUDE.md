# Peeby

Native media client for Windows, written in Rust with GPUI: one "space" per service (YouTube, Jellyfin and Twitch), each
with as many tabs as the user opens (ADR 0015). Twitch: docs/twitch.md, ADR 0010, docs/twitch-plan.md. Playback through libmpv, YouTube streams from the InnerTube API, Jellyfin's by Direct Play.
Project docs: docs/README.md (start there). Decisions: docs/decisions/. Progress: docs/roadmap.md.
The playback stack (`player`, `gpui-video`, `vendor/gpui-pre-windows`), `jellyfin-api` and the Jellyfin pages came from
the former Jellyfin-only peeby (`D:\DEV\peeby`, abandoned, ADR 0007); import nothing else from there.

## Commands
- Build: `cargo build` · run: `cargo run -p peeby` (optionally `-- <youtube-url-or-id>…` to open videos, the last on top);
  `PEEBY_DISPLAY=secondary` (or `=2`) opens the window on another screen: use it for test runs.
  Peeby is a single instance (ADR 0020): while it runs, a launch only hands it its arguments and
  ends, so quit it first (notification area icon → Quit); `-- --background` starts it hidden.
  A debug build is a separate profile (`peeby-dev`: own settings, cookies, Credential Manager
  entries, instance), so it runs next to the release build but signs in on its own
- Test runs never open a console window on the user's screen: debug builds, examples and spikes are console
  apps, so start them with `Start-Process -NoNewWindow` (redirect their output to files), or `cargo run` in
  the current shell; helper scripts follow the same rule
- Lint (must pass): `cargo clippy --workspace --all-targets -- -D warnings`
- Format: `cargo fmt --all` (2-space indent, see rustfmt.toml)
- Tests: `cargo test --workspace` · single test: `cargo test -p <crate> <test_name>`
- Home feed from the terminal: `cargo run -p innertube --example home -- [cookies.txt] [subscriptions] [--save <file>]`
  (the jar is encrypted, ADR 0022: give the examples a plain copy from `cargo run -p peeby -- --export-cookies > copy.txt`
  (`peeby.exe` for the release profile's), never committed nor logged; both write the rotated cookies back)
- Jellyfin live tests (ignored by default): set `$env:PEEBY_TEST_SERVER`, `PEEBY_TEST_USER`, `PEEBY_TEST_PASSWORD`,
  then `cargo test -p jellyfin-api --test live -- --ignored --nocapture`
- The signed-in account's handle: `cargo run -p innertube --example account -- <cookies.txt> [--save <file>]`
  (an exported copy, as for `home`; `--save` writes the whole response, account data included: trim it before a fixture)
- A video's first comments signed in, with the user's rating of each: `cargo run -p innertube --example comments -- <cookies.txt> <video-id> [--save <file>] [--rate <dir>]`
  (an exported copy, as for `home`; `--save` writes the whole response: trim it before a fixture, its reply composer holds the account's name and avatar;
  `--rate` writes from the account, ask first: it likes, dislikes then un-dislikes the first comment and saves each answer;
  `--post <dir> <text>` / `--reply <dir> <text>` post publicly from the account, ask first, and delete what was posted afterwards)
- "Not interested" on the first Home video, then its undo, both `feedback` answers saved:
  `cargo run -p innertube --example not_interested -- <cookies.txt> <dir>` (an exported copy, as for `home`;
  writes from the account, ask first; trim `responseContext` before a fixture)
- A video through the signed-in web_embedded client (ADR 0038), its `n` solved in the bundled Deno:
  `cargo run -p innertube --example embedded -- <cookies.txt> <video-id>… [--save <file>] [--no-pyv]`
  (an exported copy, as for `home`; timings, qualities, first segment, no URL; `--save` writes the whole
  `player` answer, IP and signatures included: redact before a fixture; `--tv` the same for tv_samsung's
  direct formats, both ends of each read once served)
- Live check of every endpoint (counts only): `cargo run -p innertube --example smoke -- [cookies.txt]`
  (an exported copy, as for `home`)
- A YouTube live through its proxy, anonymous: `cargo run -p innertube --example live_probe -- [id | "query"] [--serve <s>]`
  (window, playlist, both ends; `--serve` keeps the proxy up for `spike-yt-play` with `PEEBY_RESOLVER=raw`,
  `PEEBY_AUDIO=<audio playlist>`, `PEEBY_START`)
- A Twitch live's recording (archive VOD), anonymous: `cargo run -p twitch --example archive_probe -- (<login>… | top) [--save <dir>]`
- How long a live's segments stay served after leaving Twitch's playlist (bounds `twitch::LIVE_KEPT`), anonymous:
  `cargo run -p twitch --example segment_ttl -- <login> [minutes]`
- libmpv: `pwsh scripts/fetch-mpv.ps1` fills third_party/mpv/ (git-ignored, required to run the player)
- yt-dlp + Deno + yt-dlp's EJS solver scripts: `pwsh scripts/fetch-tools.ps1` fills third_party/yt-dlp/ (git-ignored,
  for the web_embedded client's `n` challenge, the fallback and the spike).
  Single-file `yt-dlp.exe` on purpose: the app updates it with `yt-dlp -U`, which "onedir" builds cannot do.
- Playback spike with timings: `cargo run -p spike-yt-play --release -- <url>` (`PEEBY_RESOLVER=ytdl` for yt-dlp)
- Jellyfin through WireGuard (ADR 0037): `cargo run -p spike-jellyfin-wg --release -- <wg.conf> [server-url] [--peeby]`
  (first answer, round trips, a file's throughput and a seek; `--peeby` reads the debug profile's session, read only)
- Twitch live check (counts only): `cargo run -p twitch --example smoke -- [login]`
- Twitch Helix fixtures: `cargo run -p peeby --example twitch_capture` (the user's session from the Credential
  Manager; spends the refresh token and saves its successor: never while Peeby runs; replaces the account's data; `-- badges` saves only the chat badges; `-- master <login>` prints a live's
  variants with every codec and the auth-token and saves its master redacted, without spending the refresh token;
  `-- master-scan` lists the top lives offering HEVC/AV1; `-- positions <vod-id>…` saves the account's resume
  positions in those VODs, read only, without spending the refresh token; `-- chat-login [login]` checks that
  the auth-token signs in to IRC, sending nothing; `-- polls-scan [--watch [min]]` finds a top live with a poll and `-- poll <login>`
  saves it, anonymous; `-- gql-probe '<query>' [login]` prints GQL's validation messages (introspection is
  off); `-- chat-page <login>` runs the bonus claim's hidden chat window signed in, in dry run (clicks
  nothing; prints whether the page is signed in, has points and a bonus button; it joins that chat as
  the user: prefer their own channel); `-- notifications [<file>]` reads the account's twitch.tv notification center with the
  auth-token (read only, counts and kinds; the file holds the whole answer, the followed channels
  included: trim and rename before a fixture); `-- predictions-ended <login>` probes, anonymous,
  the GQL fields of ended predictions and saves the app's predictions answer; `-- clip <login>` creates a
  PUBLIC clip of a live from the account (ask first, delete it from the creator dashboard), waits for it and
  saves both answers redacted; `-- clip-vod <vod-id> <offset>` asks for a clip of a VOD ending at that second
  and saves the answer or its refusal; both use the debug profile's session (`--profile peeby`: the release
  one), after a device code approval when it lacks a scope: never while Peeby runs)
- 7TV's EventAPI (anonymous): `cargo run -p twitch --example seventv_events -- <minutes> (<login>… | top) [--save <file>] [--cosmetics]`
  subscribes to channels' 7TV sets and users and prints what comes (ADR 0030; trim the `actor` before a fixture);
  `--cosmetics` instead their paints, badges and who wears them (ADR 0031; rename the users before a fixture)
- Twitch raids on PubSub (anonymous): `cargo run -p twitch --example raid_probe -- <minutes> (<login>… | top) [--save <file>]`
  listens to channels' raid topics (`top`: 500 lives, PubSub's limit) and prints what comes (ADR 0024);
  `--topic hype-train-events-v1` their Hype Trains instead (ADR 0032; rename the contributors before a fixture)
- Lives in a Shared Chat session now (anonymous IRC, read-only): `cargo run -p twitch --example shared_chat_probe -- <minutes> (<login>… | top) [--save <file>]`
  (prints the channels whose chat carries another room's lines; rename the chatters before a fixture)
- Hype Trains now on the top lives (anonymous GQL): `cargo run -p twitch --example hype_probe -- [--save <file>] [--approaching] [login…]`
  (`--save`: the app's answer for the first train found, its conductors renamed)
- Chat panel alone, generated messages and frame timings: `cargo run -p ui --example chat --release` (`PEEBY_RATE`)
- Fake Twitch chat with every chat feature, nothing sent to Twitch (debug builds): "Faux chat" in the Twitch
  sidebar, or `cargo run -p peeby -- --fake-chat` (docs/twitch.md, "Fake chat")
- Sign-in window alone (ADR 0017): `cargo run -p peeby -- --login youtube|twitch` writes the session (a
  cookie jar, the auth-token) on stdout: redirect it to a file, never into a log or a shared terminal
- Twitch playback spike: `cargo run -p spike-twitch-play --release -- [login | twitch.tv/videos/<id> | vod:<login>]`
  (`PEEBY_PLAYER_TYPE`, `PEEBY_CODECS`, `PEEBY_VARIANT`, `PEEBY_USHER=v1`, `PEEBY_PROXY=1`, `PEEBY_LOW_LATENCY=0`,
  `PEEBY_FIXTURES=1`, `PEEBY_QUIT_AFTER=<s>`, `PEEBY_START=<s>`, `PEEBY_SEEK=<after>:<back>`; see its main.rs; it prints `hwdec-current` and, through the proxy, the
  start delay)
- Release (docs/release.md, ADR 0027): bump `version` in the root Cargo.toml, `cargo build` (CI is `--locked`),
  commit, push, then push a tag `v<version>`: CI builds `peeby-setup-<version>-x64.exe` and publishes the
  release that installed copies update from. Pushing a tag publishes: ask first. Installer locally:
  `iscc /DAppVersion=x.y.z installer\peeby.iss` (after the fetch scripts, `fetch-vcruntime.ps1` and a release build)
- Shell is Windows: PowerShell or Git Bash, MSVC toolchain pinned in rust-toolchain.toml.

## Product constraints (no exceptions)
- Playback starts within about 1–2 s of the click. Streams come from the VISIONOS client as HLS (ADR 0003); a live
  with DVR from its DASH segments through `innertube::LiveProxy`, which serves mpv local playlists and redirects
  (ADR 0025): the signed URLs stay in the proxy, never in a playlist, a log or an error.
  Never hand DASH `https` URLs to mpv before their `available_at` (403 until then); the yt-dlp fallback forces HLS.
  The "Player" setting (ADR 0040) picks what goes first: signed in, `web_embedded` by default (then VISIONOS, then
  yt-dlp; the hover prefetch resolves no stream, only the page's `next` and pictures), or VISIONOS. A video the bot check refuses to VISIONOS goes through the signed-in `web_embedded` client before yt-dlp (ADR 0038):
  its manifest's `n` challenge solved by `innertube::jsc::Solver` (unsolved, every segment is 403), its stream
  handed to mpv only once the answer's pre-roll ads could be skipped (none with `pyv`). Its higher qualities come from the
  signed-in `tv_samsung`'s direct formats (ADR 0039), never asked with `pyv` (without their ad they stop after a
  minute), served to mpv by `innertube::DirectProxy` in 10 MB `&range=` chunks: mpv's own requests are throttled.
- With cookies, an InnerTube response with `logged_in=0` is an error (`Error::NotLoggedIn`), never an empty feed.
- Cookies are secrets: never in logs, URLs or error messages. They live in `%APPDATA%\peeby\cookies.dat`,
  encrypted with DPAPI (a whole cookie jar does not fit the Windows Credential Manager), see ADR 0004 and 0022.
  Never write them in clear on disk, except the copy yt-dlp needs (deleted at start and sign-out).
- YouTube rotates session cookies through `Set-Cookie`: every signed-in request goes through `Client::send` /
  `keep_rotated_cookies`, which writes the jar back. Ignoring them invalidates the session within about an hour.
  They never rotate `__Secure-*PSIDTS`: `Client::rotate_cookies` (`accounts.youtube.com/RotateCookies`) does,
  every 10 minutes while Peeby runs, or the session ends within days (ADR 0004).
  Never give the user's file to yt-dlp (it rewrites it): give it a copy.
- Stream URLs embed the user's IP and signatures: never log them at info level or above; the mpv log file is opt-in
  (`PEEBY_MPV_LOG`, or the player setting "mpv logs": one file per video in `%LOCALAPPDATA%\peeby\logs`, kept
  7 days). Fixtures are redacted (IP 203.0.113.7, signatures `REDACTED`) before they are committed.
- Nothing installed on the host: libmpv, yt-dlp and Deno ship with the app. yt-dlp always runs with `--ignore-config`,
  `--cache-dir` in the app's folder and an explicit `--js-runtimes`; versions are pinned with SHA-256 in fetch-tools.ps1.
- Return YouTube Dislike: attribution is required (link to returnyoutubedislike.com), at most 100 requests/min and
  10,000/day per client, so cache results.
- Scope: Windows only, one YouTube account.

## Rust conventions
- Indent with 2 spaces in every file type (.editorconfig, rustfmt.toml).
- No `unwrap()`/`expect()` outside tests unless the invariant is explained in a comment next to it.
- Errors: `thiserror` in library crates, `anyhow` in the `peeby` binary.
- `unsafe` only in FFI modules (`player::sys`, `player::d3d`, `gpui-video`, `peeby_core::desktop::sys`), each block with a `// SAFETY:` comment.
- Every `#[allow(...)]` carries a comment saying why.
- Log with `tracing`. Cookies never appear in logs; stream URLs only at debug level, never in error messages.
- Nothing blocking on the GPUI UI thread: network and disk I/O run in the background.
- Code, identifiers, comments and docs in English. UI strings in English and French, both at the call site:
  `ui::i18n::t("Settings", "Réglages")`, `ui::tf!("{n} videos", "{n} vidéos")` (ADR 0014). Logs stay English;
  tests never call `i18n::set` and expect English.

## InnerTube
- Source of truth for client contexts (VISIONOS values, client name ids, headers): the yt-dlp source at the pinned
  version (`yt_dlp/extractor/youtube/_base.py`), not memory.
- Parse leniently from `serde_json::Value`: a malformed item is skipped, never fails the whole feed.
- Every parser is tested against a real response in `crates/innertube/tests/fixtures/`. A new endpoint gets a saved,
  redacted response before its parser is written. Signed-in responses are trimmed to a few items and stripped of
  account data (`mainAppWebResponseContext.datasyncId`, visitorData, top bar) before they are committed.
- Grids and related videos use `lockupViewModel`: with two or more `metadataRows`, row 0 is the channel and the next
  ones views · date; a channel's own tab has a single row.
- The WEB `clientVersion` is one constant (`WEB_CLIENT_VERSION`), refreshed at startup from the page's ytcfg.
- A WEB `player` request needs the player JS's `signatureTimestamp` (`Client::web_player`): without it, `UNPLAYABLE` and no
  stats URLs, so no watch history (ADR 0013).
- VISIONOS needs a session `visitorData` (else `LOGIN_REQUIRED`); refresh it once and retry before failing.

## Spaces
- A service is a space, a crate `crates/space-<name>/` implementing `peeby_core::shell::space::Space` (ADR 0029:
  one crate per space, the shell and what they share in `peeby-core`, `peeby` is only `main.rs`; a space never
  depends on another, and what it uses from the core is `pub` and documented); the shell and the
  `ui` crate know no service. Its settings are its part of the gear's page (`Space::settings`); player settings shared
  by every space are `[player]` (`settings::Player`). Pages keep a `Nav` (their space and their tab, ADR 0015) to
  navigate: what they open goes to their tab. A tab opened in the background builds nothing until it shows (a `Page` has no
  view until then, ADR 0019): never build a page that plays in a tab nobody looks at.
- The mini-player is a second window (ADR 0008): never update a window from inside its own event (defer), and add
  window mouse listeners only while painting (a `canvas` paint callback), never from `render`.
- Jellyfin (ADR 0009): the token lives in the Credential Manager (blocking calls: before the UI or in the background),
  never in a URL or a log; its images go through `images::route` with the `Authorization` header. Playing anything
  writes to the user's account (reports: last played date, play count, resume position, watched flag): ask the
  user before a playback test. A server behind WireGuard (ADR 0037): the `wireguard` crate's userspace tunnel,
  the client (`Client::with_proxy`) and mpv (`http-proxy`) through its local proxy; the configuration lives in
  the Credential Manager (`jellyfin|wireguard`); its keys and the proxy's URL (a secret) never reach a log.
- Notifications (ADR 0020): a space decides what to announce and checks its kinds' `[notifications]`
  delivery (bell, Windows); `desktop::toast` only shows. Toast images are local PNGs
  (`ui::images::local_png`). Closing the last window hides it in the notification area and pauses
  the page's video; another window closes with its tabs and stays hidden as a spare (ADR 0028:
  never destroy a window while Peeby runs, its pages may live on in another). Reading YouTube's inbox clears its unseen count on youtube.com: read it only when
  the count grows.
- Watch progress lives on the account (ADR 0013): playing a YouTube video signed in writes its history
  (stats pings; its resume positions are on this PC, `space_youtube::positions`, ADR 0044), a Twitch VOD with the auth-token its `viewingHistory`, and so does watching a Twitch live
  that has a recording, at its edge or back in it (the recording is a VOD, ADR 0026). Ask the user before a playback test.

## Twitch (docs/twitch-plan.md, ADR 0010)
- The space needs no sign-in: its catalog is anonymous GQL (`twitch::catalog`, ADR 0016). The web `auth-token`
  (`twitch|auth-token`) is the sign-in; Helix is optional, for the followed channels (GQL refuses them) and as
  the catalog's backup: its Device Code Grant uses Peeby's public Client-ID (`twitch::auth::CLIENT_ID`). Refresh
  tokens are single use: only `auth::Session` refreshes, and it stores the new one (Credential Manager,
  `twitch|refresh`) before using it. Approving a code needs
  the user: ask before a sign-in test.
- mpv never gets a usher or CDN playlist URL: live and VOD playlists go through `twitch::Proxy`
  (`Client::play`), which removes ads and fills breaks from the backup `playerType`. Main token
  `embed`, never `site` (pre-roll).
- Playback tokens (`value` holds the user's IP), signatures, and usher's error bodies (they repeat the
  signed URL) never reach a log or an error message: keep only `error_code`.
- Sending to a chat (ADR 0023) is a public write from the account: ask before a send test. Messages leave
  only through `twitch::chat::Writer` (lines cleaned, at most 20 per 30 s: beyond, Twitch locks the
  account out of chat for 30 minutes); the `PASS oauth:` line never reaches a log or an error.
- Chat: emote ranges count code points (`char`s), never byte or UTF-16 offsets. Chat fixtures are public
  channels' lines with every chatter renamed (`viewerN`, as long as the name it replaces, so that ranges
  still fit), mentions and quoted replies included.
- Voting in a poll (`voteInPoll`) writes from the account: ask before a vote test. Never send `tokens`
  (a vote paid with bits or points).
- Channel points (ADR 0012): every spend (reward, bet) waits for a second click and never happens on its
  own. `claimCommunityPoints` fails Twitch's integrity check: never route around it (another Client-ID,
  minted integrity tokens); the bonus is clicked in twitch.tv's own chat page, in a hidden
  window (`web_sign_in::twitch_chat`, the token on stdin, never an argument), automatically or
  from the "Bonus" button. `minute-watched` (spade) is sent only for
  the live on screen while it plays (not its recording, ADR 0026), never from a script or for a live nobody watches.
- Fixtures: redact Twitch's session keys by name (`USER-IP`, `SERVING-ID`, `VIDEO-SESSION-ID`, `NODE`,
  `C`/`E`…, and the ads' `*-SESSION-ID`, `RADS-TOKEN`, `*-URL`), never with a blanket IP regex (it breaks
  HEVC codec strings).

## Player
- `ui::player` (crates/ui/src/player/) is the shared player, built from peeby's `player_page.rs`: take controls and
  behavior from there first, keeping service data out of it (spaces give it a `Source`; peeby is at
  `D:\DEV\peeby\crates\peeby\src\player_page.rs`); Jellyfin specifics (reports, track mapping) go to its space.

## Ask before
- Adding, removing or upgrading a dependency, changing the GPUI revision, the libmpv build or the yt-dlp/Deno/EJS pins
  (EJS's scripts must be the version the pinned yt-dlp vendors).
- Touching rust-toolchain.toml, CI or .claude/ hooks.
- Introducing `unsafe` outside the FFI modules.
- Changing the copied peeby crates (`player`, `gpui-video`, `vendor/`) beyond small additions: note them in ADR 0001.

- Updates (ADR 0027): only a release build with the installer's `unins000.exe` beside it checks GitHub;
  the release's asset must be named `peeby-setup-<tag version>-x64.exe` and carry GitHub's digest, and the
  repository must stay public (the check is anonymous).

## Documentation
- A change in behavior, architecture or decision updates docs/ in the same change.
- A structural decision gets a new ADR in docs/decisions/ (copy 0000-template.md).
- Update docs/roadmap.md when a step is finished.

## Gotchas
- GPUI is `gpui-pre =0.3.10` imported as `gpui` (peeby ADR 0006): docs.rs pages for the `gpui` crate are a different
  version, so read the source under `~/.cargo/registry/src/*/gpui-pre-0.3.10/` instead. gpui-component traits such as
  `Sizable` and `Disableable` must be imported; `InputEvent` lives in `gpui-base-0.8.1`.
- libmpv is never linked: it is loaded at runtime with `libloading` (peeby ADR 0007).
- mpv list options go through `change-list … append` (`http-header-fields`, `audio-files`, `ytdl-raw-options`,
  `script-opts`): a comma in a value would split it otherwise.
- YouTube HLS variants are video only: pass the `AUDIO` group's rendition as `audio-files`, with the VISIONOS User-Agent.
- A YouTube live's playlists (HLS or its proxy's) are windows whose first segment is mpv's 0: start it with a positive
  `start` near the window's end (`Live::length_now() − LIVE_DELAY`); 0 or a negative `start` stalls about 10 s on the
  audio rendition (ADR 0011). Each of a proxied live's DASH segments repeats its `moov`: FFmpeg's warning is expected.
- Caption tracks: `baseUrl&fmt=vtt` works; machine translations (`&tlang=`) answer HTTP 429 for VISIONOS sessions.
- What a page gives its player to keep (`on_click` of a teaser, a hotspot, an action; a source's `fallback`) holds the
  player and the page weakly (`downgrade`): a strong `Entity` there is a cycle, and mpv plays on after the page is gone.
  A page with a player calls `PlayerView::release` in its `on_release`. The settings' debug section lists the mpv alive.
- Per-frame video images: each `RenderImage` is a new atlas entry, so release the previous one with `Window::drop_image`.
- vendor/gpui-pre-windows is a patched copy (external D3D11 textures, see vendor/README.md). Never edit it without
  regenerating vendor/gpui-pre-windows.patch, and re-apply the patch whenever GPUI is bumped.
- `line_clamp` limits wrapped lines only: cut explicit line breaks before clamping (descriptions).
- Icons that gpui-component widgets draw themselves (spinner: `loader`, toasts: `info`, `circle-check`…) must be in
  `COMPONENT` in `crates/ui/src/assets.rs`: a missing SVG renders as nothing, without an error.
- `ui::set_window_bounds` places the whole window (`SetWindowPos`), GPUI's bounds are its client area: fine for
  the frameless mini-player, but a framed window shrinks and shifts by its invisible borders; place those with
  `shell::windows::place` (ADR 0028).
- A window opened at given bounds needs `display_id` set to the display those bounds are on: Windows checks them
  against that display (the primary one when unset) and otherwise falls back to a default size and place.
- shinchiro deletes old libmpv releases: when fetch-mpv.ps1 gets a 404, bump the pin (version, URL, SHA-256).
