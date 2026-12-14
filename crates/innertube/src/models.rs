/// An image in several sizes, as YouTube lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbnail {
  /// Image URL (i.ytimg.com, yt3.ggpht.com).
  pub url: String,
  /// Width in pixels, 0 when unknown.
  pub width: u32,
  /// Height in pixels, 0 when unknown.
  pub height: u32,
}

impl Thumbnail {
  /// The smallest of `sizes` at least `width` pixels wide, else the largest.
  pub fn pick(sizes: &[Thumbnail], width: u32) -> Option<&Thumbnail> {
    sizes
      .iter()
      .filter(|t| t.width >= width)
      .min_by_key(|t| t.width)
      .or_else(|| sizes.iter().max_by_key(|t| t.width))
  }
}

/// A video card (home, subscriptions, channel tab, related videos).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoItem {
  /// 11-character video id.
  pub id: String,
  /// Title.
  pub title: String,
  /// Channel name. `None` on a channel's own tab, where the channel is implicit.
  pub channel: Option<String>,
  /// Channel id (`UC…`).
  pub channel_id: Option<String>,
  /// Localized metadata as YouTube formats it, e.g. `["1,2 M vues", "il y a 3 ans"]`.
  pub metadata: Vec<String>,
  /// Duration badge, e.g. `3:51`; `None` for lives and premieres.
  pub duration: Option<String>,
  /// Whether the video is a live broadcast happening now.
  pub live: bool,
  /// Whether only the channel's members can watch it (YouTube's "Members only" badge).
  pub members_only: bool,
  /// Thumbnail sizes.
  pub thumbnails: Vec<Thumbnail>,
  /// Channel avatar sizes.
  pub avatar: Vec<Thumbnail>,
  /// In a playlist the user can edit: the id of this entry, for
  /// [`crate::Client::remove_playlist_entry`] (a video may be in a playlist twice).
  pub set_video_id: Option<String>,
  /// How much of it the user watched, signed in.
  pub progress: Option<Progress>,
  /// Its menu's "Not interested", signed in (recommendations: Home).
  pub not_interested: Option<NotInterested>,
}

/// A recommendation's "Not interested": the tokens [`crate::Client::send_feedback`] sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotInterested {
  /// Hides the video from the recommendations.
  pub token: String,
  /// Undoes it (the "Undo" of youtube.com's notice in the card's place).
  pub undo: Option<String>,
}

/// A card of a list: a video or a playlist (a watch page's related list, a feed's grid).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Related {
  /// A video.
  Video(VideoItem),
  /// A playlist (or a course).
  Playlist(PlaylistSummary),
}

/// How much of a video the user watched, as its card shows it (the red bar).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
  /// Watched part of the video, 1 to 100.
  pub percent: u8,
  /// Where youtube.com resumes it from this card (the card's `watchEndpoint.startTimeSeconds`),
  /// seconds. `None` once watched to the end, and on some cards of the history page.
  pub resume: Option<u32>,
}

/// A page of videos and the token of the next page.
#[derive(Clone, Debug, Default)]
pub struct Feed {
  /// Videos in display order.
  pub items: Vec<VideoItem>,
  /// The grid's playlist cards (mixes on the home feed), each after the number of [`Self::items`]
  /// that come before it. Pages that list only videos leave them out.
  pub playlists: Vec<(usize, PlaylistSummary)>,
  /// Token for [`crate::Client::continuation`], when there is more.
  pub continuation: Option<String>,
  /// Whether YouTube served the request as signed in (`logged_in=1`).
  pub logged_in: bool,
  /// Message YouTube shows instead of videos (e.g. "Your YouTube history is off").
  pub message: Option<String>,
  /// The chips above the grid: a channel's "Videos" tab sorts by them (latest, popular,
  /// oldest). Empty on a next page.
  pub chips: Vec<FeedChip>,
  /// A channel's page: its header (name, banner, counts, tabs). `None` elsewhere and on a next
  /// page.
  pub header: Option<ChannelHeader>,
  /// The Shorts of the page (a channel's "Shorts" tab, a feed's shelves), in display order.
  pub shorts: Vec<ShortItem>,
  /// The feed's Shorts shelves (Home, the subscriptions), each after the number of
  /// [`Self::items`] that come before it, as [`Self::playlists`].
  pub short_shelves: Vec<(usize, ShortShelf)>,
}

/// A shelf of Shorts between a feed's videos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortShelf {
  /// Its title, in YouTube's language (`Shorts`).
  pub title: String,
  /// Its Shorts, in order.
  pub shorts: Vec<ShortItem>,
}

/// The header of a channel's page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelHeader {
  /// Channel name.
  pub name: String,
  /// Handle (`@name`).
  pub handle: Option<String>,
  /// Avatar sizes.
  pub avatar: Vec<Thumbnail>,
  /// Banner sizes (about 6:1).
  pub banner: Vec<Thumbnail>,
  /// Localized subscriber count, e.g. `20,2 M d'abonnés`.
  pub subscribers: Option<String>,
  /// Localized video count, e.g. `1,8 k vidéos`.
  pub videos: Option<String>,
  /// The description's start, as the header shows it.
  pub description: String,
  /// The whole description (the "About" dialog's).
  pub about: String,
  /// The tabs Peeby shows, in the channel's order.
  pub tabs: Vec<ChannelTab>,
  /// Its subscribe button, signed in.
  pub subscription: Option<Subscription>,
  /// Its notification bell, signed in (shown while subscribed).
  pub notifications: Option<ChannelNotifications>,
}

