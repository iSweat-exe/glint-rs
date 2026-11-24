//! Bluetooth Devices widget: paired devices, whether each is connected, and
//! its battery level.
//!
//! Everything is read locally through official Windows APIs; nothing leaves
//! the PC.
//! - Paired devices are the association endpoints Windows keeps for classic
//!   Bluetooth and Bluetooth LE (the list Settings > Bluetooth shows).
//! - The battery level is the one Settings shows too: Windows stores it on
//!   the device's PnP nodes as `DEVPKEY_Bluetooth_Battery`. It covers most
//!   headsets (hands-free profile) and many keyboards and mice.
//! - For a connected LE device Windows has no level for, the standard GATT
//!   Battery service (0x180F, Battery Level 0x2A19) is read instead.
//!
//! The endpoints and PnP nodes of one physical device share a container id:
//! that is how they are matched, and how a dual-mode device (classic + LE)
//! shows once.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCharacteristicUuids, GattCommunicationStatus, GattServiceUuids,
};
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Foundation::IReference;
use windows::Storage::Streams::DataReader;
use windows::core::{GUID, HSTRING, Interface, RuntimeType};
use windows_collections::IIterable;
use windows_future::{AsyncStatus, IAsyncOperation};

/// `DEVPKEY_Bluetooth_Battery`: 0..100, set by Windows' Bluetooth stack.
const BATTERY_KEY: &str = "{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";
const CONTAINER_KEY: &str = "System.Devices.ContainerId";
const AEP_CONTAINER: &str = "System.Devices.Aep.ContainerId";
const AEP_CONNECTED: &str = "System.Devices.Aep.IsConnected";
const COD_MAJOR: &str = "System.Devices.Aep.Bluetooth.Cod.Major";
const COD_MINOR: &str = "System.Devices.Aep.Bluetooth.Cod.Minor";
const LE_APPEARANCE: &str = "System.Devices.Aep.Bluetooth.Le.Appearance";

/// One enumeration should take milliseconds; a stuck driver must not hold
/// the widget (or a blocking-pool thread) forever.
const QUERY_TIMEOUT: Duration = Duration::from_secs(5);
/// A GATT read talks to the device over the air.
const GATT_TIMEOUT: Duration = Duration::from_secs(4);
/// Battery levels move slowly; asking a mouse every minute is pointless and
/// costs it a little battery each time.
const GATT_KEEP: Duration = Duration::from_secs(10 * 60);

/// Generic categories only, drawn with neutral icons (no brand marks).
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Headphones,
    Speaker,
    Mouse,
    Keyboard,
    Gamepad,
    Phone,
    Computer,
    Watch,
    Other,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct BtDevice {
    /// Stable per device (its container id), for React keys.
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub connected: bool,
    /// 0..100; `None` when the device does not report one, or is not
    /// connected (the last value Windows kept would be stale).
    pub battery: Option<u8>,
}

#[derive(Serialize, Default)]
pub struct BtState {
    /// `None`: no Bluetooth adapter. `Some(false)`: Bluetooth is off.
    pub radio: Option<bool>,
    /// Connected devices first, then by name.
    pub devices: Vec<BtDevice>,
}

// ---------------------------------------------------------------- categories

/// Class of Device, as Windows splits it: the 5-bit major class and the 6-bit
/// minor field (Bluetooth Assigned Numbers, "Baseband").
pub fn kind_from_cod(major: u32, minor: u32) -> Kind {
    match major {
        1 => Kind::Computer,
        2 => Kind::Phone,
        // Audio/Video: headset, hands-free, headphones vs loudspeaker,
        // portable audio, car audio, hi-fi.
        4 => match minor {
            1 | 2 | 6 => Kind::Headphones,
            5 | 7 | 8 | 10 => Kind::Speaker,
            _ => Kind::Other,
        },
        // Peripheral: bits 4-5 say keyboard / pointing device / combo, the low
        // four bits refine it (1 joystick, 2 gamepad).
        5 => match (minor & 0x30, minor & 0x0F) {
            (_, 1 | 2) => Kind::Gamepad,
            (0x20, _) => Kind::Mouse,
            (0x10 | 0x30, _) => Kind::Keyboard,
            _ => Kind::Other,
        },
        // Wearable: wristwatch.
        7 if minor == 1 => Kind::Watch,
        _ => Kind::Other,
    }
}

