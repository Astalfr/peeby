//! What a watch page reports of its playback: to the account's history (ADR 0013), and to this
//! PC's resume positions (ADR 0044), since YouTube no longer keeps those Peeby reports.
//!
//! - The account: a signed-in WEB `player` request gives the stats URLs ([`Client::tracking`],
//!   in the background, never before the first frame). When playback starts, one `playback`
//!   ping adds the video to the history; then `watchtime` pings report the watched segments:
//!   every [`PING_EVERY`] while playing, on pause, when the page goes and at the end. Not for
//!   lives, and nothing signed out.
//! - This PC: the position every [`KEEP_EVERY`] while playing, on pause, on a seek and when the
//!   page goes, signed in or not, in [`Positions`], written every [`SAVE_EVERY`] and at quit.
//!   Not for lives nor Shorts.
//! - Reading: a card shows and resumes from this PC's position, or its own
//!   (`innertube::Progress`) when the video went on elsewhere since ([`Positions::progress`]).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{App, Context, Entity, Global};
use innertube::{Client, Progress, Tracking, VideoItem, Watchtime};
use peeby_core::settings;
use ui::player::{PlayerEvent, PlayerView};
use ui::runtime;

use crate::positions::{self, Position, Positions};

/// How often a playing video's position is kept.
const KEEP_EVERY: Duration = Duration::from_secs(5);

/// How often a playing video reports its segment (youtube.com: every 40 s after the first
/// ones): a multiple of [`KEEP_EVERY`].
pub const PING_EVERY: Duration = Duration::from_secs(30);

/// How often the positions are written, when they changed (a crash loses at most this much).
const SAVE_EVERY: Duration = Duration::from_secs(10);

/// Where videos resume.
#[derive(Default)]
pub struct Resume {
  positions: Positions,
  /// The file was read, is not there yet or was set aside: it may be written.
  writable: bool,
  /// `positions` changed since they were last written.
  changed: bool,
  /// What the cards clicked show, until their page opens (a tab opened in the background waits
  /// until it shows).
  offered: HashMap<String, Option<Progress>>,
}

impl Global for Resume {}

/// Reads the positions kept, then writes them as they change and when Peeby quits. Blocking (a
/// small file): called once, as the space is made, so that the first page already resumes.
pub fn init(cx: &mut App) {
  if cx.has_global::<Resume>() {
    return;
  }
  let mut writable = false;
  let mut positions = Positions::default();
  if let Some(path) = settings::profile_file(positions::FILE) {
    match Positions::load(&path) {
      Ok(loaded) => (positions, writable) = (loaded, true),
      Err(e) => {
        tracing::warn!("resume positions: {e}; the file is set aside");
        match positions::set_aside(&path) {
          Ok(()) => writable = true,
          Err(e) => tracing::warn!("resume positions: {e}; this run's are not kept"),
        }
      }
    }
  }
  cx.set_global(Resume {
    positions,
    writable,
    ..Resume::default()
  });
  cx.on_app_quit(|cx| {
    if let Some(positions) = to_write(cx) {
      write(&positions);
    }
    async {}
  })
  .detach();
  cx.spawn(async move |cx| {
    loop {
      cx.background_executor().timer(SAVE_EVERY).await;
      if let Some(positions) = cx.update(to_write) {
        cx.background_executor()
          .spawn(async move { write(&positions) })
          .await;
      }
    }
  })
  .detach();
}

/// The positions, when they changed since the last call.
fn to_write(cx: &mut App) -> Option<Positions> {
  let resume = cx.default_global::<Resume>();
  let changed = std::mem::take(&mut resume.changed);
  (changed && resume.writable).then(|| resume.positions.clone())
}

/// Writes the file. Blocking.
fn write(positions: &Positions) {
  /// One at a time: the last write, at quit, may come during a background one.
  static WRITING: Mutex<()> = Mutex::new(());
  // Poisoned only by a panic elsewhere: it guards no value.
  let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
  let Some(path) = settings::profile_file(positions::FILE) else {
    return;
  };
  if let Err(e) = settings::write_atomically(&path, positions.to_json()) {
    tracing::warn!("resume positions: {e}");
  }
}