/// What a channel's tab lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChannelTabKind {
  /// Its videos.
  #[default]
  Videos,
  /// Its Shorts.
  Shorts,
  /// Its lives, past and coming.
  Streams,
  /// Its playlists.
  Playlists,
}

impl ChannelTabKind {
  /// The tab's path on youtube.com (`/@name/<path>`).
  pub fn path(self) -> &'static str {
    match self {
      Self::Videos => "videos",
      Self::Shorts => "shorts",
      Self::Streams => "streams",
      Self::Playlists => "playlists",
    }
  }

  /// The `params` the web client sends for the tab, when the page gave none.
  pub fn default_params(self) -> &'static str {
    match self {
      Self::Videos => "EgZ2aWRlb3PyBgQKAjoA",
      Self::Shorts => "EgZzaG9ydHPyBgUKA5oBAA==",
      Self::Streams => "EgdzdHJlYW1z8gYECgJ6AA==",
      Self::Playlists => "EglwbGF5bGlzdHPyBgQKAkIA",
    }
  }
}

/// A tab of a channel's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelTab {
  /// What it lists.
  pub kind: ChannelTabKind,
  /// Its title, in YouTube's language (`Vidéos`, `En direct`).
  pub title: String,
  /// The `browse` request's `params` that open it.
  pub params: String,
}

/// A Short's card (a channel's "Shorts" tab, a feed's Shorts shelf).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortItem {
  /// 11-character video id.
  pub id: String,
  /// Title.
  pub title: String,
  /// Localized view count, e.g. `227 k vues`.
  pub views: Option<String>,
  /// Thumbnail sizes (9:16).
  pub thumbnails: Vec<Thumbnail>,
  /// The sequence the card plays in (its `reelWatchEndpoint.sequenceParams`): the next Shorts,
  /// for [`crate::Client::shorts_more`].
  pub sequence: Option<String>,
}

/// One chip above a grid, its label in YouTube's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedChip {
  /// What the chip says, e.g. `Populaires`.
  pub label: String,
  /// Whether the grid shows this chip's videos.
  pub selected: bool,
  /// Token for [`crate::Client::continuation`]: the first page of this chip's videos.
  pub token: String,
}

/// A suggestion of YouTube's search box for what is typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchSuggestion {
  /// The query it suggests.
  pub text: String,
  /// The channel it names, when YouTube shows one (its avatar beside it).
  pub channel: Option<SuggestedChannel>,
}

/// A channel among the search box's suggestions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuggestedChannel {
  /// Channel id (`UC…`).
  pub id: String,
  /// Channel name.
  pub name: String,
  /// Handle (`@name`).
  pub handle: Option<String>,
  /// Avatar URL.
  pub avatar: Option<String>,
}

/// A SponsorBlock category ([sponsor.ajay.app](https://wiki.sponsor.ajay.app/w/Segment_Categories)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SponsorCategory {
  /// A paid promotion.
  Sponsor,
  /// Unpaid or self promotion: merchandise, the channel's other projects.
  SelfPromo,
  /// A reminder to like, subscribe or follow.
  Interaction,
  /// An intro animation or a pause with no content.
  Intro,
  /// End cards and credits.
  Outro,
  /// A preview or recap of the video or of others.
  Preview,
  /// A teaser or greeting before the video starts.
  Hook,
  /// A tangent, a joke beside the subject.
  Filler,
  /// In a music video, a part without music.
  MusicOffTopic,
}

impl SponsorCategory {
  /// Every category, in SponsorBlock's order.
  pub const ALL: [Self; 9] = [
    Self::Sponsor,
    Self::SelfPromo,
    Self::Interaction,
    Self::Intro,
    Self::Outro,
    Self::Preview,
    Self::Hook,
    Self::Filler,
    Self::MusicOffTopic,
  ];

  /// The API's name, e.g. `selfpromo`.
  pub fn key(self) -> &'static str {
    match self {
      Self::Sponsor => "sponsor",
      Self::SelfPromo => "selfpromo",
      Self::Interaction => "interaction",
      Self::Intro => "intro",
      Self::Outro => "outro",
      Self::Preview => "preview",
      Self::Hook => "hook",
      Self::Filler => "filler",
      Self::MusicOffTopic => "music_offtopic",
    }
  }

  /// The category named `key` by the API.
  pub fn from_key(key: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|c| c.key() == key)
  }
}

/// A part of a video SponsorBlock's users marked, to skip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SponsorSegment {
  /// What it holds.
  pub category: SponsorCategory,
  /// Seconds.
  pub start: f64,
  /// Seconds.
  pub end: f64,
}

/// One of the channels of a collaboration, as its watch page lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collaborator {
  /// Channel name.
  pub name: String,
  /// Channel id (`UC…`).
  pub channel_id: Option<String>,
  /// Channel handle (`@name`).
  pub handle: Option<String>,
  /// Avatar sizes.
  pub avatar: Vec<Thumbnail>,
  /// Its own subscribe button, signed in.
  pub subscription: Option<Subscription>,
  /// Its own bell, signed in (shown while subscribed).
  pub notifications: Option<ChannelNotifications>,
}

