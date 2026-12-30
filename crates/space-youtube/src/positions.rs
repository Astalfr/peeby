//! Where each video stopped, kept on this PC (ADR 0044): YouTube no longer keeps the positions
//! Peeby reports. One file of the profile, `youtube-positions.json`, read at startup and
//! written in the background; [`crate::history`] fills it and asks it where a video resumes.

use std::collections::HashMap;
use std::path::Path;

use innertube::Progress;
use serde_json::{Value, json};

/// The file in the profile's folder.
pub const FILE: &str = "youtube-positions.json";

/// Videos kept: beyond, the ones played longest ago go.
const KEPT: usize = 5000;

/// The longest end of a video that counts as watched (its credits), seconds.
const END_MARGIN: f64 = 10.0;

/// Where a video stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
  /// Seconds; `None` once watched to the end: the next playback starts over.
  at: Option<u32>,
  /// The video's length, seconds.
  duration: u32,
  /// When it was last played, seconds since 1970.
  played: u64,
  /// The progress its card showed when it was opened (`Some(None)`: a card without any), or
  /// `None` when it was opened without a card. A card that shows another one since means the
  /// video went on elsewhere.
  card: Option<Option<Progress>>,
}

impl Position {
  /// `at` seconds into a video of `duration`; `None` for a video of unknown length.
  pub fn new(at: f64, duration: f64, played: u64, card: Option<Option<Progress>>) -> Option<Self> {
    if duration < 1.0 {
      return None;
    }
    // A tenth of a short video: 10 s would be most of it.
    let watched = at >= duration - END_MARGIN.min(duration / 10.0);
    Some(Self {
      // Truncation on purpose: a resume a fraction of a second early.
      at: (!watched).then_some(at as u32),
      duration: duration as u32,
      played,
      card,
    })
  }

  /// The card's red bar and where its click resumes.
  fn progress(&self) -> Progress {
    let percent = self.at.map_or(100, |at| {
      u64::from(at) * 100 / u64::from(self.duration.max(1))
    });
    Progress {
      percent: percent.clamp(1, 100) as u8,
      resume: self.at,
    }
  }

  /// Whether `card` shows that the video was watched elsewhere since: another progress than
  /// when Peeby opened it, and not the mark YouTube puts on what Peeby plays.
  fn continued_elsewhere(&self, card: Option<Progress>) -> bool {
    let started_mark = |p: Progress| p.percent <= 10 && p.resume.is_none();
    match (self.card, card) {
      (Some(then), Some(now)) => then != Some(now) && !started_mark(now),
      _ => false,
    }
  }

  fn to_json(self) -> Value {
    let mut value = json!({ "at": self.at, "duration": self.duration, "played": self.played });
    if let Some(card) = self.card {
      value["card"] = card.map_or(
        Value::Null,
        |p| json!({ "percent": p.percent, "resume": p.resume }),
      );
    }
    value
  }

  fn from_json(value: &Value) -> Option<Self> {
    let seconds = |v: &Value| v.as_u64().and_then(|s| u32::try_from(s).ok());
    Some(Self {
      at: match value.get("at")? {
        Value::Null => None,
        at => Some(seconds(at)?),
      },
      duration: seconds(&value["duration"])?,
      played: value["played"].as_u64()?,
      card: value.get("card").map(|card| {
        Some(Progress {
          percent: u8::try_from(card["percent"].as_u64()?).ok()?,
          resume: seconds(&card["resume"]),
        })
      }),
    })
  }
}

/// Renames an unreadable file, so that a new one can take its place.
pub fn set_aside(path: &Path) -> std::io::Result<()> {
  std::fs::rename(path, path.with_extension("bad.json"))
}

/// The positions by video id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Positions(HashMap<String, Position>);

impl Positions {
  /// Reads the file; none yet is an empty store. An error means it could not be read or is not
  /// a store: the caller must not write over it ([`set_aside`]).
  pub fn load(path: &Path) -> std::io::Result<Self> {
    match std::fs::read_to_string(path) {
      Ok(text) => Self::from_json(&text),
      Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
      Err(e) => Err(e),
    }
  }

  /// A malformed video is skipped.
  fn from_json(text: &str) -> std::io::Result<Self> {
    let value: Value = serde_json::from_str(text)?;
    let videos = value["videos"]
      .as_object()
      .ok_or_else(|| std::io::Error::other("no videos"))?;
    Ok(Self(
      videos
        .iter()
        .filter_map(|(id, v)| Some((id.clone(), Position::from_json(v)?)))
        .collect(),
    ))
  }

