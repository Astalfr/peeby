# 0044: YouTube resume positions kept on this PC

- Status: accepted
- Date: 2026-12-30

## Context

[ADR 0013](0013-watch-progress-on-the-account.md) kept every resume position on the account, and
named a local store as the fallback should YouTube stop honouring Peeby's pings. It did: since late
December 2026 the playback ping still adds a video to the history, but its card stays at a 10 % bar
with no position, whatever the watchtime pings say (the measurements are in ADR 0013).

## Decision

The user chose the local store (2026-12-30), for YouTube only:

- `space_youtube::positions` keeps, per video id, the last position (or "watched", in the last 10 s,
  or the last tenth of a video under 100 s), the video's length and when it was played: 5,000
  videos, the ones played longest ago going first. The file is
  `%APPDATA%\peeby\youtube-positions.json`, read once as the space is made and written atomically.
- `space_youtube::history` keeps the position every 5 s while playing, on pause, on a seek and when
  the page goes, whether the pings work or not and signed in or not; the file is written in the
  background every 10 s when something changed, and at quit. Not for lives, nor Shorts (they always
  start over).
- Cards draw their bar and resume from this PC's position. Each position also keeps what the
  video's card showed when it was opened: a card showing another progress since (other than
  YouTube's 10 % mark) means the video went on elsewhere, on a phone say, and wins.
- The pings go on as before: they fill the account's history.

## Consequences

- Videos resume after a restart, and signed out. What is watched in Peeby does not resume on another
  device.
- The file is a list of what was watched, in clear, for whoever reads the user's profile (as
  `session.json` is for the open tabs). Signing out keeps it.
- A video opened without a card (a link, a restored tab) resumes too; if it was watched elsewhere
  since, Peeby does not know and resumes from its own position.
- A file that cannot be read is set aside (`youtube-positions.bad.json`) and a new one starts.
- Revisit if YouTube keeps the reported positions again: the store then only helps signed out.