/// Metadata of the watch page.
#[derive(Clone, Debug, Default)]
pub struct WatchPage {
  /// Video id.
  pub id: String,
  /// Title.
  pub title: String,
  /// Channel name. For a collaboration, the first channel's (the uploader's).
  pub channel: Option<String>,
  /// Channel id (`UC…`).
  pub channel_id: Option<String>,
  /// Channel handle (`@name`), from its link: what its live chat shows and mentions.
  pub channel_handle: Option<String>,
  /// A collaboration's channels, the uploader first (two or more); empty for one channel.
  pub collaborators: Vec<Collaborator>,
  /// Channel avatar sizes.
  pub channel_avatar: Vec<Thumbnail>,
  /// Localized subscriber count, e.g. `4,55 M d'abonnés`.
  pub subscribers: Option<String>,
  /// Localized view count.
  pub views: Option<String>,
  /// Localized publication date.
  pub date: Option<String>,
  /// Description, plain text.
  pub description: String,
  /// The description's links (URLs, timestamps, channels, hashtags), by position.
  pub description_links: Vec<TextLink>,
  /// Related videos and playlists (mixes included), in display order.
  pub related: Vec<Related>,
  /// Token of the next page of related videos.
  pub related_continuation: Option<String>,
  /// Token of the first comments page (`next` continuation).
  pub comments_continuation: Option<String>,
  /// The user's rating of the video (`Indifferent` signed out).
  pub like_status: LikeStatus,
  /// What the page's like and dislike buttons send.
  pub like_params: LikeParams,
  /// Localized like count on the like button, e.g. `12 k`: as shown while the user does not
  /// like the video, and while they do.
  pub likes: Option<String>,
  /// See [`WatchPage::likes`].
  pub likes_liked: Option<String>,
  /// The channel's subscribe button; `None` when the page has none.
  pub subscription: Option<Subscription>,
  /// The channel's notification bell. The subscribe button carries one even while the user is
  /// not subscribed, for after a subscription: show it only while subscribed.
  pub notifications: Option<ChannelNotifications>,
  /// Token of a live's chat ([`crate::Client::live_chat`]); `None` for a video or a finished
  /// live's replay.
  pub live_chat: Option<String>,
  /// Chapters shown on the player's seek bar, by start; empty when the video has none.
  pub chapters: Vec<Chapter>,
  /// The creator's cards, by start; empty when the video has none.
  pub cards: Vec<InfoCard>,
}

/// A card (an "info card"): a link the creator placed at a moment of the video, announced by a
/// teaser over the picture and listed under the description.
#[derive(Clone, Debug, PartialEq)]
pub struct InfoCard {
  /// When its teaser shows, seconds.
  pub start: f64,
  /// The teaser's text: the card's title or the creator's own words.
  pub teaser: String,
  /// Title (a video's, a channel's name, a link's).
  pub title: String,
  /// Under the title: a video's channel and views, a channel's subscribers, a link's text.
  pub subtitle: Option<String>,
  /// Thumbnail sizes (a channel's avatar).
  pub thumbnails: Vec<Thumbnail>,
  /// A video's length, e.g. `44:16`.
  pub length: Option<String>,
  /// Where it leads.
  pub target: LinkTarget,
}

/// An element of a video's end screen: a box over the last seconds of the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct EndScreenItem {
  /// When it shows and leaves, seconds.
  pub start: f64,
  /// See [`EndScreenItem::start`].
  pub end: f64,
  /// Its left edge, as a share of the picture's width.
  pub left: f32,
  /// Its top edge, as a share of the picture's height.
  pub top: f32,
  /// Its width, as a share of the picture's width.
  pub width: f32,
  /// Its width over its height.
  pub aspect_ratio: f32,
  /// What it is.
  pub kind: EndScreenKind,
  /// Title (a video's, a channel's name, a site's).
  pub title: String,
  /// Under the title: a video's views, a channel's or a site's description.
  pub subtitle: Option<String>,
  /// Picture sizes: a video's thumbnail, a channel's avatar, a site's icon.
  pub thumbnails: Vec<Thumbnail>,
  /// A video's length, e.g. `12:34`.
  pub length: Option<String>,
  /// Where it leads.
  pub target: LinkTarget,
}

/// What an [`EndScreenItem`] shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndScreenKind {
  /// A video, as a thumbnail.
  Video,
  /// A playlist, as its first video's thumbnail.
  Playlist,
  /// A channel, as a round avatar (its subscribe element when it is the video's own).
  Channel,
  /// A web site, as a round icon.
  Link,
}

/// A link in a description or a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLink {
  /// Byte range of the linked text.
  pub range: std::ops::Range<usize>,
  /// Where it leads.
  pub target: LinkTarget,
}

/// Where a [`TextLink`] leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTarget {
  /// A web page, outside YouTube's redirect.
  Url(String),
  /// A video, from a timestamp when `start` is given.
  Video {
    /// Video id.
    id: String,
    /// Start, seconds.
    start: Option<u32>,
  },
  /// A channel.
  Channel {
    /// Channel id (`UC…`).
    id: String,
    /// The link's text.
    name: String,
  },
  /// A playlist.
  Playlist {
    /// Playlist id, without the `VL` of its browse id.
    id: String,
    /// The link's text.
    title: String,
  },
  /// Another YouTube page (a hashtag…), as a `youtube.com` URL.
  Page(String),
}