  /// The file's text.
  pub fn to_json(&self) -> String {
    let videos: serde_json::Map<String, Value> = self
      .0
      .iter()
      .map(|(id, position)| (id.clone(), position.to_json()))
      .collect();
    json!({ "videos": videos }).to_string()
  }

  /// Keeps `position`, in place of the video's last one.
  pub fn set(&mut self, video_id: &str, position: Position) {
    self.0.insert(video_id.to_owned(), position);
    if self.0.len() > KEPT {
      let oldest = self
        .0
        .iter()
        .min_by_key(|(_, p)| p.played)
        .map(|(id, _)| id.clone());
      if let Some(id) = oldest {
        self.0.remove(&id);
      }
    }
  }

  /// The progress of a video whose card shows `card`: this PC's, unless the video went on
  /// elsewhere since.
  pub fn progress(&self, video_id: &str, card: Option<Progress>) -> Option<Progress> {
    match self.0.get(video_id) {
      Some(position) if !position.continued_elsewhere(card) => Some(position.progress()),
      _ => card,
    }
  }

  /// What the video's card showed when it was last opened from one ([`Position::new`]).
  pub fn card(&self, video_id: &str) -> Option<Option<Progress>> {
    self.0.get(video_id)?.card
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const STARTED: Option<Progress> = Some(Progress {
    percent: 10,
    resume: None,
  });

  fn card(percent: u8, resume: u32) -> Option<Progress> {
    Some(Progress {
      percent,
      resume: Some(resume),
    })
  }

  fn store(at: f64, duration: f64, card: Option<Option<Progress>>) -> Positions {
    let mut positions = Positions::default();
    positions.set("a", Position::new(at, duration, 1, card).unwrap());
    positions
  }

  #[test]
  fn a_video_resumes_where_it_stopped() {
    // YouTube's card only says "started", or nothing (loaded before).
    let positions = store(88.7, 213.0, Some(None));
    assert_eq!(positions.progress("a", STARTED), card(41, 88));
    assert_eq!(positions.progress("a", None), card(41, 88));
    // Another video keeps its card's.
    assert_eq!(positions.progress("b", STARTED), STARTED);
    assert_eq!(positions.progress("b", None), None);
    // Barely started: the bar still shows.
    assert_eq!(store(27.0, 16012.0, None).progress("a", None), card(1, 27));
  }

  #[test]
  fn a_watched_video_starts_over() {
    let watched = Some(Progress {
      percent: 100,
      resume: None,
    });
    assert_eq!(store(625.0, 635.0, None).progress("a", None), watched);
    assert_eq!(store(13.0, 13.0, None).progress("a", None), watched);
    // Ten seconds from the end of a short video is not its end.
    assert_eq!(store(4.0, 13.0, None).progress("a", None), card(30, 4));
    assert!(Position::new(4.0, 0.0, 1, None).is_none());
  }

  #[test]
  fn a_video_continued_elsewhere_follows_its_card() {
    let then = card(20, 100);
    let positions = store(150.0, 500.0, Some(then));
    // The card has not changed since: this PC went further.
    assert_eq!(positions.progress("a", then), card(30, 150));
    // It has: watched on another device.
    assert_eq!(positions.progress("a", card(80, 400)), card(80, 400));
    // Opened without a card: nothing to compare with.
    let positions = store(150.0, 500.0, None);
    assert_eq!(positions.progress("a", card(80, 400)), card(30, 150));
  }

  #[test]
  fn positions_read_back_what_they_wrote() {
    let mut positions = store(88.0, 213.0, None);
    positions.set("b", Position::new(5.0, 100.0, 2, Some(None)).unwrap());
    positions.set("c", Position::new(100.0, 100.0, 3, Some(STARTED)).unwrap());
    positions.set(
      "d",
      Position::new(5.0, 100.0, 4, Some(card(20, 9))).unwrap(),
    );
    assert_eq!(
      Positions::from_json(&positions.to_json()).unwrap(),
      positions
    );
    // A malformed video is skipped, a file that is not a store refused.
    let text = r#"{"videos":{"a":{"at":"x"},"b":{"at":5,"duration":100,"played":2,"card":null}}}"#;
    let read = Positions::from_json(text).unwrap();
    assert_eq!(read.0.len(), 1);
    assert_eq!(read.card("b"), Some(None));
    assert!(Positions::from_json("{}").is_err());
    assert!(Positions::from_json("{\"vid").is_err());
  }

  #[test]
  fn the_oldest_positions_go() {
    let mut positions = Positions::default();
    for n in 0..=KEPT {
      let position = Position::new(5.0, 100.0, n as u64, None).unwrap();
      positions.set(&n.to_string(), position);
    }
    assert_eq!(positions.0.len(), KEPT);
    assert!(!positions.0.contains_key("0"));
  }
}
