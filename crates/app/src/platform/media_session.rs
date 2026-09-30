//! Host-owned OS media session: the bridge between InkVault's Read Aloud playback and the
//! operating system's own transport controls.
//!
//! Without this module the OS does not know InkVault is playing anything. The media keys (the
//! keyboard pause key, the transport buttons on headphones, the Control Center / Now Playing
//! widget) are delivered to whichever application currently owns the system's "now playing" slot,
//! so pressing pause while InkVault reads a note did nothing at all and the forward button
//! belonged to some other application. Registering with the platform media session is what makes
//! those controls address *this* application.
//!
//! # The event path never touches GPUI
//!
//! The platform delivers a transport command on a thread this crate does not own. Calling into the
//! workspace from there would be a re-entrant mutation of an entity the UI is midway through using,
//! so the handler does exactly one thing: it pushes a [`MediaSessionEvent`] into a bounded channel.
//! [`MediaSession::new`] hands the receiving end back to the caller, and the existing frame pump
//! drains it on the main thread. That is the same "worker -> bounded channel -> pump" shape the
//! read-aloud, spellcheck and search workers already use, so it adds no new lifecycle.
//!
//! # Capability, not a promise
//!
//! [`MEDIA_SESSION_IS_WIRED`] answers whether this build registers with a real platform session. It
//! is `true` on macOS only. Windows needs the SMTC surface of the `windows` crate already in the
//! dependency graph; Linux needs MPRIS over the `zbus` version already in the graph (pulled in by
//! `trash`). Neither is implemented, and this constant is what stops the rest of the application
//! from claiming otherwise — the same shape [`crate::rich_clipboard::PASTE_READS_RICH_TEXT`] uses
//! for the platforms whose clipboard read is still a helper process.
//!
//! # Why not `souvlaki`
//!
//! `souvlaki` is the obvious cross-platform crate for this and it was evaluated first. It is
//! rejected here because its requirements would add a third `core-graphics` and a third `cocoa`
//! major on macOS, a fourth `windows` major on Windows, and on Linux either a native `libdbus`
//! dependency or a second async runtime (its `use_zbus` backend spawns its own thread and a
//! `pollster` executor). `objc2-media-player` sits in the same `objc2` family this workspace
//! already depends on for the pasteboard and adds no second copy of anything.

// The metadata, playback and event types are *constructed* only by the macOS backend. On a platform
// whose backend is still the documented stub they are still part of this module's interface — the
// pump drains the same channel and the tests exercise the same helpers — but a binary crate's
// `dead_code` analysis cannot see that, so it is silenced only where it is wrong. On macOS the lint
// stays live and would catch a genuinely unreachable registration.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::time::Duration;

use async_channel::Receiver;

/// Whether this build registers InkVault with the operating system's media session.
///
/// `false` means the media keys keep going to whichever other application owns the system's now
/// playing slot, and the transport controls in Control Center do not address InkVault.
pub const MEDIA_SESSION_IS_WIRED: bool = cfg!(target_os = "macos");

/// A transport command delivered by the operating system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaSessionEvent {
    /// Play/pause from one control, which is how the keyboard pause key arrives.
    Toggle,
    Play,
    Pause,
    /// The forward transport button. Read Aloud reads this as "next chunk".
    Next,
    /// The back transport button: "previous chunk".
    Previous,
    Stop,
}

/// What the system should show for the item currently being spoken.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaSessionMetadata {
    /// The text being spoken. A chunk of speech is the "track" here, so this is the chunk's own
    /// text rather than the note's name — the note's name is the artist line.
    pub title: String,
    /// The note being read.
    pub artist: String,
    /// The vault, so two open vaults are distinguishable.
    pub album: String,
    /// Length of the current chunk, when the backend could measure it.
    pub duration: Option<Duration>,
}

/// What the system should show as the playback state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaSessionPlayback {
    /// Nothing is being spoken; the session releases the system's now playing slot.
    Stopped,
    Playing {
        elapsed: Duration,
    },
    Paused {
        elapsed: Duration,
    },
}

/// The process-wide media session handle.
///
/// Cheap to hold: on macOS it owns the registration and the handler targets the system requires to
/// stay alive, and on every other platform it owns a channel that never yields.
pub struct MediaSession {
    platform: platform::PlatformSession,
}