/// A chapter of a video: from its description's timestamps, or generated by YouTube.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
  /// Start, seconds.
  pub start: f64,
  /// Title.
  pub title: String,
}

/// What happened in a live's chat since the previous page.
#[derive(Clone, Debug, Default)]
pub struct LiveChatPage {
  /// In the order they happened.
  pub actions: Vec<ChatAction>,
  /// Token of the next page; `None` once the chat is over.
  pub continuation: Option<String>,
  /// When to ask for the next page, as YouTube says (`timeoutMs`).
  pub poll_after: std::time::Duration,
}

/// One change of a live's chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatAction {
  /// A new message.
  Message(ChatMessage),
  /// A message removed by a moderator, by id.
  Remove(String),
}

/// A message of a live's chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
  /// YouTube's id, for [`ChatAction::Remove`].
  pub id: String,
  /// The author's handle as shown, e.g. `@name`.
  pub author: String,
  /// The author's channel id (`UC…`).
  pub author_id: Option<String>,
  /// The author's avatar sizes.
  pub author_photo: Vec<Thumbnail>,
  /// The author's badges, in YouTube's order.
  pub badges: Vec<ChatBadge>,
  /// The text, as words and emojis.
  pub runs: Vec<ChatRun>,
  /// When it was sent, microseconds since the Unix epoch.
  pub timestamp_usec: Option<u64>,
}

/// A badge before an author's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatBadge {
  /// What it is.
  pub kind: ChatBadgeKind,
  /// Its localized tooltip, e.g. `Modérateur`, `Nouveau membre`.
  pub label: String,
  /// A channel member's badge image (the channel's own); `None` for YouTube's icons.
  pub image: Option<String>,
}

/// The kinds of badges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatBadgeKind {
  /// The channel itself.
  Owner,
  /// A moderator of the chat.
  Moderator,
  /// A verified channel.
  Verified,
  /// A member of the channel (paying subscriber), with the channel's badge.
  Member,
}

/// A piece of a chat message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatRun {
  /// Words.
  Text(String),
  /// An emoji: a Unicode one (`custom` false, `name` the character itself) or one of the
  /// channel's (`name` its shortcut, e.g. `:face-blue-smiling:`).
  Emoji {
    /// The character, or the shortcut of a channel's emoji.
    name: String,
    /// Its image, the largest given.
    url: Option<String>,
    /// One of the channel's emojis.
    custom: bool,
  },
}

/// A user's rating of a video (as `likeStatusEntity` gives it) or of a comment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LikeStatus {
  /// Neither liked nor disliked.
  #[default]
  Indifferent,
  /// Liked ("J'aime").
  Like,
  /// Disliked ("Je n'aime pas").
  Dislike,
}

/// A channel's subscribe button (`subscribeButtonRenderer`): whether the user is subscribed and
/// what its endpoints send.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Subscription {
  /// Whether the user is subscribed (`false` signed out).
  pub subscribed: bool,
  /// `params` of its `subscribeEndpoint`.
  pub subscribe_params: Option<String>,
  /// `params` of its `unsubscribeEndpoint` (in the confirmation dialog).
  pub unsubscribe_params: Option<String>,
}

impl Subscription {
  /// The params of the endpoint subscribing (`true`) or unsubscribing.
  pub fn params(&self, subscribe: bool) -> Option<&str> {
    if subscribe {
      self.subscribe_params.as_deref()
    } else {
      self.unsubscribe_params.as_deref()
    }
  }
}

/// The `params` of the watch page's `likeEndpoint`s, one per status they set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LikeParams {
  /// `likeParams`, for [`LikeStatus::Like`].
  pub like: Option<String>,
  /// `dislikeParams`, for [`LikeStatus::Dislike`].
  pub dislike: Option<String>,
  /// `removeLikeParams`, for [`LikeStatus::Indifferent`].
  pub remove: Option<String>,
}

impl LikeParams {
  /// The params of the endpoint setting `status`.
  pub fn get(&self, status: LikeStatus) -> Option<&str> {
    match status {
      LikeStatus::Like => self.like.as_deref(),
      LikeStatus::Dislike => self.dislike.as_deref(),
      LikeStatus::Indifferent => self.remove.as_deref(),
    }
  }
}

/// Preview thumbnails over the seek bar: frames of the video laid out in a grid on sprite
/// sheets (`storyboards.playerStoryboardSpecRenderer` of the player response, its largest
/// level).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storyboard {
  /// Sheet URL with `$M` in place of the sheet index.
  pub url: String,
  /// Width of one frame in pixels.
  pub width: u32,
  /// Height of one frame in pixels.
  pub height: u32,
  /// Frames in the whole storyboard.
  pub count: u32,
  /// Frames per row of a sheet.
  pub columns: u32,
  /// Rows per sheet.
  pub rows: u32,
  /// Time between two frames, 0 when the frames are spread over the whole video.
  pub interval_ms: u32,
}

/// One frame of a storyboard: its sheet and where it sits on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryboardFrame {
  /// Sheet URL (i.ytimg.com).
  pub url: String,
  /// Column of the frame on the sheet, from 0.
  pub column: u32,
  /// Row of the frame on the sheet, from 0.
  pub row: u32,
}