/// How much of `video` was watched, for its card.
pub fn progress(video: &VideoItem, cx: &App) -> Option<Progress> {
  match cx.try_global::<Resume>() {
    Some(resume) => resume.positions.progress(&video.id, video.progress),
    None => video.progress,
  }
}

/// Before opening `video_id`'s page from its card, which shows `card`.
pub fn offer(video_id: &str, card: Option<Progress>, cx: &mut App) {
  cx.default_global::<Resume>()
    .offered
    .insert(video_id.to_owned(), card);
}

/// Where the page of `video_id` starts, and what the card it was opened from shows
/// ([`Position::new`]).
pub fn start_at(video_id: &str, cx: &mut App) -> (Option<f64>, Option<Option<Progress>>) {
  let resume = cx.default_global::<Resume>();
  let offered = resume.offered.remove(video_id);
  let start = resume
    .positions
    .progress(video_id, offered.flatten())
    .and_then(|p| p.resume)
    .filter(|&s| s > 0)
    .map(f64::from);
  let card = offered.or_else(|| resume.positions.card(video_id));
  tracing::info!("history: {video_id} starts at {start:?} (card {offered:?})");
  (start, card)
}

/// Keeps the position of `reporter`'s video every [`KEEP_EVERY`] while the view lives; signed in,
/// asks for its stats URLs, then pings every [`PING_EVERY`]. `parts` gives the view's reporter
/// and player.
pub fn report<V: 'static>(
  reporter: &Reporter,
  parts: fn(&mut V) -> (&mut Reporter, Entity<PlayerView>),
  cx: &mut Context<V>,
) {
  if let Some(tracking) = reporter.fetch_tracking(cx) {
    cx.spawn(async move |this, cx| match tracking.await {
      Some(Ok(tracking)) => {
        this
          .update(cx, |this, cx| {
            let (reporter, player) = parts(this);
            reporter.set_tracking(tracking, &player, cx);
          })
          .ok();
      }
      Some(Err(e)) => tracing::warn!("YouTube history: no stats URLs: {e}"),
      None => {}
    })
    .detach();
  }
  cx.spawn(async move |this, cx| {
    let mut since_ping = Duration::ZERO;
    loop {
      cx.background_executor().timer(KEEP_EVERY).await;
      since_ping += KEEP_EVERY;
      let ping = since_ping >= PING_EVERY;
      if ping {
        since_ping = Duration::ZERO;
      }
      let ticked = this.update(cx, |this, cx| {
        let (reporter, player) = parts(this);
        reporter.tick(ping, &player, cx);
      });
      if ticked.is_err() {
        break;
      }
    }
  })
  .detach();
}

/// What one watch page reports.
pub struct Reporter {
  client: Client,
  video_id: String,
  /// What its card showed ([`start_at`]).
  card: Option<Option<Progress>>,
  /// Its position is kept on this PC (not a Short's: it always starts over).
  resumes: bool,
  /// A position was kept: from then on, 0 is a seek to the start.
  kept: bool,
  /// From the WEB `player` request, once it answered.
  tracking: Option<Tracking>,
  /// The player started a video (not a live): its position counts, pings may go.
  playing: bool,
  /// The `playback` ping went.
  announced: bool,
  /// Where the segment being watched started.
  from: f64,
  /// The last ping was the final one: nothing more for this playback.
  finished: bool,
}

impl Reporter {
  /// A reporter for `video_id`; it reports once [`Reporter::set_tracking`] got the URLs.
  /// `card` is what the video's card showed ([`start_at`]).
  pub fn new(client: Client, video_id: String, card: Option<Option<Progress>>) -> Self {
    Self {
      client,
      video_id,
      card,
      resumes: true,
      kept: false,
      tracking: None,
      playing: false,
      announced: false,
      from: 0.0,
      finished: false,
    }
  }

  /// A Short's reporter: its position is not kept, it always starts over.
  pub fn for_short(client: Client, video_id: String) -> Self {
    Self {
      resumes: false,
      ..Self::new(client, video_id, None)
    }
  }