impl MediaSession {
    /// Create the session and the receiving end of its event channel.
    ///
    /// The receiver must be drained from the main thread — the frame pump is the right place. The
    /// session is inert until the first [`Self::set_playback`], so a build where nothing is spoken
    /// never takes the system's now playing slot away from whatever else is playing.
    #[must_use]
    pub fn new() -> (Self, Receiver<MediaSessionEvent>) {
        // Bounded at a depth no human transport gesture can reach: the pump drains every frame, so
        // this is only ever non-empty if a command arrives between two frames. A full send is
        // dropped rather than blocking, because blocking the platform's callback thread on the UI
        // thread is the one thing that must not happen here.
        let (events, receiver) = async_channel::bounded(8);
        // The sender lives inside the platform session, which is what keeps the channel open on a
        // platform where nothing is registered: the pump's drain loop is then identical everywhere.
        let platform = platform::PlatformSession::new(events);
        (Self { platform }, receiver)
    }

    /// Publish what is being spoken. A redundant push is ignored, so a caller may call this on every
    /// chunk without rebuilding an OS dictionary per frame.
    pub fn set_metadata(&self, metadata: &MediaSessionMetadata) {
        self.platform.set_metadata(metadata);
    }

    /// Publish the playback state.
    pub fn set_playback(&self, playback: MediaSessionPlayback) {
        self.platform.set_playback(playback);
    }
}

impl Default for MediaSession {
    fn default() -> Self {
        Self::new().0
    }
}

/// Longest label handed to the system, in characters.
///
/// The Control Center tile is a few hundred points wide; a whole paragraph there is unreadable and
/// costs an `NSString` allocation per chunk.
pub const METADATA_LABEL_CHARS: usize = 120;

/// Collapse a value to one line and trim it to `limit` characters.
///
/// The trim happens on a character boundary, so a multi-byte value is shortened rather than sliced
/// through a code point.
#[must_use]
pub fn bounded_label(value: &str, limit: usize) -> String {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.chars().count() <= limit {
        return value;
    }
    let mut trimmed: String = value.chars().take(limit.saturating_sub(1)).collect();
    trimmed.push('…');
    trimmed
}

#[cfg(target_os = "macos")]
use macos as platform;

/// Nothing is registered on this platform yet.
///
/// The sender is held so the channel stays open but silent, which keeps the pump's drain loop
/// identical on every platform. Windows and Linux are planned: SMTC through the `windows` crate and
/// MPRIS through the `zbus` version already in the graph. Until one of them lands,
/// [`MEDIA_SESSION_IS_WIRED`] is `false` and the media keys keep going to whichever application owns
/// the system's now playing slot.
#[cfg(not(target_os = "macos"))]
mod platform {
    use super::{MediaSessionEvent, MediaSessionMetadata, MediaSessionPlayback};
    use async_channel::Sender;

    pub(super) struct PlatformSession {
        _events: Sender<MediaSessionEvent>,
    }

    impl PlatformSession {
        pub(super) fn new(events: Sender<MediaSessionEvent>) -> Self {
            Self { _events: events }
        }

        pub(super) fn set_metadata(&self, _metadata: &MediaSessionMetadata) {}

        pub(super) fn set_playback(&self, _playback: MediaSessionPlayback) {}
    }
}

/// macOS: `MediaPlayer`'s remote command center and now playing info center.
///
/// The second place in this workspace allowed to use `unsafe`, for the same reason as the first: the
/// only way to reach the API is through Objective-C message sends, and `objc2` exposes those methods
/// as `unsafe fn` because the compiler cannot check the receiver's real class or the method's
/// argument types. The exception is a whole module rather than a single function so the audit can
/// pin it by path, and `unsafe_code` stays `deny` in every other crate and module of the workspace.
#[cfg(target_os = "macos")]
mod macos {
    #![allow(unsafe_code)]

    use super::{MediaSessionEvent, MediaSessionMetadata, MediaSessionPlayback, bounded_label};
    use async_channel::Sender;
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_foundation::{NSMutableDictionary, NSNumber, NSString};
    use objc2_media_player::{
        MPMediaItemPropertyAlbumTitle, MPMediaItemPropertyArtist,
        MPMediaItemPropertyPlaybackDuration, MPMediaItemPropertyTitle, MPNowPlayingInfoCenter,
        MPNowPlayingInfoPropertyElapsedPlaybackTime, MPNowPlayingInfoPropertyPlaybackRate,
        MPNowPlayingPlaybackState, MPRemoteCommand, MPRemoteCommandCenter, MPRemoteCommandEvent,
        MPRemoteCommandHandlerStatus,
    };
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::time::Duration;