impl Storyboard {
  /// The frame shown at `seconds` into a video of `duration` seconds.
  pub fn frame(&self, seconds: f64, duration: f64) -> Option<StoryboardFrame> {
    let per_sheet = self.columns * self.rows;
    if self.count == 0 || per_sheet == 0 {
      return None;
    }
    let interval = if self.interval_ms > 0 {
      f64::from(self.interval_ms) / 1000.
    } else if duration > 0. {
      duration / f64::from(self.count)
    } else {
      return None;
    };
    let index = ((seconds.max(0.) / interval) as u32).min(self.count - 1);
    let (sheet, cell) = (index / per_sheet, index % per_sheet);
    Some(StoryboardFrame {
      url: self.url.replace("$M", &sheet.to_string()),
      column: cell % self.columns,
      row: cell / self.columns,
    })
  }
}

/// A subtitle track (WebVTT), fetched by mpv when the user picks it.
#[derive(Clone, PartialEq, Eq)]
pub struct Caption {
  /// Language code, e.g. `en`, `pt-BR`.
  pub language: String,
  /// Name as YouTube shows it, in the client's language.
  pub name: String,
  /// Generated by speech recognition (`asr`).
  pub auto_generated: bool,
  /// WebVTT URL. Contains the user's IP: never log it.
  pub url: String,
}

impl std::fmt::Debug for Caption {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "Caption({} {})", self.language, self.name)
  }
}

/// Where to report a video's playback to the user's account: the stats URLs of a signed-in WEB
/// `player` response ([`crate::Client::tracking`]). The URLs carry session ids: never log them.
#[derive(Clone)]
pub struct Tracking {
  /// `videostatsPlaybackUrl`: one ping when playback starts adds the video to the history.
  pub(crate) playback: String,
  /// `videostatsWatchtimeUrl`: the pings of the watched segments, whose `cmt` is the resume
  /// position.
  pub(crate) watchtime: String,
  /// Client playback nonce, the same for every ping of one playback.
  pub(crate) cpn: String,
  /// WEB `clientVersion` the response was asked with, sent back as `cver`.
  pub(crate) client_version: String,
}

impl Tracking {
  /// The ping of the start of playback, at `position` seconds.
  pub fn playback_url(&self, position: f64) -> String {
    self.url(&self.playback, position, Vec::new())
  }

  /// The ping of a watched segment. youtube.com sends `st`/`et` (where the segment started and
  /// ended), `cmt` (the position it resumes from), `state` and `final` on the last one.
  pub fn watchtime_url(&self, segment: Watchtime) -> String {
    let state = if segment.paused { "paused" } else { "playing" };
    let mut extra = vec![
      ("st", seconds(segment.from)),
      ("et", seconds(segment.to)),
      ("state", state.to_owned()),
    ];
    if segment.last {
      extra.push(("final", "1".to_owned()));
    }
    self.url(&self.watchtime, segment.to, extra)
  }

  /// `base` with the parameters of yt-dlp's `_mark_watched` (`ver`, `cpn`, `cmt`, `el`), the WEB
  /// client's (`c`, `cver`) and `extra`, each replacing the base's own.
  fn url(&self, base: &str, position: f64, extra: Vec<(&str, String)>) -> String {
    let mut set = vec![
      ("ver", "2".to_owned()),
      ("cpn", self.cpn.clone()),
      ("cmt", seconds(position)),
      // Otherwise YouTube counts it as a short (yt-dlp).
      ("el", "detailpage".to_owned()),
      ("c", "WEB".to_owned()),
      ("cver", self.client_version.clone()),
    ];
    set.extend(extra);
    let Ok(mut url) = reqwest::Url::parse(base) else {
      return base.to_owned();
    };
    let kept: Vec<(String, String)> = url
      .query_pairs()
      .filter(|(k, _)| !set.iter().any(|(key, _)| key == k))
      .map(|(k, v)| (k.into_owned(), v.into_owned()))
      .collect();
    url
      .query_pairs_mut()
      .clear()
      .extend_pairs(kept)
      .extend_pairs(set);
    url.into()
  }
}

/// Seconds as the stats pings write them, e.g. `12.345`.
fn seconds(value: f64) -> String {
  format!("{:.3}", value.max(0.0))
}

impl std::fmt::Debug for Tracking {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str("Tracking")
  }
}

/// A segment of playback for [`crate::Client::report_watchtime`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watchtime {
  /// Where the segment started, seconds of the video.
  pub from: f64,
  /// Where it ended: the current position, which youtube.com resumes from.
  pub to: f64,
  /// Playback is paused (or stopped) at `to`.
  pub paused: bool,
  /// The last ping of this playback (the page goes away or the video ended).
  pub last: bool,
}

/// A playable stream: an HLS video variant and its separate audio rendition.
#[derive(Clone, PartialEq)]
pub struct Stream {
  /// Video media playlist URL. Contains the user's IP: never log it.
  pub video_url: String,
  /// Audio media playlist URL (YouTube's HLS variants are video only), or the local URL of
  /// [`Self::audio_proxy`]'s audio.
  pub audio_url: Option<String>,
  /// Serves the direct audio format when the master's audio renditions are not served yet (a
  /// recent video): every quality's audio points at it, so it must live as long as the
  /// playback.
  pub audio_proxy: Option<crate::DirectProxy>,
  /// `RESOLUTION` of the variant, e.g. `1920x1080`.
  pub resolution: String,
  /// `CODECS` of the variant.
  pub codecs: String,
  /// User-Agent the playlists and segments must be fetched with.
  pub user_agent: &'static str,
  /// Every quality of the master playlist, highest first (the chosen one included).
  pub qualities: Vec<crate::hls::Variant>,
  /// Subtitle tracks.
  pub captions: Vec<Caption>,
  /// Preview thumbnails for the seek bar, when YouTube has them (not for lives).
  pub storyboard: Option<Storyboard>,
  /// A live broadcast happening now: its playlists are windows ending at the live edge.
  pub live: Option<Live>,
}

