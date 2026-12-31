use std::sync::Arc;
use std::{
    sync::mpsc::*,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows::{
    core::Result,
    Graphics::Imaging::*,
    Media::Control::*,
    Win32::System::WinRT::*,
    UI::Notifications::{Management::*, NotificationKinds},
};
type Manager = GlobalSystemMediaTransportControlsSessionManager;
type Session = GlobalSystemMediaTransportControlsSession;
#[derive(Default)]
pub struct Song {
    pub sampled: Option<std::time::Instant>,
    pub title: String,
    pub album: String,
    pub artist: String,
    pub playing: bool,
    pub pos: i64,
    pub stamp: i64,
    pub raw: i64,
    pub len: i64,
    pub art: Arc<Vec<u8>>,
    pub spotify: bool,
}
pub enum Command {
    Back,
    Play,
    Next,
    Seek(i64),
    Prefer(bool),
    Listen(bool),
}
pub enum Event {
    Music(Song),
    Alerts(Vec<(i64, String, String)>),
    Disabled,
}
pub fn start(mut prefer: bool, mut listen: bool) -> (Sender<Command>, Receiver<Event>) {
    let (tx, rx) = channel();
    let (send, events) = channel();
    std::thread::spawn(move || {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        let mut manager = None;
        let mut last_alert = None::<std::time::Instant>;
        let mut cache = (String::new(), Arc::new(vec![]));
        let mut retry = true;
        loop {
            if manager.is_none() {
                manager = Manager::RequestAsync().and_then(|a| a.get()).ok()
            }
            let session = manager.as_ref().and_then(|m| select(m, prefer).ok());
            let song = match session.as_ref() {
                Some(s) => match read(s, &mut cache) {
                    Ok(song) => song,
                    Err(_) if retry => {
                        retry = false;
                        std::thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                    Err(_) => Song::default(),
                },
                None => Song::default(),
            };
            retry = true;
            let idle = !song.playing;
            if send.send(Event::Music(song)).is_err() {
                break;
            }
            if listen && last_alert.is_none_or(|t| t.elapsed() >= Duration::from_millis(900)) {
                last_alert = Some(std::time::Instant::now());
                let _ = send.send(alerts().map(Event::Alerts).unwrap_or(Event::Disabled));
            }
            match rx.recv_timeout(Duration::from_millis(if idle && !listen {
                1800
            } else {
                600
            })) {
                Ok(Command::Prefer(p)) => prefer = p,
                Ok(Command::Listen(p)) => listen = p,
                Ok(c) => {
                    if let Some(s) = session {
                        let _ = match c {
                            Command::Back => s.TrySkipPreviousAsync(),
                            Command::Next => s.TrySkipNextAsync(),
                            Command::Seek(t) => s.TryChangePlaybackPositionAsync(t * 10000),
                            _ => s.TryTogglePlayPauseAsync(),
                        }
                        .and_then(|a| a.get());
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
                _ => {}
            }
        }
    });
    (tx, events)
}
fn spotify(s: &Session) -> bool {
    s.SourceAppUserModelId()
        .is_ok_and(|id| id.to_string().to_lowercase().contains("spotify"))
}
fn select(m: &Manager, prefer: bool) -> Result<Session> {
    if prefer {
        for s in m.GetSessions()? {
            if spotify(&s) {
                return Ok(s);
            }
        }
    }
    m.GetCurrentSession()
}
fn cover(p: &GlobalSystemMediaTransportControlsSessionMediaProperties) -> Result<Vec<u8>> {
    let stream = p.Thumbnail()?.OpenReadAsync()?.get()?;
    let d = BitmapDecoder::CreateAsync(&stream)?.get()?;
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(128)?;
    t.SetScaledHeight(128)?;
    Ok(d.GetPixelDataTransformedAsync(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Ignore,
        &t,
        ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage,
    )?
    .get()?
    .DetachPixelData()?
    .to_vec())
}
fn read(s: &Session, cache: &mut (String, Arc<Vec<u8>>)) -> Result<Song> {
    let p = s.TryGetMediaPropertiesAsync()?.get()?;
    let playing = s.GetPlaybackInfo()?.PlaybackStatus()?
        == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let title = p.Title()?.to_string();
    let artist = p.Artist()?.to_string();
    let key = format!("{artist}\n{title}");
    if cache.0 != key {
        *cache = (key, Arc::new(cover(&p).unwrap_or_default()));
    }
    let mut song = Song {
        title,
        album: p.AlbumTitle().map(|x| x.to_string()).unwrap_or_default(),
        artist,
        playing,
        spotify: spotify(s),
        art: cache.1.clone(),
        ..Song::default()
    };
    if let Ok(t) = s.GetTimelineProperties() {
        song.len = t.EndTime()?.Duration / 10000;
        song.pos = t.Position()?.Duration / 10000;
        song.raw = song.pos;
        if playing {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64
                + 11644473600000;
            song.stamp = t.LastUpdatedTime()?.UniversalTime / 10000;
            let delta = now - song.stamp;
            if (0..86400000).contains(&delta)
                && (song.len == 0 || song.raw + delta <= song.len + 1000)
            {
                song.pos += delta
            }
        }
    }
    song.sampled = Some(std::time::Instant::now());
    Ok(song)
}
fn alerts() -> Result<Vec<(i64, String, String)>> {
    let l = UserNotificationListener::Current()?;
    if l.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            -1,
        )));
    }
    let mut rows = vec![];
    for n in l.GetNotificationsAsync(NotificationKinds::Toast)?.get()? {
        let Ok(b) = n
            .Notification()
            .and_then(|x| x.Visual())
            .and_then(|x| x.Bindings())
            .and_then(|x| x.GetAt(0))
        else {
            continue;
        };
        let Ok(items) = b.GetTextElements() else {
            continue;
        };
        let text = items
            .into_iter()
            .filter_map(|x| x.Text().ok())
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("   ·   ");
        let app = n
            .AppInfo()
            .and_then(|x| x.DisplayInfo())
            .and_then(|x| x.DisplayName())
            .map(|x| x.to_string())
            .unwrap_or("Windows".into());
        if !text.is_empty() {
            rows.push((n.CreationTime()?.UniversalTime, app, text))
        }
    }
    rows.sort_by_key(|r| r.0);
    Ok(rows)
}