/// Bluetooth LE GAP Appearance: category in the top 10 bits, sub-category in
/// the low 6 (Bluetooth Assigned Numbers, "Appearance Values").
pub fn kind_from_appearance(appearance: u32) -> Kind {
    let (category, sub) = (appearance >> 6, appearance & 0x3F);
    match category {
        1 => Kind::Phone,
        2 => Kind::Computer,
        3 => Kind::Watch,
        // Human Interface Device.
        0x0F => match sub {
            1 => Kind::Keyboard,
            2 => Kind::Mouse,
            3 | 4 => Kind::Gamepad,
            _ => Kind::Other,
        },
        0x21 => Kind::Speaker,    // Audio Sink
        0x25 => Kind::Headphones, // Wearable Audio Device
        _ => Kind::Other,
    }
}

// ---------------------------------------------------------------- merging

/// One association endpoint (a paired device as one protocol sees it).
#[derive(Debug, Clone)]
pub struct Endpoint {
    pub id: String,
    pub container: Option<GUID>,
    pub name: String,
    pub kind: Kind,
    pub connected: bool,
    pub le: bool,
}

/// A physical device, plus the LE endpoint to ask over GATT if needed.
struct Group {
    device: BtDevice,
    le_id: Option<String>,
}

fn guid_text(g: &GUID) -> String {
    format!("{g:?}").to_lowercase()
}

/// Folds endpoints into devices (one per container) and attaches the battery
/// levels Windows reported per container. Pure, so it can be unit-tested.
fn merge(endpoints: Vec<Endpoint>, batteries: &HashMap<GUID, u8>) -> Vec<Group> {
    let mut groups: Vec<(String, Group)> = Vec::new();
    for e in endpoints {
        let key = e
            .container
            .as_ref()
            .map(guid_text)
            .unwrap_or_else(|| e.id.clone());
        let battery = e.container.and_then(|c| batteries.get(&c).copied());
        let le_id = e.le.then(|| e.id.clone());
        if let Some((_, g)) = groups.iter_mut().find(|(k, _)| *k == key) {
            let d = &mut g.device;
            d.connected |= e.connected;
            if d.kind == Kind::Other {
                d.kind = e.kind;
            }
            if d.name.is_empty() {
                d.name = e.name;
            }
            d.battery = d.battery.or(battery);
            if g.le_id.is_none() {
                g.le_id = le_id;
            }
        } else {
            let device = BtDevice {
                id: key.clone(),
                name: e.name,
                kind: e.kind,
                connected: e.connected,
                battery,
            };
            groups.push((key, Group { device, le_id }));
        }
    }
    let mut out: Vec<Group> = groups.into_iter().map(|(_, g)| g).collect();
    for g in &mut out {
        if !g.device.connected {
            g.device.battery = None;
        }
        if g.device.name.trim().is_empty() {
            g.device.name = "Bluetooth device".into();
        }
    }
    out.sort_by(|a, b| {
        b.device.connected.cmp(&a.device.connected).then_with(|| {
            a.device
                .name
                .to_lowercase()
                .cmp(&b.device.name.to_lowercase())
        })
    });
    out
}

/// Several PnP nodes of a device can carry a level: keep the lowest, the one
/// worth a warning. Values above 100 are garbage some firmware sends.
fn keep_battery(map: &mut HashMap<GUID, u8>, container: GUID, level: u8) {
    if level > 100 {
        return;
    }
    map.entry(container)
        .and_modify(|v| *v = (*v).min(level))
        .or_insert(level);
}

// ---------------------------------------------------------------- WinRT

