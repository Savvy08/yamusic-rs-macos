// Системный плеер macOS: медиа-клавиши (MPRemoteCommandCenter) и карточка Now Playing (MPNowPlayingInfoCenter).

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSMutableDictionary, NSNumber, NSString};
use objc2_media_player::{
    MPChangePlaybackPositionCommandEvent, MPMediaItemPropertyAlbumTitle,
    MPMediaItemPropertyArtist, MPMediaItemPropertyPlaybackDuration, MPMediaItemPropertyTitle,
    MPNowPlayingInfoCenter, MPNowPlayingInfoPropertyElapsedPlaybackTime,
    MPNowPlayingInfoPropertyPlaybackRate, MPNowPlayingPlaybackState, MPRemoteCommand,
    MPRemoteCommandCenter, MPRemoteCommandEvent, MPRemoteCommandHandlerStatus,
};
use std::ptr::NonNull;
use std::sync::Arc;
use std::time::Duration;
use yamusic_core::player::{Player, Status};

pub enum Event {
    Play,
    Pause,
    PlayPause,
    Next,
    Prev,
    Seek(f32),
    #[allow(dead_code)]
    SeekBy(f32),
}

fn bind_cmd(
    cmd: &MPRemoteCommand,
    cb: impl Fn(NonNull<MPRemoteCommandEvent>) + 'static,
) {
    unsafe {
        cmd.setEnabled(true);
        let block = RcBlock::new(move |ev: NonNull<MPRemoteCommandEvent>| {
            cb(ev);
            MPRemoteCommandHandlerStatus::Success
        });
        let token = cmd.addTargetWithHandler(&block);
        // Токен подписки должен жить всё время работы приложения.
        std::mem::forget(token);
    }
}

pub fn spawn(player: Player, on_event: impl Fn(Event) + Send + Sync + 'static) {
    let on_event = Arc::new(on_event);
    unsafe {
        let center = MPRemoteCommandCenter::sharedCommandCenter();

        let cb = on_event.clone();
        bind_cmd(&center.playCommand(), move |_| cb(Event::Play));

        let cb = on_event.clone();
        bind_cmd(&center.pauseCommand(), move |_| cb(Event::Pause));

        let cb = on_event.clone();
        bind_cmd(&center.togglePlayPauseCommand(), move |_| cb(Event::PlayPause));

        let cb = on_event.clone();
        bind_cmd(&center.nextTrackCommand(), move |_| cb(Event::Next));

        let cb = on_event.clone();
        bind_cmd(&center.previousTrackCommand(), move |_| cb(Event::Prev));

        let cb = on_event.clone();
        bind_cmd(&center.changePlaybackPositionCommand(), move |ev| {
            let ev_ref = ev.as_ref();
            if let Some(pos_ev) = ev_ref.downcast_ref::<MPChangePlaybackPositionCommandEvent>() {
                cb(Event::Seek(pos_ev.positionTime() as f32));
            }
        });
    }

    let _ = std::thread::Builder::new().name("now-playing".into()).spawn(move || {
        let mut last_track: Option<String> = None;
        let mut last_playing: Option<bool> = None;
        let mut last_pos: f32 = -1.0;

        loop {
            std::thread::sleep(Duration::from_millis(250));
            let s = player.state();
            if s.status != Status::Ready || s.track.is_none() {
                if last_track.is_some() || last_playing.is_some() {
                    last_track = None;
                    last_playing = None;
                    last_pos = -1.0;
                    unsafe {
                        let info_center = MPNowPlayingInfoCenter::defaultCenter();
                        info_center.setPlaybackState(MPNowPlayingPlaybackState::Stopped);
                        info_center.setNowPlayingInfo(None);
                    }
                }
                continue;
            }
            let Some(ref t) = s.track else { continue };

            let track_changed = last_track.as_deref() != Some(&t.id);
            let jumped = (s.position - last_pos).abs() > 1.5;
            if track_changed || last_playing != Some(s.playing) || jumped {
                unsafe {
                    let info_center = MPNowPlayingInfoCenter::defaultCenter();
                    let dict: Retained<NSMutableDictionary<NSString, AnyObject>> =
                        NSMutableDictionary::new();

                    let title = NSString::from_str(&t.title);
                    dict.insert(MPMediaItemPropertyTitle, &*title);

                    let artist = NSString::from_str(&t.artists);
                    dict.insert(MPMediaItemPropertyArtist, &*artist);

                    if !t.album_title.is_empty() {
                        let album = NSString::from_str(&t.album_title);
                        dict.insert(MPMediaItemPropertyAlbumTitle, &*album);
                    }

                    if s.duration > 0.0 {
                        let dur = NSNumber::new_f64(s.duration as f64);
                        dict.insert(MPMediaItemPropertyPlaybackDuration, &*dur);
                    }

                    let elapsed = NSNumber::new_f64(s.position.max(0.0) as f64);
                    dict.insert(MPNowPlayingInfoPropertyElapsedPlaybackTime, &*elapsed);

                    let rate = NSNumber::new_f64(if s.playing { 1.0 } else { 0.0 });
                    dict.insert(MPNowPlayingInfoPropertyPlaybackRate, &*rate);

                    info_center.setNowPlayingInfo(Some(&*dict));
                    info_center.setPlaybackState(if s.playing {
                        MPNowPlayingPlaybackState::Playing
                    } else {
                        MPNowPlayingPlaybackState::Paused
                    });
                }
                last_track = Some(t.id.clone());
                last_playing = Some(s.playing);
                last_pos = s.position;
            } else if s.playing {
                last_pos += 0.25;
            }
        }
    });
}