    /// The `MediaPlayer` registration.
    ///
    /// Not `Send`, on purpose: the command center and the info center are main-thread singletons,
    /// and a non-`Send` handle makes "only the UI thread talks to them" a compile-time fact rather
    /// than a convention.
    pub(super) struct PlatformSession {
        /// The opaque targets `addTargetWithHandler` returned. The system keeps a handler alive only
        /// while the caller holds this reference, so dropping one would silently unregister that
        /// command — which is why they live here for the session's lifetime.
        _targets: Vec<Retained<AnyObject>>,
        published: RefCell<Published>,
    }

    /// The last values handed to the system, so a redundant push costs nothing.
    #[derive(Default)]
    struct Published {
        metadata: Option<MediaSessionMetadata>,
        playback: Option<MediaSessionPlayback>,
    }

    impl PlatformSession {
        pub(super) fn new(events: Sender<MediaSessionEvent>) -> Self {
            let mut targets = Vec::with_capacity(6);
            // SAFETY: `sharedCommandCenter` is a process-wide singleton whose lifetime is the
            // process. Each command object below is owned by it, and the `Retained<MPRemoteCommand>`
            // values are used only to configure it and to register a target.
            unsafe {
                let center = MPRemoteCommandCenter::sharedCommandCenter();
                for (command, event) in [
                    (center.togglePlayPauseCommand(), MediaSessionEvent::Toggle),
                    (center.playCommand(), MediaSessionEvent::Play),
                    (center.pauseCommand(), MediaSessionEvent::Pause),
                    // The forward transport button. Read Aloud reads it as "next chunk", which is
                    // exactly what a track skip means for a queue of spoken segments.
                    (center.nextTrackCommand(), MediaSessionEvent::Next),
                    (center.previousTrackCommand(), MediaSessionEvent::Previous),
                    (center.stopCommand(), MediaSessionEvent::Stop),
                ] {
                    targets.push(attach(&command, event, events.clone()));
                }
            }
            Self {
                _targets: targets,
                published: RefCell::new(Published::default()),
            }
        }

        pub(super) fn set_metadata(&self, metadata: &MediaSessionMetadata) {
            let mut published = self.published.borrow_mut();
            if published.metadata.as_ref() == Some(metadata) {
                return;
            }
            published.metadata = Some(metadata.clone());
            Self::publish(&published);
        }

        pub(super) fn set_playback(&self, playback: MediaSessionPlayback) {
            let mut published = self.published.borrow_mut();
            if published.playback == Some(playback) {
                return;
            }
            published.playback = Some(playback);
            Self::publish(&published);
        }

        /// Hand the current state to the framework.
        ///
        /// Both slots are read together and the dictionary is rebuilt from scratch rather than
        /// merged, so there is exactly one owner of what the tile shows. This runs on state
        /// transitions only — never per frame — so the allocation is not on any hot path.
        ///
        /// # Safety
        ///
        /// Must run on the main thread with the framework's singletons live.
        fn publish(published: &Published) {
            // SAFETY: `defaultCenter` is a process-wide singleton. `setPlaybackState` takes the
            // framework's own enum, and `setNowPlayingInfo(None)` is the documented way to release
            // the now playing slot. `playbackState` has to be written on every transition: the
            // framework's own documentation says remote control may not work otherwise, which is the
            // entire point of this module.
            unsafe {
                let center = MPNowPlayingInfoCenter::defaultCenter();
                // The arms are exhaustive and the match is the last statement, so the stopped arm
                // falls out of the function the same way the other two do. `setNowPlayingInfo(None)`
                // is what actually releases the slot; clearing the state alone would leave a tile.
                match published.playback {
                    None | Some(MediaSessionPlayback::Stopped) => {
                        center.setPlaybackState(MPNowPlayingPlaybackState::Stopped);
                        center.setNowPlayingInfo(None);
                    }
                    Some(MediaSessionPlayback::Playing { elapsed }) => {
                        center.setNowPlayingInfo(Some(&info_dictionary(published, elapsed)));
                        center.setPlaybackState(MPNowPlayingPlaybackState::Playing);
                    }
                    Some(MediaSessionPlayback::Paused { elapsed }) => {
                        center.setNowPlayingInfo(Some(&info_dictionary(published, elapsed)));
                        center.setPlaybackState(MPNowPlayingPlaybackState::Paused);
                    }
                }
            }
        }
    }

