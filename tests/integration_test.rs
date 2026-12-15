// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-player (AAA pattern).

use sigmaos_player::{
    Codec, KeybindingMap, LanguageTag, MediaFile, PlaybackState, Player, PlayerError, Playlist,
    SubtitleTrack,
};
use std::path::PathBuf;

fn tmp_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sigmaos-player-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn video(path: &str) -> MediaFile {
    MediaFile::builder(path)
        .video_codec(Codec::H264)
        .audio_codec(Codec::Aac)
        .duration_secs(3661)
        .build()
}

#[test]
fn codec_parse_aliases_and_display() {
    // Arrange & Act & Assert
    assert_eq!(Codec::parse("H264").unwrap(), Codec::H264);
    assert_eq!(Codec::parse("avc").unwrap(), Codec::H264);
    assert_eq!(Codec::parse("HEVC").unwrap(), Codec::H265);
    assert_eq!(Codec::parse("mp4v").unwrap(), Codec::Mpeg4);
    assert_eq!(
        Codec::parse("exotic").unwrap(),
        Codec::Other("exotic".into())
    );
    assert!(Codec::parse("").is_err());
    assert_eq!(Codec::H264.to_string(), "H.264/AVC");
}

#[test]
fn codec_is_video_distinguishes_audio_only() {
    // Arrange & Act & Assert
    assert!(Codec::Av1.is_video());
    assert!(Codec::Vp9.is_video());
    assert!(!Codec::Mp3.is_video());
    assert!(!Codec::Flac.is_video());
    assert!(!Codec::Aac.is_video());
}

#[test]
fn media_file_duration_display_formats_hms() {
    // Arrange & Act
    let f = video("/media/movie.mkv");

    // Assert
    assert_eq!(f.duration_display(), "01:01:01");
    assert_eq!(f.file_name(), "movie.mkv");
    assert!(f.has_video());
}

#[test]
fn audio_only_file_reports_no_video() {
    // Arrange
    let f = MediaFile::builder("/music/song.flac")
        .audio_codec(Codec::Flac)
        .duration_secs(200)
        .build();

    // Act & Assert
    assert!(!f.has_video());
    assert_eq!(f.duration_display(), "00:03:20");
}

#[test]
fn keybinding_map_rejects_duplicate_and_empty() {
    // Arrange
    let mut map = KeybindingMap::new();
    map.bind("space", "toggle-pause").unwrap();

    // Act & Assert
    assert_eq!(
        map.bind("space", "quit"),
        Err(PlayerError::DuplicateKeybinding("space".into()))
    );
    assert_eq!(map.bind("x", "  "), Err(PlayerError::EmptyAction));
}

#[test]
fn keybinding_unbind_returns_old_action() {
    // Arrange
    let mut map = KeybindingMap::new();
    map.bind("q", "quit").unwrap();

    // Act
    let old = map.unbind("q");

    // Assert
    assert_eq!(old.as_deref(), Some("quit"));
    assert_eq!(map.action_for("q"), None);
}

#[test]
fn default_bindings_cover_transport_controls() {
    // Arrange
    let map = KeybindingMap::default_bindings();

    // Act & Assert
    assert_eq!(map.action_for("space"), Some("toggle-pause"));
    assert_eq!(map.action_for("l"), Some("playlist-next"));
    assert_eq!(map.action_for("s"), Some("cycle-subtitles"));
    assert_eq!(map.len(), 13);
}

#[test]
fn playlist_advance_and_prev_without_loop_error_at_ends() {
    // Arrange
    let mut pl = Playlist::new();
    pl.push(video("/a.mkv"));
    pl.push(video("/b.mkv"));

    // Act & Assert: at last item, advance errors (no loop); prev works
    pl.jump(1).unwrap();
    assert!(pl.advance().is_err());
    assert_eq!(pl.prev().unwrap().file_name(), "a.mkv");
    assert!(pl.prev().is_err()); // already at first
}

#[test]
fn playlist_loops_when_enabled() {
    // Arrange
    let mut pl = Playlist::new();
    pl.push(video("/a.mkv"));
    pl.push(video("/b.mkv"));
    pl.loop_playlist = true;
    pl.jump(1).unwrap();

    // Act
    let next = pl.advance().unwrap();

    // Assert
    assert_eq!(next.file_name(), "a.mkv");
    assert_eq!(pl.cursor(), 0);
}

#[test]
fn empty_playlist_operations_error() {
    // Arrange
    let mut pl = Playlist::new();

    // Act & Assert
    assert!(pl.advance().is_err());
    assert!(pl.prev().is_err());
    assert!(pl.jump(0).is_err());
    assert!(pl.current().is_none());
}