/// The direct (DASH) formats of a video the bot check refuses to VISIONOS, through `tv_samsung`
/// ([`crate::Client::tv_offer`]): qualities above web_embedded's HLS, offered in the menu once
/// served. Their URLs carry the user's IP: never log them.
#[derive(Clone, Debug)]
pub struct DirectOffer {
  /// Highest first, from 1080p up.
  pub videos: Vec<DirectVideo>,
  /// The audio every video plays with.
  pub audio: DirectAudio,
  /// User-Agent the formats are fetched with.
  pub user_agent: &'static str,
  /// When the formats are served (403 before: the answer's pre-roll ads).
  pub served_at: std::time::Instant,
}

impl DirectOffer {
  /// Waits until the formats are served ([`Self::served_at`]).
  pub async fn served(&self) {
    tokio::time::sleep_until(self.served_at.into()).await;
  }
}

/// A direct video format, video only.
#[derive(Clone)]
pub struct DirectVideo {
  /// Shorter side, as [`crate::hls::Variant::height`].
  pub height: u32,
  /// `fps`.
  pub frame_rate: Option<u32>,
  /// `vp09.00.51.08`, `av01.0.13M.08`…
  pub codecs: String,
  /// HDR (PQ or HLG transfer).
  pub hdr: bool,
  /// `contentLength`, bytes.
  pub length: Option<u64>,
  /// Its URL, `n` solved. Contains the user's IP: never log it.
  pub url: String,
}

impl std::fmt::Debug for DirectVideo {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}p {}", self.height, self.codecs)
  }
}

impl DirectVideo {
  /// `2160p60 VP9 HDR`, `1440p AV1`.
  pub fn label(&self) -> String {
    let rate = match self.frame_rate {
      Some(fps) if fps > 30 => fps.to_string(),
      _ => String::new(),
    };
    let codec = if self.codecs.starts_with("av01") {
      "AV1"
    } else {
      "VP9"
    };
    let hdr = if self.hdr { " HDR" } else { "" };
    format!("{}p{rate} {codec}{hdr}", self.height)
  }
}

/// The direct audio format of a [`DirectOffer`].
#[derive(Clone)]
pub struct DirectAudio {
  /// `opus`, `mp4a.40.2`.
  pub codecs: String,
  /// `contentLength`, bytes.
  pub length: Option<u64>,
  /// Its URL, `n` solved. Contains the user's IP: never log it.
  pub url: String,
}

impl std::fmt::Debug for DirectAudio {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.codecs)
  }
}

/// What a live's playlists cover.
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
  /// Seconds the chosen variant's media playlist covered when the stream was resolved: mpv's
  /// timeline starts at its first segment, so the live edge was this far in. With a
  /// [`Live::proxy`], [`Live::length_now`] is where the edge is now.
  pub length: f64,
  /// How far back the broadcast can be watched, seconds; `None` when the live keeps no past.
  /// Through the [`Live::proxy`], up to YouTube's DVR length (`maxDvrDurationSec`, 12 h), which
  /// [`crate::LiveProxy::settled`] may shorten; else the `playlist_duration` of its HLS
  /// playlists (an hour). The window grows from the broadcast's start up to it, then slides.
  pub dvr_window: Option<f64>,
  /// The local proxy serving the live's playlists from its DASH segments (ADR 0025): the
  /// stream's URLs point at it, so it must live as long as the playback. `None`: YouTube's HLS
  /// window, an hour at most.
  pub proxy: Option<crate::LiveProxy>,
}

impl Live {
  /// Where the live edge is in a new mpv's timeline, seconds.
  pub fn length_now(&self) -> f64 {
    self
      .proxy
      .as_ref()
      .map_or(self.length, crate::LiveProxy::length)
  }
}

/// One DASH format of a live (`streamingData.adaptiveFormats`, VISIONOS): its segments are
/// fetched by number (`&sq=N`), each a whole fragmented MP4 or WebM (headers included).
#[derive(Clone, PartialEq)]
pub struct LiveFormat {
  /// YouTube's format number, e.g. 137 (1080p AVC), 140 (AAC).
  pub itag: u32,
  /// Signed URL, the user's IP inside: never log it.
  pub url: String,
  /// `video/mp4`, `video/webm`, `audio/mp4`.
  pub mime: String,
  /// `avc1.64002A`, `vp9`, `mp4a.40.2`.
  pub codecs: String,
  /// Width in pixels; 0 for audio.
  pub width: u32,
  /// Height in pixels; 0 for audio.
  pub height: u32,
  /// Frames per second (video).
  pub fps: Option<u32>,
  /// Average bits per second.
  pub bitrate: u64,
  /// Nominal length of a segment, seconds (`targetDurationSec`, 5 or 2 for low latency).
  pub segment: f64,
  /// How far back segments are kept, seconds (`maxDvrDurationSec`).
  pub max_dvr: f64,
}

impl LiveFormat {
  /// An audio format.
  pub fn audio(&self) -> bool {
    self.mime.starts_with("audio/")
  }
}

