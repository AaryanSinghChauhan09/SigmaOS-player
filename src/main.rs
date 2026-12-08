//! SigmaOS-player — media player state CLI.
//!
//! State: $XDG_DATA_HOME/sigmaos/player.json (or --file PATH)
//!
//!   add <file> [--title T] [--video h264|...] [--audio mp3|...]
//!       [--duration SECS] [--bitrate KBPS] [--res WxH]
//!   list | remove <idx> | clear
//!   play | pause | stop | next | prev | jump <idx>
//!   volume <0-200> | mute | speed <0.1-4.0>
//!   sub add <idx> <lang> <label> [--forced] | sub select <idx> | sub off | subs
//!   keys list | keys bind <key> <action> | keys unbind <key>
//!   state

use sigmaos_player::{Codec, LanguageTag, MediaFile, Player, SubtitleTrack};
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("sigmaos/player.json")
}

fn codec_from_ext(path: &str) -> Option<Codec> {
    let ext = PathBuf::from(path)
        .extension()?
        .to_str()?
        .to_ascii_lowercase();
    Codec::parse(&ext)
        .ok()
        .filter(|c| !matches!(c, Codec::Other(_)))
}

fn opt(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|p| args.get(p + 1))
        .cloned()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut path = state_path();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--file" && i + 1 < args.len() {
            path = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    if rest.is_empty() {
        eprintln!("usage: player add|list|play|pause|stop|next|prev|jump|volume|mute|speed|sub|keys|state ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut player = match std::fs::read_to_string(&path)
        .ok()
        .and_then(|_| Player::load_from(&path).ok())
    {
        Some(p) => p,
        None => Player::new(),
    };
    let persist = |p: &Player| -> Result<(), String> {
        if let Some(par) = path.parent() {
            std::fs::create_dir_all(par).map_err(|e| e.to_string())?;
        }
        p.save_to(&path).map_err(|e| e.to_string())
    };
    let code = match rest[0].as_str() {
        "add" => {
            let Some(f) = rest.get(1) else {
                return ExitCode::from(2);
            };
            let mut b = MediaFile::builder(f);
            if let Some(v) = opt(&rest, "--video").and_then(|s| Codec::parse(&s).ok()) {
                b = b.video_codec(v);
            } else if let Some(c) = codec_from_ext(f).filter(|c| c.is_video()) {
                b = b.video_codec(c);
            }
            if let Some(a) = opt(&rest, "--audio").and_then(|s| Codec::parse(&s).ok()) {
                b = b.audio_codec(a);
            }
            if let Some(d) = opt(&rest, "--duration").and_then(|s| s.parse().ok()) {
                b = b.duration_secs(d);
            }
            if let Some(k) = opt(&rest, "--bitrate").and_then(|s| s.parse().ok()) {
                b = b.bitrate_kbps(k);
            }
            if let Some(r) = opt(&rest, "--res") {
                if let Some((w, h)) = r
                    .split_once('x')
                    .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
                {
                    b = b.resolution(w, h);
                }
            }
            if let Some(t) = opt(&rest, "--title") {
                b = b.title(t);
            }
            let media = b.build();
            player.playlist.push(media);
            match persist(&player) {
                Ok(()) => {
                    println!("added {} ({} items)", f, player.playlist.len());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "list" => {
            for (i, m) in player.playlist.items().iter().enumerate() {
                let cur = if i == player.playlist.cursor() {
                    ">"
                } else {
                    " "
                };
                println!(
                    "{cur} {:>3} {:<40} {:?} {}",
                    i,
                    m.file_name(),
                    m.video_codec,
                    m.duration_display()
                );
            }
            println!("-- {} item(s)", player.playlist.len());
            ExitCode::SUCCESS
        }
        "remove" => {
            // Playlist has no remove; rebuild without index
            let Some(idx) = rest.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                return ExitCode::from(2);
            };
            let items: Vec<_> = player.playlist.items().to_vec();
            if idx >= items.len() {
                return fail(format!("index {idx} out of range"));
            }
            let mut np = Player::new();
            np.playlist.loop_playlist = player.playlist.loop_playlist;
            for (i, m) in items.into_iter().enumerate() {
                if i != idx {
                    np.playlist.push(m);
                }
            }
            // preserve cursor clamp
            player = np;
            match persist(&player) {
                Ok(()) => {
                    println!("removed {idx}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "clear" => {
            player.playlist = Default::default();
            match persist(&player) {
                Ok(()) => {
                    println!("cleared");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "play" | "pause" | "stop" | "next" | "prev" | "jump" => {
            let r = match rest[0].as_str() {
                "play" => player.play().map(|_| ()),
                "pause" => player.pause().map(|_| ()),
                "stop" => {
                    player.stop();
                    Ok(())
                }
                "next" => player.playlist.advance().map(|_| ()),
                "prev" => player.playlist.prev().map(|_| ()),
                "jump" => {
                    let Some(i) = rest.get(1).and_then(|s| s.parse().ok()) else {
                        return ExitCode::from(2);
                    };
                    player.playlist.jump(i).map(|_| ())
                }
                _ => unreachable!(),
            };
            match r {
                Ok(()) => match persist(&player) {
                    Ok(()) => {
                        println!("state={:?}", player.state());
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e.to_string()),
            }
        }
        "volume" => {
            let Some(v) = rest.get(1).and_then(|s| s.parse().ok()) else {
                return ExitCode::from(2);
            };
            match player.set_volume(v) {
                Ok(()) => match persist(&player) {
                    Ok(()) => {
                        println!("volume={}", player.volume());
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e.to_string()),
            }
        }
        "mute" => {
            player.toggle_mute();
            match persist(&player) {
                Ok(()) => {
                    println!("muted={}", player.muted());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "speed" => {
            let Some(s) = rest.get(1).and_then(|s| s.parse().ok()) else {
                return ExitCode::from(2);
            };
            match player.set_speed(s) {
                Ok(()) => match persist(&player) {
                    Ok(()) => {
                        println!("speed={:.2}", player.speed());
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e.to_string()),
            }
        }
        "sub" => match rest.get(1).map(String::as_str) {
            Some("add") => {
                let (Some(idx), Some(lang), Some(label)) = (
                    rest.get(2).and_then(|s| s.parse().ok()),
                    rest.get(3),
                    rest.get(4),
                ) else {
                    return ExitCode::from(2);
                };
                let forced = rest.iter().any(|a| a == "--forced");
                player.add_subtitle_track(SubtitleTrack {
                    index: idx,
                    language: LanguageTag::new(lang),
                    label: label.clone(),
                    is_forced: forced,
                });
                match persist(&player) {
                    Ok(()) => {
                        println!("added subtitle [{idx}] {label}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                }
            }
            Some("select") => {
                let Some(i) = rest.get(2).and_then(|s| s.parse().ok()) else {
                    return ExitCode::from(2);
                };
                match player.select_subtitle(i) {
                    Ok(()) => match persist(&player) {
                        Ok(()) => {
                            println!("subtitle {i} active");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    },
                    Err(e) => fail(e.to_string()),
                }
            }
            Some("off") => {
                player.disable_subtitles();
                match persist(&player) {
                    Ok(()) => {
                        println!("subtitles off");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                }
            }
            Some("list") | Some("subs") => {
                for t in player.subtitle_tracks() {
                    println!("{t}");
                }
                println!("active: {:?}", player.active_subtitle());
                ExitCode::SUCCESS
            }
            _ => ExitCode::from(2),
        },
        "keys" => match rest.get(1).map(String::as_str) {
            Some("list") | None => {
                for (k, a) in player.keybindings.iter() {
                    println!("{k:<12} -> {a}");
                }
                ExitCode::SUCCESS
            }
            Some("bind") => {
                let (Some(k), Some(a)) = (rest.get(2), rest.get(3)) else {
                    return ExitCode::from(2);
                };
                match player.keybindings.bind(k, a) {
                    Ok(()) => match persist(&player) {
                        Ok(()) => {
                            println!("bound {k} -> {a}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    },
                    Err(e) => fail(e.to_string()),
                }
            }
            Some("unbind") => {
                let Some(k) = rest.get(2) else {
                    return ExitCode::from(2);
                };
                match player.keybindings.unbind(k) {
                    Some(a) => match persist(&player) {
                        Ok(()) => {
                            println!("unbound {k} (was {a})");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    },
                    None => fail(format!("no binding for '{k}'")),
                }
            }
            _ => ExitCode::from(2),
        },
        "state" => {
            println!(
                "state={:?} volume={} speed={:.2} muted={} items={} cursor={} subtitle={:?}",
                player.state(),
                player.volume(),
                player.speed(),
                player.muted(),
                player.playlist.len(),
                player.playlist.cursor(),
                player.active_subtitle()
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", rest[0]);
            ExitCode::from(2)
        }
    };
    code
}
