// The endpoint meter exposes a scalar peak only. No sample buffers are opened.
use std::{
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::{channel, RecvTimeoutError, Sender},
        Arc,
    },
    time::{Duration, Instant},
};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioMeterInformation, *},
    System::Com::*,
};

unsafe fn endpoint() -> windows::core::Result<IAudioMeterInformation> {
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    devices
        .GetDefaultAudioEndpoint(eRender, eMultimedia)?
        .Activate(CLSCTX_ALL, None)
}
pub struct Meter {
    active: bool,
    control: Sender<bool>,
    level: Arc<AtomicU32>,
    last: Instant,
    pub phase: f32,
    pub envelope: f32,
}
impl Meter {
    pub fn new() -> Self {
        let (control, rx) = channel::<bool>();
        let level = Arc::new(AtomicU32::new(0.35f32.to_bits()));
        let out = level.clone();
        std::thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            while let Ok(run) = rx.recv() {
                if !run {
                    continue;
                }
                let mut device = endpoint().ok();
                let mut checked = Instant::now();
                loop {
                    if checked.elapsed() >= Duration::from_secs(8) {
                        device = endpoint().ok();
                        checked = Instant::now();
                    }
                    let peak = device
                        .as_ref()
                        .and_then(|d| d.GetPeakValue().ok())
                        .unwrap_or(0.35);
                    out.store(peak.clamp(0., 1.).to_bits(), Ordering::Relaxed);
                    match rx.recv_timeout(Duration::from_millis(24)) {
                        Err(RecvTimeoutError::Disconnected) => return,
                        Ok(false) => break,
                        _ => {}
                    }
                }
            }
            CoUninitialize()
        });
        Self {
            active: false,
            control,
            level,
            last: Instant::now(),
            phase: 0.,
            envelope: 0.,
        }
    }
    pub fn toggle(&mut self, active: bool) -> bool {
        if active == self.active {
            return false;
        }
        self.active = active;
        self.last = Instant::now();
        let _ = self.control.send(active);
        true
    }
    pub fn step(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.08);
        self.last = Instant::now();
        let target = f32::from_bits(self.level.load(Ordering::Relaxed)).sqrt();
        let tau = if target > self.envelope { 0.065 } else { 0.32 };
        self.envelope += (target - self.envelope) * (1. - (-dt / tau).exp());
        self.phase =
            (self.phase + dt * (2.5 + 2.6 * self.envelope)) % (std::f32::consts::TAU * 10.);
    }
}
