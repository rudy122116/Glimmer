use crate::skin::Metrics;
use std::{collections::HashMap, sync::mpsc::*, time::Duration};
use windows::{
    core::{BSTR, PCWSTR, VARIANT},
    Win32::System::{Com::*, Wmi::*},
};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::{SystemInformation::*, Threading::GetSystemTimes},
};
unsafe fn cpu() -> Option<(u64, u64)> {
    let mut t = [std::mem::zeroed::<FILETIME>(); 3];
    if GetSystemTimes(&mut t[0], &mut t[1], &mut t[2]) == 0 {
        return None;
    }
    let [i, k, u] = t.map(|x| ((x.dwHighDateTime as u64) << 32) | x.dwLowDateTime as u64);
    Some((i, k + u))
}
unsafe fn connect(name: &str) -> Option<IWbemServices> {
    let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
    let b = BSTR::new();
    let s = l
        .ConnectServer(&BSTR::from(name), &b, &b, &b, 0, &b, None)
        .ok()?;
    CoSetProxyBlanket(
        &s,
        10,
        0,
        None,
        RPC_C_AUTHN_LEVEL_CALL,
        RPC_C_IMP_LEVEL_IMPERSONATE,
        None,
        EOAC_NONE,
    )
    .ok()?;
    Some(s)
}
unsafe fn rows(conn: &Option<IWbemServices>, query: &str, mut f: impl FnMut(&IWbemClassObject)) {
    let Some(s) = conn else { return };
    let Ok(q) = s.ExecQuery(
        &BSTR::from("WQL"),
        &BSTR::from(query),
        WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
        None,
    ) else {
        return;
    };
    loop {
        let mut buf = [None];
        let mut n = 0;
        if q.Next(750, &mut buf, &mut n).is_err() || n == 0 {
            break;
        }
        if let Some(row) = &buf[0] {
            f(row)
        }
    }
}
unsafe fn val(row: &IWbemClassObject, name: &str) -> VARIANT {
    let s: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut v = VARIANT::default();
    let _ = row.Get(PCWSTR(s.as_ptr()), 0, &mut v, None, None);
    v
}
pub fn start() -> (Sender<bool>, Receiver<Metrics>) {
    let (tx, rx) = channel::<bool>();
    let (send, events) = channel();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        while let Ok(active) = rx.recv() {
            if !active {
                continue;
            }
            let mut prev = cpu();
            let sys = connect(r"ROOT\CIMV2");
            let lhm = connect(r"ROOT\LibreHardwareMonitor");
            loop {
                let mut m = Metrics::default();
                let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
                mem.dwLength = std::mem::size_of_val(&mem) as u32;
                if GlobalMemoryStatusEx(&mut mem) != 0 {
                    m.ram = Some(mem.dwMemoryLoad);
                    m.total = mem.ullTotalPhys;
                    m.used = m.total - mem.ullAvailPhys;
                }
                let mut engines = HashMap::<String, u32>::new();
                rows(&sys,"SELECT Name,UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine",|r|{
let name=val(r,"Name").to_string();let Some((_,engine))=name.split_once("_luid_")else{return};
if let Ok(load)=u32::try_from(&val(r,"UtilizationPercentage")){*engines.entry(engine.to_string()).or_default()+=load.min(100);}
});
                m.gpu = engines.values().max().map(|x| (*x).min(100));
                rows(
                    &lhm,
                    "SELECT Identifier,Value FROM Sensor WHERE SensorType='Temperature'",
                    |r| {
                        let id = val(r, "Identifier").to_string().to_lowercase();
                        let Ok(temp) = f64::try_from(&val(r, "Value")) else {
                            return;
                        };
                        if !(1.0..=140.0).contains(&temp) {
                            return;
                        }
                        let slot = if id.contains("cpu") {
                            &mut m.ct
                        } else if id.contains("gpu") {
                            &mut m.gt
                        } else {
                            return;
                        };
                        *slot = Some(slot.unwrap_or(0).max(temp.round() as u32));
                    },
                );
                let now = cpu();
                if let (Some((i, t)), Some((a, b))) = (prev, now) {
                    if b > t {
                        m.cpu = Some((100 - (a.saturating_sub(i) * 100 / (b - t)).min(100)) as u32)
                    }
                }
                prev = now;
                if send.send(m).is_err() {
                    return;
                }
                match rx.recv_timeout(Duration::from_secs(2)) {
                    Ok(false) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                    _ => {}
                }
            }
        }
    });
    (tx, events)
}