#[test]
fn play_requires_nonempty_playlist() {
    // Arrange
    let mut p = Player::new();

    // Act & Assert
    assert_eq!(p.play(), Err(PlayerError::EmptyPlaylist));
    assert_eq!(p.state(), PlaybackState::Stopped);
}

#[test]
fn pause_only_valid_from_playing_or_buffering() {
    // Arrange
    let mut p = Player::new();
    p.playlist.push(video("/a.mkv"));

    // Act & Assert: pause while stopped is invalid
    assert!(matches!(
        p.pause(),
        Err(PlayerError::InvalidState {
            current: PlaybackState::Stopped,
            ..
        })
    ));

    // Act: play -> pause -> play resumes
    p.play().unwrap();
    p.pause().unwrap();
    assert_eq!(p.state(), PlaybackState::Paused);
    p.play().unwrap();
    assert_eq!(p.state(), PlaybackState::Playing);
}

#[test]
fn buffering_only_from_playing_and_play_resumes() {
    // Arrange
    let mut p = Player::new();
    p.playlist.push(video("/a.mkv"));

    // Act & Assert
    assert!(p.set_buffering().is_err()); // stopped
    p.play().unwrap();
    p.set_buffering().unwrap();
    assert_eq!(p.state(), PlaybackState::Buffering);
    p.play().unwrap(); // buffering -> playing
    assert_eq!(p.state(), PlaybackState::Playing);
}

#[test]
fn volume_bounds_are_enforced() {
    // Arrange
    let mut p = Player::new();
    assert_eq!(p.volume(), 100);

    // Act & Assert
    p.set_volume(200).unwrap();
    assert_eq!(p.set_volume(201), Err(PlayerError::VolumeOutOfRange(201)));
    p.set_volume(0).unwrap();
    assert_eq!(p.volume(), 0);
}

#[test]
fn speed_bounds_are_enforced() {
    // Arrange
    let mut p = Player::new();
    assert_eq!(p.speed(), 1.0);

    // Act & Assert
    p.set_speed(2.5).unwrap();
    assert!(matches!(
        p.set_speed(0.05),
        Err(PlayerError::SpeedOutOfRange(_))
    ));
    assert!(matches!(
        p.set_speed(4.5),
        Err(PlayerError::SpeedOutOfRange(_))
    ));
    assert_eq!(p.speed(), 2.5);
}

#[test]
fn mute_toggle_is_symmetric() {
    // Arrange
    let mut p = Player::new();
    assert!(!p.muted());

    // Act
    p.toggle_mute();
    let m1 = p.muted();
    p.toggle_mute();

    // Assert
    assert!(m1);
    assert!(!p.muted());
}

#[test]
fn subtitle_selection_validates_track_index() {
    // Arrange
    let mut p = Player::new();
    p.add_subtitle_track(SubtitleTrack {
        index: 2,
        language: LanguageTag::new("pt-BR"),
        label: "Português".into(),
        is_forced: false,
    });

    // Act & Assert
    assert!(p.select_subtitle(2).is_ok());
    assert_eq!(p.active_subtitle(), Some(2));
    assert!(p.select_subtitle(99).is_err());
    p.disable_subtitles();
    assert_eq!(p.active_subtitle(), None);
}

#[test]
fn save_and_load_roundtrip_preserves_player_state() {
    // Arrange
    let mut p = Player::new();
    p.playlist.push(video("/media/a.mkv"));
    p.playlist.push(video("/media/b.mkv"));
    p.play().unwrap();
    p.set_volume(42).unwrap();
    p.set_speed(1.5).unwrap();
    p.toggle_mute();
    p.playlist.jump(1).unwrap();
    let path = tmp_path("player.json");

    // Act
    p.save_to(&path).unwrap();
    let loaded = Player::load_from(&path).unwrap();

    // Assert
    assert_eq!(loaded.state(), PlaybackState::Playing);
    assert_eq!(loaded.volume(), 42);
    assert_eq!(loaded.speed(), 1.5);
    assert!(loaded.muted());
    assert_eq!(loaded.playlist.len(), 2);
    assert_eq!(loaded.playlist.cursor(), 1);
}

#[test]
fn load_from_corrupt_json_is_io_error() {
    // Arrange
    let path = tmp_path("bad-player.json");
    std::fs::write(&path, "{oops").unwrap();

    // Act
    let err = Player::load_from(&path).unwrap_err();

    // Assert
    assert!(matches!(err, PlayerError::Io(_)));
}