  /// The stats URLs of the video, in the background; `None` signed out.
  pub fn fetch_tracking(
    &self,
    cx: &App,
  ) -> Option<impl Future<Output = Option<Result<Tracking, innertube::Error>>> + use<>> {
    if !self.client.signed_in() {
      return None;
    }
    let (client, id) = (self.client.clone(), self.video_id.clone());
    Some(runtime::spawn(
      cx,
      async move { client.tracking(&id).await },
    ))
  }

  /// The URLs came: the `playback` ping goes if the video already plays.
  pub fn set_tracking(&mut self, tracking: Tracking, player: &Entity<PlayerView>, cx: &mut App) {
    self.tracking = Some(tracking);
    self.announce(player, cx);
  }

  /// Follows the player's events.
  pub fn on_event(&mut self, event: &PlayerEvent, player: &Entity<PlayerView>, cx: &mut App) {
    match event {
      PlayerEvent::Started => {
        self.playing = !player.read(cx).is_live();
        self.from = player.read(cx).position();
        self.announce(player, cx);
      }
      PlayerEvent::Paused(true) => self.report(player, true, false, cx),
      PlayerEvent::Paused(false) => self.from = player.read(cx).position(),
      // The segment before the seek ended at the last ping; the next one starts here.
      PlayerEvent::Seeked => {
        self.from = player.read(cx).position();
        self.keep(player, cx);
      }
      PlayerEvent::Ended | PlayerEvent::Next | PlayerEvent::Previous => {
        self.report(player, true, true, cx)
      }
      _ => {}
    }
  }

  /// While playing: keeps the position, and pings when `ping` and the stats URLs came.
  fn tick(&mut self, ping: bool, player: &Entity<PlayerView>, cx: &mut App) {
    if player.read(cx).is_paused() {
      return;
    }
    if ping && self.tracking.is_some() {
      self.report(player, false, false, cx);
    } else {
      self.keep(player, cx);
    }
  }

  /// Keeps the current position on this PC.
  fn keep(&mut self, player: &Entity<PlayerView>, cx: &mut App) {
    if !self.playing || !self.resumes {
      return;
    }
    let (at, duration) = {
      let player = player.read(cx);
      (player.position(), player.duration())
    };
    // The player just opened and has not said where it is yet: not a video back at its start.
    if at < 1.0 && !self.kept {
      return;
    }
    let played = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |d| d.as_secs());
    let Some(position) = Position::new(at, duration, played, self.card) else {
      return;
    };
    self.kept = true;
    let resume = cx.default_global::<Resume>();
    resume.positions.set(&self.video_id, position);
    resume.changed = true;
  }

  /// The page goes: the last ping.
  pub fn close(&mut self, player: &Entity<PlayerView>, cx: &mut App) {
    self.report(player, true, true, cx);
  }

  /// The `playback` ping, once both the player started and the URLs came.
  fn announce(&mut self, player: &Entity<PlayerView>, cx: &mut App) {
    if !self.playing || self.announced {
      return;
    }
    let Some(tracking) = self.tracking.clone() else {
      return;
    };
    self.announced = true;
    let position = player.read(cx).position();
    let client = self.client.clone();
    drop(runtime::spawn(cx, async move {
      if let Err(e) = client.report_playback(&tracking, position).await {
        tracing::warn!("YouTube history: {e}");
      }
    }));
  }

  /// Keeps the position, then a `watchtime` ping from the segment's start to it.
  fn report(&mut self, player: &Entity<PlayerView>, paused: bool, last: bool, cx: &mut App) {
    self.keep(player, cx);
    if !self.announced || self.finished {
      tracing::info!(
        "history: {} not reported (announced {}, finished {}, stats URLs {})",
        self.video_id,
        self.announced,
        self.finished,
        self.tracking.is_some()
      );
      return;
    }
    let Some(tracking) = self.tracking.clone() else {
      return;
    };
    let position = player.read(cx).position();
    let segment = Watchtime {
      from: self.from.min(position),
      to: position,
      paused,
      last,
    };
    self.from = position;
    self.finished = last;
    tracing::info!("history: {} reported at {position:.0} s", self.video_id);
    let client = self.client.clone();
    drop(runtime::spawn(cx, async move {
      if let Err(e) = client.report_watchtime(&tracking, segment).await {
        tracing::warn!("YouTube watch time: {e}");
      }
    }));
  }
}