    /// Build the now playing dictionary for one publish.
    ///
    /// # Safety
    ///
    /// The keys are the framework's own `extern` statics, so merely naming one is the unsafe
    /// operation; the values are `NSString`/`NSNumber`, which is the type contract
    /// `setNowPlayingInfo` states.
    unsafe fn info_dictionary(
        published: &Published,
        elapsed: Duration,
    ) -> Retained<NSMutableDictionary<NSString, AnyObject>> {
        let info = NSMutableDictionary::<NSString, AnyObject>::new();
        if let Some(metadata) = published.metadata.as_ref() {
            let title =
                NSString::from_str(&bounded_label(&metadata.title, super::METADATA_LABEL_CHARS));
            let artist = NSString::from_str(&bounded_label(
                &metadata.artist,
                super::METADATA_LABEL_CHARS,
            ));
            let album =
                NSString::from_str(&bounded_label(&metadata.album, super::METADATA_LABEL_CHARS));
            unsafe {
                info.insert(MPMediaItemPropertyTitle, &title);
                info.insert(MPMediaItemPropertyArtist, &artist);
                info.insert(MPMediaItemPropertyAlbumTitle, &album);
                if let Some(duration) = metadata.duration {
                    let seconds = NSNumber::new_f64(duration.as_secs_f64());
                    info.insert(MPMediaItemPropertyPlaybackDuration, &seconds);
                }
            }
        }
        // The rate is what lets the system advance the scrubber itself between publishes: 1 while
        // speaking, 0 while paused. Without it the tile shows a frozen position.
        let rate = if matches!(
            published.playback,
            Some(MediaSessionPlayback::Playing { .. })
        ) {
            1.0
        } else {
            0.0
        };
        unsafe {
            let elapsed_value = NSNumber::new_f64(elapsed.as_secs_f64());
            let rate_value = NSNumber::new_f64(rate);
            info.insert(MPNowPlayingInfoPropertyElapsedPlaybackTime, &elapsed_value);
            info.insert(MPNowPlayingInfoPropertyPlaybackRate, &rate_value);
        }
        info
    }

    /// Register one command's handler and enable it.
    ///
    /// Returns the opaque target the system hands back, which the caller must keep alive.
    fn attach(
        command: &MPRemoteCommand,
        event: MediaSessionEvent,
        events: Sender<MediaSessionEvent>,
    ) -> Retained<AnyObject> {
        let handler = RcBlock::new(
            move |_event: NonNull<MPRemoteCommandEvent>| -> MPRemoteCommandHandlerStatus {
                // `try_send` never blocks: this runs on a thread the UI does not own, and a full
                // queue means the pump is already about to apply a newer gesture.
                let _ = events.try_send(event);
                MPRemoteCommandHandlerStatus::Success
            },
        );
        // SAFETY: the handler's signature matches the method's declared block type, and the command
        // is the framework's own object. `setEnabled` is what makes the button appear at all.
        unsafe {
            command.setEnabled(true);
            command.addTargetWithHandler(&handler)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_starts_without_taking_the_now_playing_slot() {
        // Constructing the session must not publish anything: an editor that is merely open should
        // not steal the transport controls from whatever the user is actually listening to.
        let (session, events) = MediaSession::new();
        assert!(events.try_recv().is_err());
        session.set_playback(MediaSessionPlayback::Stopped);
    }

    #[test]
    fn the_capability_constant_matches_the_wired_platform() {
        // The constant is what the rest of the application reads before claiming the media keys
        // work, so it has to track the platform rather than be hard-coded.
        assert_eq!(MEDIA_SESSION_IS_WIRED, cfg!(target_os = "macos"));
    }

    #[test]
    fn bounded_label_collapses_whitespace_and_stays_on_character_boundaries() {
        assert_eq!(bounded_label("  a \n b\tc  ", 40), "a b c");
        let long = "и".repeat(300);
        let trimmed = bounded_label(&long, 10);
        assert_eq!(trimmed.chars().count(), 10);
        assert!(trimmed.ends_with('…'));
        // Slicing through a code point would panic or produce replacement characters; every char of
        // the result must be the original two-byte character or the ellipsis.
        assert!(trimmed.chars().all(|ch| ch == 'и' || ch == '…'));
    }

    #[test]
    fn bounded_label_leaves_a_short_value_alone() {
        assert_eq!(
            bounded_label("Reading mode", METADATA_LABEL_CHARS),
            "Reading mode"
        );
        assert_eq!(bounded_label("", METADATA_LABEL_CHARS), "");
    }
}