/// Waits for a WinRT operation, giving up (and cancelling it) after `timeout`.
fn wait<T: RuntimeType + 'static>(
    op: windows::core::Result<IAsyncOperation<T>>,
    timeout: Duration,
) -> Option<T> {
    let op = op.ok()?;
    let deadline = Instant::now() + timeout;
    loop {
        match op.Status().ok()? {
            AsyncStatus::Completed => return op.GetResults().ok(),
            AsyncStatus::Started => {}
            _ => return None,
        }
        if Instant::now() >= deadline {
            let _ = op.Cancel();
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn find_all(aqs: &HSTRING, props: &[&str], kind: DeviceInformationKind) -> Vec<DeviceInformation> {
    let props: IIterable<HSTRING> = props
        .iter()
        .map(|p| HSTRING::from(*p))
        .collect::<Vec<_>>()
        .into();
    let op =
        DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(aqs, &props, kind);
    wait(op, QUERY_TIMEOUT)
        .map(|list| list.into_iter().collect())
        .unwrap_or_default()
}

fn prop<T: RuntimeType + 'static>(info: &DeviceInformation, key: &str) -> Option<T> {
    let value = info.Properties().ok()?.Lookup(&HSTRING::from(key)).ok()?;
    value.cast::<IReference<T>>().ok()?.Value().ok()
}

/// Integer properties are typed per key (UInt8, UInt16...); accept any width.
fn prop_num(info: &DeviceInformation, key: &str) -> Option<u32> {
    prop::<u8>(info, key)
        .map(u32::from)
        .or_else(|| prop::<u16>(info, key).map(u32::from))
        .or_else(|| prop::<u32>(info, key))
        .or_else(|| prop::<i32>(info, key).and_then(|v| u32::try_from(v).ok()))
}

fn endpoints(selector: windows::core::Result<HSTRING>, le: bool) -> Vec<Endpoint> {
    let Ok(aqs) = selector else { return vec![] };
    let props = [
        AEP_CONTAINER,
        AEP_CONNECTED,
        COD_MAJOR,
        COD_MINOR,
        LE_APPEARANCE,
    ];
    find_all(&aqs, &props, DeviceInformationKind::AssociationEndpoint)
        .into_iter()
        .filter_map(|info| {
            let kind = if le {
                prop_num(&info, LE_APPEARANCE).map(kind_from_appearance)
            } else {
                prop_num(&info, COD_MAJOR)
                    .map(|major| kind_from_cod(major, prop_num(&info, COD_MINOR).unwrap_or(0)))
            };
            Some(Endpoint {
                id: info.Id().ok()?.to_string(),
                container: prop::<GUID>(&info, AEP_CONTAINER),
                name: info.Name().map(|n| n.to_string()).unwrap_or_default(),
                kind: kind.unwrap_or(Kind::Other),
                connected: prop::<bool>(&info, AEP_CONNECTED).unwrap_or(false),
                le,
            })
        })
        .collect()
}

/// Bluetooth PnP nodes: BTHENUM (classic profiles), BTHLE / BTHLEDEVICE (LE)
/// and BTHHFENUM (hands-free) all start with "BTH". AQS can't filter on the
/// battery key itself (Windows rejects a raw property key there), but it
/// returns it fine as an extra property.
const BT_NODES: &str = r#"System.Devices.DeviceInstanceId:~<"BTH""#;

/// Battery levels Windows keeps on PnP nodes, per device container.
fn pnp_batteries() -> HashMap<GUID, u8> {
    let mut map = HashMap::new();
    for info in find_all(
        &HSTRING::from(BT_NODES),
        &[BATTERY_KEY, CONTAINER_KEY],
        DeviceInformationKind::Device,
    ) {
        if let (Some(level), Some(container)) = (
            prop::<u8>(&info, BATTERY_KEY),
            prop::<GUID>(&info, CONTAINER_KEY),
        ) {
            keep_battery(&mut map, container, level);
        }
    }
    map
}

/// Battery Level characteristic of the GATT Battery service, or `None`
/// (no such service, the device refused, or it did not answer in time).
fn gatt_battery(endpoint_id: &str) -> Option<u8> {
    let device = wait(
        BluetoothLEDevice::FromIdAsync(&HSTRING::from(endpoint_id)),
        GATT_TIMEOUT,
    )?;
    let level = (|| {
        // Service and characteristic lists from Windows' cache; only the value
        // itself is read from the device.
        let services = wait(
            device.GetGattServicesForUuidWithCacheModeAsync(
                GattServiceUuids::Battery().ok()?,
                BluetoothCacheMode::Cached,
            ),
            GATT_TIMEOUT,
        )?;
        if services.Status().ok()? != GattCommunicationStatus::Success {
            return None;
        }
        let service = services.Services().ok()?.into_iter().next()?;
        let level = (|| {
            let chars = wait(
                service.GetCharacteristicsForUuidWithCacheModeAsync(
                    GattCharacteristicUuids::BatteryLevel().ok()?,
                    BluetoothCacheMode::Cached,
                ),
                GATT_TIMEOUT,
            )?;
            if chars.Status().ok()? != GattCommunicationStatus::Success {
                return None;
            }
            let ch = chars.Characteristics().ok()?.into_iter().next()?;
            let read = wait(
                ch.ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached),
                GATT_TIMEOUT,
            )?;
            if read.Status().ok()? != GattCommunicationStatus::Success {
                return None;
            }
            let reader = DataReader::FromBuffer(&read.Value().ok()?).ok()?;
            reader.ReadByte().ok()
        })();
        // Release the service so other apps (and the HID driver) keep access.
        let _ = service.Close();
        level
    })();
    let _ = device.Close();
    level.filter(|v| *v <= 100)
}

/// Last GATT reading per endpoint, with when it was taken.
type GattCache = HashMap<String, (Instant, Option<u8>)>;
static GATT_CACHE: Mutex<Option<GattCache>> = Mutex::new(None);

fn gatt_battery_cached(endpoint_id: &str) -> Option<u8> {
    if let Some((at, v)) = GATT_CACHE
        .lock()
        .get_or_insert_with(HashMap::new)
        .get(endpoint_id)
        && at.elapsed() < GATT_KEEP
    {
        return *v;
    }
    let v = gatt_battery(endpoint_id);
    GATT_CACHE
        .lock()
        .get_or_insert_with(HashMap::new)
        .insert(endpoint_id.to_string(), (Instant::now(), v));
    v
}

/// One scan at a time: two widgets refreshing together share the radio.
static SCAN: Mutex<()> = Mutex::new(());

pub fn read() -> BtState {
    let _one = SCAN.lock();
    let radio = crate::radios::read().bluetooth;
    let mut all = endpoints(
        BluetoothDevice::GetDeviceSelectorFromPairingState(true),
        false,
    );
    all.extend(endpoints(
        BluetoothLEDevice::GetDeviceSelectorFromPairingState(true),
        true,
    ));
    let mut groups = merge(all, &pnp_batteries());
    if radio != Some(false) {
        for g in groups
            .iter_mut()
            .filter(|g| g.device.connected && g.device.battery.is_none())
        {
            if let Some(id) = &g.le_id {
                g.device.battery = gatt_battery_cached(id);
            }
        }
    }
    BtState {
        radio,
        devices: groups.into_iter().map(|g| g.device).collect(),
    }
}

#[tauri::command]
pub async fn bluetooth_devices() -> BtState {
    tauri::async_runtime::spawn_blocking(read)
        .await
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: GUID = GUID::from_u128(0x1111_1111_0000_0000_0000_0000_0000_0001);
    const B: GUID = GUID::from_u128(0x2222_2222_0000_0000_0000_0000_0000_0002);

    fn ep(
        id: &str,
        container: Option<GUID>,
        name: &str,
        kind: Kind,
        connected: bool,
        le: bool,
    ) -> Endpoint {
        Endpoint {
            id: id.into(),
            container,
            name: name.into(),
            kind,
            connected,
            le,
        }
    }

    #[test]
    fn class_of_device() {
        assert_eq!(kind_from_cod(4, 1), Kind::Headphones);
        assert_eq!(kind_from_cod(4, 6), Kind::Headphones);
        assert_eq!(kind_from_cod(4, 5), Kind::Speaker);
        assert_eq!(kind_from_cod(5, 0x20), Kind::Mouse);
        assert_eq!(kind_from_cod(5, 0x10), Kind::Keyboard);
        assert_eq!(kind_from_cod(5, 0x30), Kind::Keyboard);
        assert_eq!(kind_from_cod(5, 0x02), Kind::Gamepad);
        assert_eq!(kind_from_cod(2, 3), Kind::Phone);
        assert_eq!(kind_from_cod(7, 1), Kind::Watch);
        assert_eq!(kind_from_cod(9, 0), Kind::Other);
    }

    #[test]
    fn le_appearance() {
        assert_eq!(kind_from_appearance(0x03C1), Kind::Keyboard);
        assert_eq!(kind_from_appearance(0x03C2), Kind::Mouse);
        assert_eq!(kind_from_appearance(0x03C4), Kind::Gamepad);
        assert_eq!(kind_from_appearance(0x0941), Kind::Headphones);
        assert_eq!(kind_from_appearance(0x0841), Kind::Speaker);
        assert_eq!(kind_from_appearance(0x00C0), Kind::Watch);
        assert_eq!(kind_from_appearance(0), Kind::Other);
    }

    #[test]
    fn merges_dual_mode_devices_and_attaches_battery() {
        let batteries = HashMap::from([(A, 70u8)]);
        let out = merge(
            vec![
                ep(
                    "classic-a",
                    Some(A),
                    "Headset",
                    Kind::Headphones,
                    true,
                    false,
                ),
                ep("le-a", Some(A), "", Kind::Other, false, true),
                ep("le-b", Some(B), "Mouse", Kind::Mouse, true, true),
            ],
            &batteries,
        );
        assert_eq!(out.len(), 2);
        assert_eq!(
            out[0].device,
            BtDevice {
                id: guid_text(&A),
                name: "Headset".into(),
                kind: Kind::Headphones,
                connected: true,
                battery: Some(70)
            }
        );
        assert_eq!(out[0].le_id.as_deref(), Some("le-a"));
        assert_eq!(out[1].device.battery, None);
        assert_eq!(out[1].le_id.as_deref(), Some("le-b"));
    }

    #[test]
    fn hides_stale_levels_and_sorts_connected_first() {
        let batteries = HashMap::from([(A, 40u8), (B, 90u8)]);
        let out = merge(
            vec![
                ep("a", Some(A), "Alpha", Kind::Mouse, false, false),
                ep("b", Some(B), "Zulu", Kind::Keyboard, true, false),
                ep("c", None, " ", Kind::Other, false, false),
            ],
            &batteries,
        );
        let names: Vec<_> = out.iter().map(|g| g.device.name.as_str()).collect();
        assert_eq!(names, ["Zulu", "Alpha", "Bluetooth device"]);
        assert_eq!(out[0].device.battery, Some(90));
        assert_eq!(
            out[1].device.battery, None,
            "disconnected: last level is stale"
        );
        assert_eq!(
            out[2].device.id, "c",
            "no container: falls back to the endpoint id"
        );
    }

    #[test]
    fn keeps_lowest_valid_level() {
        let mut m = HashMap::new();
        keep_battery(&mut m, A, 80);
        keep_battery(&mut m, A, 60);
        keep_battery(&mut m, A, 255);
        assert_eq!(m[&A], 60);
    }

    /// Reads this PC's devices: `cargo test --lib bluetooth::tests::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let state = read();
        println!("radio: {:?}", state.radio);
        for d in &state.devices {
            println!("{d:?}");
        }
        // `find_all` hides errors: make sure Windows accepts the node query.
        let props: IIterable<HSTRING> =
            vec![HSTRING::from(BATTERY_KEY), HSTRING::from(CONTAINER_KEY)].into();
        let nodes = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
            &HSTRING::from(BT_NODES),
            &props,
            DeviceInformationKind::Device,
        )
        .and_then(|op| op.get())
        .expect("Bluetooth node query rejected");
        println!("Bluetooth PnP nodes: {}", nodes.Size().unwrap_or(0));
        let aep: IIterable<HSTRING> = vec![
            HSTRING::from(AEP_CONTAINER),
            HSTRING::from(AEP_CONNECTED),
            HSTRING::from(COD_MAJOR),
            HSTRING::from(COD_MINOR),
            HSTRING::from(LE_APPEARANCE),
        ]
        .into();
        for (what, selector) in [
            (
                "classic",
                BluetoothDevice::GetDeviceSelectorFromPairingState(true),
            ),
            (
                "LE",
                BluetoothLEDevice::GetDeviceSelectorFromPairingState(true),
            ),
        ] {
            let list = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
                &selector.unwrap(),
                &aep,
                DeviceInformationKind::AssociationEndpoint,
            )
            .and_then(|op| op.get())
            .unwrap_or_else(|e| panic!("{what} endpoint query rejected: {e}"));
            println!("paired {what} endpoints: {}", list.Size().unwrap_or(0));
        }
        println!("nodes with a battery level: {}", pnp_batteries().len());
    }
}