impl std::fmt::Debug for LiveFormat {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    // The URL embeds the user's IP and signatures.
    write!(
      f,
      "{} {} {}x{}",
      self.itag, self.codecs, self.width, self.height
    )
  }
}

impl std::fmt::Debug for Stream {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    // The URLs embed the user's IP and signatures.
    f.debug_struct("Stream")
      .field("resolution", &self.resolution)
      .field("codecs", &self.codecs)
      .field("audio", &self.audio_url.is_some())
      .field("live", &self.live)
      .finish_non_exhaustive()
  }
}

/// One search result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchResult {
  /// A video.
  Video(VideoItem),
  /// A channel.
  Channel(Channel),
  /// A playlist (or a course).
  Playlist(PlaylistSummary),
}

/// A page of search results and the token of the next page.
#[derive(Clone, Debug, Default)]
pub struct SearchPage {
  /// Videos, channels and playlists (mixes included) in display order; Shorts shelves are left
  /// out.
  pub results: Vec<SearchResult>,
  /// Token for [`crate::Client::search_more`], when there is more.
  pub continuation: Option<String>,
}

/// A channel the user is subscribed to, or found by a search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Channel {
  /// Channel id (`UC…`).
  pub id: String,
  /// Display name.
  pub name: String,
  /// Handle, e.g. `@AsmonTV`.
  pub handle: Option<String>,
  /// Localized subscriber count.
  pub subscribers: Option<String>,
  /// Avatar sizes.
  pub avatar: Vec<Thumbnail>,
  /// The channel's notification bell.
  pub notifications: Option<ChannelNotifications>,
}

/// How much YouTube notifies the user about a subscribed channel's new videos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationLevel {
  /// "Toutes": every new video (`NOTIFICATIONS_ACTIVE`).
  All,
  /// "Personnalisées": the ones YouTube picks (`NOTIFICATIONS_NONE`, the default).
  Personalized,
  /// "Aucune" (`NOTIFICATIONS_OFF`).
  None,
}

/// A subscribed channel's notification bell (`subscriptionNotificationToggleButtonRenderer`):
/// the current level and the levels it offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelNotifications {
  /// The level now.
  pub level: NotificationLevel,
  /// The levels the menu offers, in its order, and the `params` of the
  /// `notification/modify_channel_preference` call setting each one, as the menu carries
  /// them. Some channels offer only "Personnalisées" and "Aucune".
  pub options: Vec<(NotificationLevel, String)>,
}

impl ChannelNotifications {
  /// The params setting `level`, if the menu offers it.
  pub fn params(&self, level: NotificationLevel) -> Option<&str> {
    self
      .options
      .iter()
      .find(|(l, _)| *l == level)
      .map(|(_, params)| params.as_str())
  }
}

/// A comment (top-level or reply).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
  /// Comment id.
  pub id: String,
  /// Author display name (`@handle`).
  pub author: String,
  /// Author avatar URL.
  pub avatar: Option<String>,
  /// The author is the video's creator.
  pub by_creator: bool,
  /// Text, plain.
  pub text: String,
  /// The text's links (timestamps, URLs, mentions), by position.
  pub links: Vec<TextLink>,
  /// Localized age, e.g. `il y a 7 ans`.
  pub published: String,
  /// Localized like count without the user's like, empty when none.
  pub likes: String,
  /// Localized like count with the user's like (`likeCountLiked`): what a liked comment shows.
  pub likes_liked: String,
  /// The signed-in user's rating of the comment, as YouTube gave it.
  pub rating: LikeStatus,
  /// What the thumbs send, signed in only.
  pub actions: Option<CommentActions>,
  /// Number of replies as shown (localized), empty when none.
  pub replies: String,
  /// Token of the replies, for [`crate::Client::comments`].
  pub replies_continuation: Option<String>,
  /// What a reply to it sends ([`crate::Client::create_comment_reply`]), signed in only.
  pub reply_params: Option<String>,
  /// The action deleting it ([`crate::Client::delete_comment`]): the user's own comments only.
  pub delete_action: Option<String>,
}

/// The `action`s of a comment's thumbs (`performCommentActionEndpoint`), for
/// [`crate::Client::rate_comment`]. YouTube gives them to signed-in users only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentActions {
  /// Likes the comment.
  pub like: String,
  /// Removes the like.
  pub unlike: String,
  /// Dislikes the comment.
  pub dislike: String,
  /// Removes the dislike.
  pub undislike: String,
}

impl CommentActions {
  /// The action going from rating `from` to `to`; `None` when they are the same. Going from a
  /// like to a dislike (or back) takes one action: YouTube's own buttons send only the new one.
  pub fn get(&self, from: LikeStatus, to: LikeStatus) -> Option<&str> {
    let action = match (from, to) {
      (_, LikeStatus::Like) if from != to => &self.like,
      (_, LikeStatus::Dislike) if from != to => &self.dislike,
      (LikeStatus::Like, LikeStatus::Indifferent) => &self.unlike,
      (LikeStatus::Dislike, LikeStatus::Indifferent) => &self.undislike,
      _ => return None,
    };
    Some(action)
  }
}

/// A page of comments.
#[derive(Clone, Debug, Default)]
pub struct CommentPage {
  /// Comments in display order.
  pub comments: Vec<Comment>,
  /// Token of the next page.
  pub continuation: Option<String>,
  /// Localized total, e.g. `2,3 M commentaires` (first page only).
  pub count: Option<String>,
  /// The header's sort orders ("Les plus populaires", "Les plus récents"), first page only.
  pub sorts: Vec<CommentSort>,
  /// The header's field to write a comment, signed in, first page only.
  pub composer: Option<CommentComposer>,
}

/// The field of a video's comments header, signed in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentComposer {
  /// What a new comment sends ([`crate::Client::create_comment`]).
  pub params: String,
  /// The field's placeholder, in YouTube's language (`Ajoutez un commentaire…`).
  pub placeholder: Option<String>,
}

/// A sort order of a video's comments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentSort {
  /// Its label, in YouTube's language.
  pub label: String,
  /// Whether the page is in this order.
  pub selected: bool,
  /// Token of the first page in this order, for [`crate::Client::comments`].
  pub token: String,
}

/// Like and dislike counts from Return YouTube Dislike (dislikes are its estimate).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Votes {
  /// Likes.
  pub likes: u64,
  /// Estimated dislikes.
  pub dislikes: u64,
}

/// A page of the Shorts feed (`reel/…`): Shorts to play in order, picked by YouTube.
#[derive(Clone, Debug, Default)]
pub struct ShortsPage {
  /// Video ids, in order.
  pub ids: Vec<String>,
  /// Token for [`crate::Client::shorts_more`].
  pub continuation: Option<String>,
}

/// A playlist card: of the user's library (`FEplaylist_aggregation`: their own playlists, saved
/// ones, "Watch later" (`WL`) and "Liked videos" (`LL`)), a search or a watch page's related
/// list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistSummary {
  /// Playlist id (`PL…`, `WL`, `LL`…).
  pub id: String,
  /// Title.
  pub title: String,
  /// Localized video count as the badge shows it, e.g. `17 vidéos`.
  pub count: Option<String>,
  /// Its channel's name, outside the library.
  pub channel: Option<String>,
  /// Its channel's id (`UC…`), outside the library.
  pub channel_id: Option<String>,
  /// Localized details, e.g. `["Privée", "Playlist", "Mise à jour aujourd'hui"]` (library),
  /// `["Playlist"]` (search).
  pub metadata: Vec<String>,
  /// Thumbnail of its first video.
  pub thumbnails: Vec<Thumbnail>,
}

/// A playlist's page (`VL<id>`): its header and the first videos (100 at most).
#[derive(Clone, Debug, Default)]
pub struct Playlist {
  /// Playlist id.
  pub id: String,
  /// Title.
  pub title: String,
  /// Owner, e.g. `TeamFourStar`.
  pub owner: Option<String>,
  /// Localized video count, e.g. `69 vidéos`.
  pub count: Option<String>,
  /// Thumbnail of its first video.
  pub thumbnails: Vec<Thumbnail>,
  /// Playable videos in playlist order (deleted and private ones are left out). A video may
  /// appear twice.
  pub videos: Vec<VideoItem>,
  /// Token of the next videos, for [`crate::Client::playlist_more`].
  pub continuation: Option<String>,
}

/// A playlist the user can save a video to, from the "Save to playlist" dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistChoice {
  /// Playlist id (`WL`, `PL…`).
  pub id: String,
  /// Title.
  pub title: String,
  /// Whether the video is already in it.
  pub contains: bool,
  /// Only the user can see it (`PRIVATE`; `UNLISTED` and `PUBLIC` are not).
  pub private: bool,
}

/// A notification of the inbox (the title bar's bell on youtube.com).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
  /// Notification id.
  pub id: String,
  /// Text as YouTube writes it, e.g. `Asmongold TV a mis en ligne …` (spaces collapsed).
  pub message: String,
  /// Localized age, e.g. `il y a 1 heure`.
  pub sent: String,
  /// Whether the user has opened it.
  pub read: bool,
  /// The video it is about (a Short included).
  pub video_id: Option<String>,
  /// The video is a Short (`reelWatchEndpoint`).
  pub short: bool,
  /// What it announces.
  pub kind: NotificationKind,
  /// The channel's avatar.
  pub avatar: Vec<Thumbnail>,
  /// The video's thumbnail.
  pub thumbnails: Vec<Thumbnail>,
  /// What [`crate::Client::mark_notification_read`] sends: the notification's
  /// `recordNotificationInteractionsEndpoint`, as a click on it records it.
  pub read_token: Option<String>,
}

/// What a [`Notification`] announces, from the label YouTube tags its click with
/// (`ni-push-u-sub`, `ni-push-lbss`), the same in every language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NotificationKind {
  /// A subscribed channel uploaded a video or a Short.
  Upload,
  /// A subscribed channel went live.
  Live,
  /// Anything else (a reply, a mention, a recommendation…).
  #[default]
  Other,
}

/// A titled group of notifications ("Important", "Autres notifications").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationSection {
  /// Title, empty for the notifications of a next page.
  pub title: String,
  /// Notifications, newest first within YouTube's grouping.
  pub items: Vec<Notification>,
}

/// A page of the inbox.
#[derive(Clone, Debug, Default)]
pub struct NotificationPage {
  /// Sections in display order. A next page has one untitled section, which continues the
  /// last one.
  pub sections: Vec<NotificationSection>,
  /// Token of the next page, for [`crate::Client::notifications_more`].
  pub continuation: Option<String>,
}
