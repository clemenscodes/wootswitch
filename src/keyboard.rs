use std::fmt;
use std::ops::Deref;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use hidapi::{HidApi, HidDevice};
use serde::Serialize;

const WOOTING_VID: u16 = 0x31E3;
const CFG_USAGE_PAGE: u16 = 0x1337;
const CFG_V3_USAGE_PAGE: u16 = 0xFF55;

/// All responses share a 5-byte header: `[report_id][protocol_byte][0xDA][cmd_echo][status]`
const DATA_OFFSET: usize = 5;

/// `GetCurrentKeyboardProfileIndex` (cmd 11) response offsets into the data payload.
/// Standard: `data[0]` = runtime-active profile.
/// ARM: `data[0]` = flash-stored default (never changes via software);
///      `data[2]` = runtime-active profile (updated by `ActivateProfile`).
const STANDARD_RUNTIME_PROFILE_OFFSET: usize = 0;
const ARM_RUNTIME_PROFILE_OFFSET: usize = 2;

/// `GetProfileMetadata` (cmd 55) response layout after `DATA_OFFSET`:
///   `data[0]` = payload_length (`METADATA_ABSENT_PAYLOAD_LENGTH` = no profile at this slot)
///   `data[1]` = 0x00 padding
///   `data[2..]` = protobuf bytes (field 1, wire type 2 = length-delimited string)
const METADATA_PROTOBUF_START: usize = 2;
/// Payload length value returned by the firmware when no profile exists at the requested slot.
const METADATA_ABSENT_PAYLOAD_LENGTH: u8 = 0;

/// Within the protobuf bytes: `[tag][length][utf8 bytes]`
const PROTOBUF_FIELD_TAG: usize = 0;
const PROTOBUF_FIELD_LENGTH: usize = 1;
const PROTOBUF_FIELD_DATA: usize = 2;

/// Protobuf field-1 wire-type-2 tag: identifies the profile name string field.
const METADATA_NAME_TAG: u8 = 0x0a;

/// Protocol identifier bytes: second byte in every command packet, identifying the wire variant.
const STANDARD_PROTOCOL_BYTE: u8 = 0xD0;
const ARM_PROTOCOL_BYTE: u8 = 0xD1;

/// Third byte in every command packet — fixed framing marker for the Wooting command channel.
const WOOTING_COMMAND_MAGIC: u8 = 0xDA;

/// HID report IDs: 0 for standard (no explicit report ID), 1 for ARM.
const STANDARD_REPORT_ID: u8 = 0;
const ARM_REPORT_ID: u8 = 1;

/// Full response buffer sizes including the report ID byte.
const STANDARD_RESPONSE_SIZE: usize = 256;
/// ARM response: 1 report ID byte + 32 data bytes.
const ARM_RESPONSE_SIZE: usize = 33;

/// Size of a HID feature report command packet, in bytes.
const COMMAND_PACKET_SIZE: usize = 8;

/// Byte offset of the command ID within a `CommandPacket`.
const COMMAND_ID_OFFSET: usize = 3;

/// Byte positions within a `CommandPacket` for the profile slot argument.
/// ARM firmware reads the slot from byte 4; standard firmware from byte 7.
const PROFILE_SLOT_BYTE_ARM: usize = 4;
const PROFILE_SLOT_BYTE_STANDARD: usize = 7;

const MAX_PROFILES: u8 = 8;
const MIN_VALID_PROFILE_COUNT: u8 = 1;

const HID_READ_TIMEOUT_MS: i32 = 1000;
const HID_RESPONSE_RETRIES: usize = 8;
const HID_DRAIN_QUIET_MS: i32 = 10;

/// How long a switch waits for the keyboard to report the new profile as active.
const ACTIVATION_TIMEOUT: Duration = Duration::from_secs(3);
const ACTIVATION_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// An 8-byte HID feature report packet sent to the keyboard to issue a command.
///
/// The fixed size matches the keyboard's HID descriptor: the host must always
/// send exactly 8 bytes via `send_feature_report`, even when the trailing
/// argument bytes are unused (zero).
struct CommandPacket {
    bytes: [u8; COMMAND_PACKET_SIZE],
}

impl CommandPacket {
    fn new(report_id: u8, protocol_byte: u8, command: Command) -> Self {
        let bytes = [
            report_id,
            protocol_byte,
            WOOTING_COMMAND_MAGIC,
            u8::from(command),
            0,
            0,
            0,
            0,
        ];
        Self { bytes }
    }

    fn command_id(&self) -> u8 {
        self.bytes[COMMAND_ID_OFFSET]
    }

    fn set_profile_slot(&mut self, offset: usize, slot: u8) {
        self.bytes[offset] = slot;
    }
}

impl Deref for CommandPacket {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

/// Wire-protocol variant — encapsulates every per-device HID difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    /// Older/standard devices (usage_page 0x1337)
    Standard,
    /// ARM-based devices: 60HE+, Two HE ARM, … (usage_page 0xFF55)
    Arm,
}

impl TryFrom<u16> for Protocol {
    type Error = ();

    fn try_from(usage_page: u16) -> std::result::Result<Self, ()> {
        match usage_page {
            CFG_USAGE_PAGE => Ok(Self::Standard),
            CFG_V3_USAGE_PAGE => Ok(Self::Arm),
            _ => Err(()),
        }
    }
}

impl Protocol {
    fn report_id(self) -> u8 {
        match self {
            Self::Standard => STANDARD_REPORT_ID,
            Self::Arm => ARM_REPORT_ID,
        }
    }

    fn protocol_byte(self) -> u8 {
        match self {
            Self::Standard => STANDARD_PROTOCOL_BYTE,
            Self::Arm => ARM_PROTOCOL_BYTE,
        }
    }

    fn response_size(self) -> usize {
        match self {
            Self::Standard => STANDARD_RESPONSE_SIZE,
            Self::Arm => ARM_RESPONSE_SIZE,
        }
    }

    fn build_packet(self, command: Command) -> CommandPacket {
        CommandPacket::new(self.report_id(), self.protocol_byte(), command)
    }

    /// ARM firmware reads the profile slot from byte 4; standard from byte 7.
    fn build_packet_for_profile(self, command: Command, index: ProfileIndex) -> CommandPacket {
        let mut packet = self.build_packet(command);
        match self {
            Self::Standard => packet.set_profile_slot(PROFILE_SLOT_BYTE_STANDARD, index.slot),
            Self::Arm => packet.set_profile_slot(PROFILE_SLOT_BYTE_ARM, index.slot),
        }
        packet
    }
}

/// HID feature-report command IDs.
///
/// All 60 IDs (0–59) are present and sequential; no explicit discriminants needed.
/// Variants prefixed `Removed` existed in older firmware and are now no-ops or absent,
/// but their IDs are still reserved in the wire protocol.
///
/// Full reference: <https://gist.github.com/BigBrainAFK/0ba454a1efb43f7cb6301cda8838f432>
#[repr(u8)]
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // complete protocol surface; not every command is used by this binary
pub enum Command {
    Ping,
    GetVersion,
    ResetToBootloader,
    GetSerial,
    GetRgbProfileCount,
    RemovedGetCurrentRgbProfileIndex,
    RemovedGetRgbMainProfile,
    ReloadProfile0,
    SaveRgbProfile,
    GetDigitalProfilesCount,
    GetAnalogProfilesCount,
    GetCurrentKeyboardProfileIndex,
    GetDigitalProfile,
    GetAnalogProfileMainPart,
    GetAnalogProfileCurveChangeMapPart1,
    GetAnalogProfileCurveChangeMapPart2,
    GetNumberOfKeys,
    GetMainMappingProfile,
    GetFunctionMappingProfile,
    GetDeviceConfig,
    GetAnalogValues,
    KeysOff,
    KeysOn,
    ActivateProfile,
    GetDksProfile,
    DoSoftReset,
    RemovedGetRgbColorsPart1,
    RemovedGetRgbColorsPart2,
    RemovedGetRgbEffects,
    RefreshRgbColors,
    WootDevSingleColor,
    WootDevResetColor,
    WootDevResetAll,
    WootDevInit,
    RemovedGetRgbProfileBase,
    GetRgbProfileColorsPart1,
    GetRgbProfileColorsPart2,
    RemovedGetRgbProfileEffect,
    ReloadProfile,
    GetKeyboardProfile,
    GetGamepadMapping,
    GetGamepadProfile,
    SaveKeyboardProfile,
    ResetSettings,
    SetRawScanning,
    StartXinputDetection,
    StopXinputDetection,
    SaveDksProfile,
    GetMappingProfile,
    GetActuationProfile,
    GetRgbProfileCore,
    GetGlobalSettings,
    GetAkcProfile,
    SaveAkcProfile,
    GetRapidTriggerProfile,
    GetProfileMetadata,
    IsFlashChipConnected,
    GetRgbLayer,
    GetFlashStats,
    GetRgbBins,
}

impl From<Command> for u8 {
    fn from(command: Command) -> u8 {
        command as u8
    }
}

/// 0-based profile slot as used internally by the firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ProfileIndex {
    slot: u8,
}

impl ProfileIndex {
    pub(crate) fn new(slot: u8) -> Self {
        Self { slot }
    }
}

/// 1-based profile number as shown to the user.
///
/// Construct via `From<u8>`. The raw number is intentionally not exposed;
/// use `Display` to print it and `Serialize` to include it in JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct ProfileNumber {
    number: u8,
}

impl From<u8> for ProfileNumber {
    fn from(number: u8) -> Self {
        Self { number }
    }
}

impl ProfileNumber {
    /// Returns the next profile, wrapping from the last back to the first.
    pub fn wrapping_next(self, count: u8) -> ProfileNumber {
        Self {
            number: (self.number % count) + 1,
        }
    }

    /// Returns the previous profile, wrapping from the first back to the last.
    pub fn wrapping_prev(self, count: u8) -> ProfileNumber {
        let number = if self.number == 1 {
            count
        } else {
            self.number - 1
        };
        Self { number }
    }
}

impl From<ProfileIndex> for ProfileNumber {
    fn from(index: ProfileIndex) -> Self {
        Self {
            number: index.slot + 1,
        }
    }
}

impl TryFrom<ProfileNumber> for ProfileIndex {
    type Error = anyhow::Error;

    fn try_from(profile: ProfileNumber) -> Result<Self> {
        if profile.number == 0 {
            bail!("Profile number must be 1 or higher");
        }
        let index = Self {
            slot: profile.number - 1,
        };
        Ok(index)
    }
}

impl fmt::Display for ProfileNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.number)
    }
}

/// All profiles on the keyboard along with which one is currently active.
#[derive(Debug, Serialize)]
pub struct ProfileListing {
    profiles: Vec<Profile>,
    current: Option<ProfileNumber>,
}

impl ProfileListing {
    fn new(profiles: Vec<Profile>, current: Option<ProfileNumber>) -> Self {
        Self { profiles, current }
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }
}

/// A keyboard profile: its number, name, and whether it is currently active.
#[derive(Debug, Serialize)]
pub struct Profile {
    number: ProfileNumber,
    current: bool,
    name: String,
}

impl Profile {
    fn new(number: ProfileNumber, current: bool, name: String) -> Self {
        Self {
            number,
            current,
            name,
        }
    }

    pub fn number(&self) -> ProfileNumber {
        self.number
    }

    pub fn is_current(&self) -> bool {
        self.current
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Profile {} — {}", self.number, self.name)
    }
}

impl fmt::Display for ProfileListing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for profile in &self.profiles {
            if profile.current {
                writeln!(f, "* {profile} (current)")?;
            } else {
                writeln!(f, "  {profile}")?;
            }
        }
        Ok(())
    }
}

/// A raw HID response from the keyboard.
pub struct Response {
    bytes: Vec<u8>,
}

impl Response {
    fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// The payload bytes after the 5-byte response header.
    pub fn data(&self) -> &[u8] {
        self.bytes.get(DATA_OFFSET..).unwrap_or_default()
    }
}

/// Parses a profile name out of the data payload of a `GetProfileMetadata` response.
///
/// Returns `None` if the slot is absent (`payload_length == 0`), the protobuf tag is
/// unexpected, or the name bytes are not valid UTF-8.
fn parse_profile_name(data: &[u8]) -> Option<String> {
    if data.first().copied() == Some(METADATA_ABSENT_PAYLOAD_LENGTH) {
        return None;
    }
    let protobuf = data.get(METADATA_PROTOBUF_START..)?;
    if protobuf.get(PROTOBUF_FIELD_TAG).copied() != Some(METADATA_NAME_TAG) {
        return None;
    }
    let name_length = usize::from(protobuf.get(PROTOBUF_FIELD_LENGTH).copied()?);
    let name_bytes = protobuf.get(PROTOBUF_FIELD_DATA..PROTOBUF_FIELD_DATA + name_length)?;
    String::from_utf8(name_bytes.to_vec()).ok()
}

pub struct Keyboard {
    device: HidDevice,
    protocol: Protocol,
    model: String,
}

impl fmt::Display for Keyboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.model)
    }
}

impl Keyboard {
    pub fn find(api: &HidApi) -> Result<Self> {
        let (info, protocol) = api
            .device_list()
            .filter(|device| device.vendor_id() == WOOTING_VID)
            .find_map(|device| {
                Protocol::try_from(device.usage_page())
                    .ok()
                    .map(|proto| (device, proto))
            })
            .context(
                "No Wooting keyboard found. \
                 Make sure it is connected and Wootility is not open.",
            )?;

        let model = info
            .product_string()
            .unwrap_or("Unknown Wooting")
            .to_string();
        let device = info.open_device(api).with_context(|| {
            format!(
                "Failed to open {model}. \
                 Check that the udev rules are installed \
                 (programs.wootswitch.enable = true)."
            )
        })?;

        let keyboard = Self {
            device,
            protocol,
            model,
        };
        Ok(keyboard)
    }

    fn exchange(&self, packet: CommandPacket) -> Result<Response> {
        // Drain buffered stale input reports accumulated from previous commands
        // or invocations (e.g. repeated waybar polling leaves slot-probe timeouts
        // and profile-changed notifications in the kernel HID buffer).
        // The keyboard sometimes sends a response twice, the copy a moment after the
        // original. Draining only what is already buffered misses that copy, the next
        // command then takes it for its own response and every later response is off by
        // one (a listing repeats each name or shifts them across slots). So drain until
        // the keyboard has been quiet for HID_DRAIN_QUIET_MS.
        let mut drain_buf = vec![0u8; self.protocol.response_size()];
        while self
            .device
            .read_timeout(&mut drain_buf, HID_DRAIN_QUIET_MS)
            .is_ok_and(|n| n > 0)
        {}
        self.device
            .send_feature_report(&packet)
            .context("HID feature report write failed")?;
        // After sending a command the keyboard may emit a spontaneous notification
        // (e.g. a profile-changed event with cmd_echo = 0x0b) before responding to
        // our command.  Discard any such reports and retry until we see a response
        // whose cmd_echo matches what we sent, or until we time out (empty read).
        let expected_cmd = packet.command_id();
        for _ in 0..HID_RESPONSE_RETRIES {
            let mut buffer = vec![0; self.protocol.response_size()];
            let bytes_read = self
                .device
                .read_timeout(&mut buffer, HID_READ_TIMEOUT_MS)
                .context("HID read failed")?;
            buffer.truncate(bytes_read);
            if buffer.is_empty() || buffer.get(3).copied() == Some(expected_cmd) {
                let response = Response::new(buffer);
                return Ok(response);
            }
        }
        bail!("keyboard not responding: no matching response after {HID_RESPONSE_RETRIES} reads")
    }

    /// Send a command with no profile-index parameter and return the response.
    pub fn send(&self, command: Command) -> Result<Response> {
        self.exchange(self.protocol.build_packet(command))
    }

    fn send_for_profile(&self, command: Command, index: ProfileIndex) -> Result<Response> {
        self.exchange(self.protocol.build_packet_for_profile(command, index))
    }

    /// Send the WootDevInit command, required before switching profiles.
    pub fn init(&self) -> Result<()> {
        self.send(Command::WootDevInit)?;
        Ok(())
    }

    /// Returns the runtime-active profile.
    ///
    /// On ARM devices, `GetCurrentKeyboardProfileIndex` (cmd 11) includes both the
    /// flash-stored default at `data[0]` and the runtime-active profile at `data[2]`.
    /// We always read the runtime value.
    pub fn active_profile(&self) -> Result<ProfileNumber> {
        let response = self.send(Command::GetCurrentKeyboardProfileIndex)?;
        let runtime_offset = match self.protocol {
            Protocol::Arm => ARM_RUNTIME_PROFILE_OFFSET,
            Protocol::Standard => STANDARD_RUNTIME_PROFILE_OFFSET,
        };
        let firmware_slot = response
            .data()
            .get(runtime_offset)
            .copied()
            .context("GetCurrentKeyboardProfileIndex response too short")?;
        let index = ProfileIndex::new(firmware_slot);
        Ok(ProfileNumber::from(index))
    }

    /// Probe profile slots via `GetProfileMetadata`, returning how many exist.
    ///
    /// Stops at the first absent slot. Errors if no profiles are found at all.
    fn count_by_probe(&self) -> Result<u8> {
        let mut count: u8 = 0;
        for slot in 0..MAX_PROFILES {
            let index = ProfileIndex::new(slot);
            if self.profile_name(index).is_none() {
                break;
            }
            count += 1;
        }
        if count == 0 {
            bail!("No profiles found on keyboard");
        }
        Ok(count)
    }

    /// Probe all profile slots, collecting names. Stops at the first absent slot.
    fn probe_profile_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for slot in 0..MAX_PROFILES {
            let index = ProfileIndex::new(slot);
            match self.profile_name(index) {
                Some(name) => names.push(name),
                None => break,
            }
        }
        names
    }

    fn profile_count(&self) -> Result<u8> {
        // `GetDigitalProfilesCount` (cmd 9) is unsupported on ARM devices (60HE+, Two HE ARM, …)
        // and returns a garbage status byte that may fall within [1, 8]. Always probe on ARM.
        if self.protocol == Protocol::Standard {
            let response = self.send(Command::GetDigitalProfilesCount)?;
            let count = response.data().first().copied().unwrap_or_default();
            if (MIN_VALID_PROFILE_COUNT..=MAX_PROFILES).contains(&count) {
                return Ok(count);
            }
        }
        self.count_by_probe()
    }

    /// Returns the name of the profile at the given index, or `None` if the slot is absent.
    pub fn profile_name(&self, index: ProfileIndex) -> Option<String> {
        let response = self
            .send_for_profile(Command::GetProfileMetadata, index)
            .ok()?;
        parse_profile_name(response.data())
    }

    /// Returns all profiles and the currently active one in a single operation.
    ///
    /// On ARM, probes slots once via `GetProfileMetadata` (collecting names and count together).
    /// On Standard, queries `GetDigitalProfilesCount` then fetches each name.
    pub fn profiles(&self) -> Result<ProfileListing> {
        let current = self.active_profile().ok();
        let names: Vec<String> = match self.protocol {
            Protocol::Arm => {
                let names = self.probe_profile_names();
                if names.is_empty() {
                    bail!("No profiles found on keyboard");
                }
                names
            }
            Protocol::Standard => {
                let count = self.profile_count()?;
                (0..count)
                    .map(|slot| {
                        let index = ProfileIndex::new(slot);
                        self.profile_name(index).unwrap_or_default()
                    })
                    .collect()
            }
        };
        let profiles = (0..MAX_PROFILES)
            .zip(names)
            .map(|(slot, name)| {
                let index = ProfileIndex::new(slot);
                let number = ProfileNumber::from(index);
                Profile::new(number, current == Some(number), name)
            })
            .collect();
        let listing = ProfileListing::new(profiles, current);
        Ok(listing)
    }

    /// Initialise, activate, and reload the profile at `index`.
    ///
    /// Caller is responsible for bounds-checking `index` against `profile_count`.
    fn activate(&self, index: ProfileIndex) -> Result<Profile> {
        self.init()?;
        self.send_for_profile(Command::ActivateProfile, index)?;
        self.send_for_profile(Command::ReloadProfile, index)?;
        let number = ProfileNumber::from(index);
        self.wait_until_active(number)?;
        let name = self.profile_name(index).unwrap_or_default();
        let switched = Profile::new(number, true, name);
        Ok(switched)
    }

    /// Block until the keyboard reports `target` as its runtime-active profile.
    ///
    /// The keyboard reloads the profile after `ReloadProfile` returns. Until it has,
    /// it still reports the previous profile and answers further commands late or not
    /// at all, so the next invocation (or a hook firing right after this one) would
    /// see a stale profile and switch again, or find no profiles at all.
    fn wait_until_active(&self, target: ProfileNumber) -> Result<()> {
        let deadline = Instant::now() + ACTIVATION_TIMEOUT;
        loop {
            if let Ok(active) = self.active_profile() {
                if active == target {
                    return Ok(());
                }
            }
            if Instant::now() >= deadline {
                bail!(
                    "keyboard did not report profile {target} as active within {} ms",
                    ACTIVATION_TIMEOUT.as_millis()
                );
            }
            sleep(ACTIVATION_POLL_INTERVAL);
        }
    }

    /// Bounds-check, initialise, activate, and reload the given profile.
    ///
    /// Returns the profile that was switched to, including its name. A profile that is
    /// already active is not activated again: every activation reloads the keyboard,
    /// which drops keys held at that moment.
    pub fn switch_to(&self, profile: ProfileNumber) -> Result<Profile> {
        let count = self.profile_count()?;
        let index = ProfileIndex::try_from(profile)?;
        if index.slot >= count {
            bail!("Profile {profile} does not exist (keyboard has {count} profiles)");
        }
        if self.active_profile()? == profile {
            let name = self.profile_name(index).unwrap_or_default();
            let unchanged = Profile::new(profile, true, name);
            return Ok(unchanged);
        }
        self.activate(index)
    }

    /// Switch to the next profile, wrapping from the last back to the first.
    pub fn switch_next(&self) -> Result<Profile> {
        let count = self.profile_count()?;
        let current = self.active_profile()?;
        let index = ProfileIndex::try_from(current.wrapping_next(count))?;
        self.activate(index)
    }

    /// Switch to the previous profile, wrapping from the first back to the last.
    pub fn switch_prev(&self) -> Result<Profile> {
        let count = self.profile_count()?;
        let current = self.active_profile()?;
        let index = ProfileIndex::try_from(current.wrapping_prev(count))?;
        self.activate(index)
    }
}

/// Test-only constructors for [`Profile`] and [`ProfileListing`].
///
/// The fields of these types are private; this module lets other test modules
/// build instances without exposing constructors in production code.
#[cfg(test)]
pub(crate) mod testutil {
    use super::{Profile, ProfileListing, ProfileNumber};

    pub(crate) fn profile(number: u8, current: bool, name: &str) -> Profile {
        Profile {
            number: ProfileNumber::from(number),
            current,
            name: name.to_string(),
        }
    }

    pub(crate) fn listing(profiles: Vec<Profile>, current: Option<u8>) -> ProfileListing {
        ProfileListing {
            profiles,
            current: current.map(ProfileNumber::from),
        }
    }

    pub(crate) fn number(n: u8) -> ProfileNumber {
        ProfileNumber::from(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_detected_from_standard_usage_page() {
        assert_eq!(Protocol::try_from(CFG_USAGE_PAGE), Ok(Protocol::Standard));
    }

    #[test]
    fn protocol_detected_from_arm_usage_page() {
        assert_eq!(Protocol::try_from(CFG_V3_USAGE_PAGE), Ok(Protocol::Arm));
    }

    #[test]
    fn protocol_unknown_usage_page_is_err() {
        const UNKNOWN_USAGE_PAGE: u16 = 0x0001;
        assert_eq!(Protocol::try_from(UNKNOWN_USAGE_PAGE), Err(()));
    }

    // These are load-bearing protocol constants; a reorder silently breaks firmware comms.

    #[test]
    fn command_wire_values_match_protocol_spec() {
        assert_eq!(u8::from(Command::Ping), 0);
        assert_eq!(u8::from(Command::GetDigitalProfilesCount), 9);
        assert_eq!(u8::from(Command::GetCurrentKeyboardProfileIndex), 11);
        assert_eq!(u8::from(Command::ActivateProfile), 23);
        assert_eq!(u8::from(Command::WootDevInit), 33);
        assert_eq!(u8::from(Command::ReloadProfile), 38);
        assert_eq!(u8::from(Command::GetProfileMetadata), 55);
    }

    #[test]
    fn standard_packet_has_correct_framing_bytes() {
        let packet = Protocol::Standard.build_packet(Command::Ping);
        assert_eq!(packet[0], STANDARD_REPORT_ID);
        assert_eq!(packet[1], STANDARD_PROTOCOL_BYTE);
        assert_eq!(packet[2], WOOTING_COMMAND_MAGIC);
        assert_eq!(packet[3], u8::from(Command::Ping));
        let zero_params: [u8; 4] = [0; 4];
        assert_eq!(&packet[4..], &zero_params);
    }

    #[test]
    fn arm_packet_has_correct_framing_bytes() {
        let packet = Protocol::Arm.build_packet(Command::Ping);
        assert_eq!(packet[0], ARM_REPORT_ID);
        assert_eq!(packet[1], ARM_PROTOCOL_BYTE);
        assert_eq!(packet[2], WOOTING_COMMAND_MAGIC);
        assert_eq!(packet[3], u8::from(Command::Ping));
        let zero_params: [u8; 4] = [0; 4];
        assert_eq!(&packet[4..], &zero_params);
    }

    #[test]
    fn standard_profile_packet_places_slot_at_byte_7() {
        let index = ProfileIndex { slot: 3 };
        let packet = Protocol::Standard.build_packet_for_profile(Command::ActivateProfile, index);
        assert_eq!(packet[PROFILE_SLOT_BYTE_STANDARD], 3);
        assert_eq!(packet[PROFILE_SLOT_BYTE_ARM], 0); // ARM slot byte must be untouched
    }

    #[test]
    fn arm_profile_packet_places_slot_at_byte_4() {
        let index = ProfileIndex { slot: 3 };
        let packet = Protocol::Arm.build_packet_for_profile(Command::ActivateProfile, index);
        assert_eq!(packet[PROFILE_SLOT_BYTE_ARM], 3);
        assert_eq!(packet[PROFILE_SLOT_BYTE_STANDARD], 0); // standard slot byte must be untouched
    }

    #[test]
    fn profile_index_to_number_adds_one() {
        let first_index = ProfileIndex { slot: 0 };
        assert_eq!(ProfileNumber::from(first_index), testutil::number(1));
        let last_index = ProfileIndex { slot: 7 };
        assert_eq!(ProfileNumber::from(last_index), testutil::number(8));
    }

    #[test]
    fn profile_number_to_index_subtracts_one() {
        let index = ProfileIndex::try_from(testutil::number(1)).unwrap();
        assert_eq!(index.slot, 0);
        let index = ProfileIndex::try_from(testutil::number(8)).unwrap();
        assert_eq!(index.slot, 7);
    }

    #[test]
    fn profile_number_zero_is_rejected_as_index() {
        assert!(ProfileIndex::try_from(testutil::number(0)).is_err());
    }

    #[test]
    fn wrapping_next_advances_by_one() {
        assert_eq!(testutil::number(2).wrapping_next(4), testutil::number(3));
    }

    #[test]
    fn wrapping_next_rolls_over_from_last_to_first() {
        assert_eq!(testutil::number(4).wrapping_next(4), testutil::number(1));
    }

    #[test]
    fn wrapping_prev_retreats_by_one() {
        assert_eq!(testutil::number(3).wrapping_prev(4), testutil::number(2));
    }

    #[test]
    fn wrapping_prev_rolls_over_from_first_to_last() {
        assert_eq!(testutil::number(1).wrapping_prev(4), testutil::number(4));
    }

    #[test]
    fn wrapping_next_and_prev_are_inverses() {
        let start = testutil::number(2);
        assert_eq!(start.wrapping_next(4).wrapping_prev(4), start);
        assert_eq!(start.wrapping_prev(4).wrapping_next(4), start);
    }

    #[test]
    fn response_data_strips_five_byte_header() {
        let bytes: Vec<u8> = vec![0, 1, 2, 3, 4, 10, 20, 30];
        let response = Response { bytes };
        let expected: &[u8] = &[10, 20, 30];
        assert_eq!(response.data(), expected);
    }

    #[test]
    fn response_data_is_empty_when_shorter_than_header() {
        let bytes: Vec<u8> = vec![0, 1, 2];
        let response = Response { bytes };
        assert!(response.data().is_empty());
    }

    /// Builds the data payload (post-header) for a present profile with the given name.
    fn metadata_data(name: &str) -> Vec<u8> {
        let name_bytes = name.as_bytes();
        let name_len = u8::try_from(name_bytes.len()).expect("test name fits in u8");
        let mut data = vec![
            name_len + 2,      // payload_length: non-zero = slot occupied
            0x00,              // padding
            METADATA_NAME_TAG, // 0x0A
            name_len,          // field length
        ];
        data.extend_from_slice(name_bytes);
        data
    }

    #[test]
    fn parse_profile_name_returns_name_for_valid_payload() {
        assert_eq!(
            parse_profile_name(&metadata_data("Gaming")),
            Some("Gaming".to_string())
        );
    }

    #[test]
    fn parse_profile_name_returns_none_for_absent_slot() {
        // payload_length == 0 signals no profile at this slot
        let data = [
            METADATA_ABSENT_PAYLOAD_LENGTH,
            0x00,
            METADATA_NAME_TAG,
            4,
            b'T',
            b'e',
            b's',
            b't',
        ];
        assert_eq!(parse_profile_name(&data), None);
    }

    #[test]
    fn parse_profile_name_returns_none_for_wrong_protobuf_tag() {
        let mut data = metadata_data("Test");
        data[METADATA_PROTOBUF_START] = METADATA_NAME_TAG + 1;
        assert_eq!(parse_profile_name(&data), None);
    }

    #[test]
    fn parse_profile_name_returns_none_for_truncated_data() {
        assert_eq!(parse_profile_name(&[]), None);
        let truncated: &[u8] = &[1, 0, 0x0A]; // tag present but length missing
        assert_eq!(parse_profile_name(truncated), None);
    }

    #[test]
    fn parse_profile_name_returns_none_for_invalid_utf8() {
        let mut data = metadata_data("ok");
        // Overwrite the name bytes with invalid UTF-8
        let start = METADATA_PROTOBUF_START + PROTOBUF_FIELD_DATA;
        data[start] = 0xFF;
        data[start + 1] = 0xFE;
        assert_eq!(parse_profile_name(&data), None);
    }

    #[test]
    fn profile_display_formats_number_and_name() {
        let profile = testutil::profile(2, false, "FPS");
        assert_eq!(profile.to_string(), "Profile 2 — FPS");
    }

    #[test]
    fn profile_listing_display_marks_active_profile() {
        let listing = testutil::listing(
            vec![
                testutil::profile(1, false, "Default"),
                testutil::profile(2, true, "Gaming"),
                testutil::profile(3, false, "Office"),
            ],
            Some(2),
        );
        assert_eq!(
            listing.to_string(),
            "  Profile 1 — Default\n* Profile 2 — Gaming (current)\n  Profile 3 — Office\n",
        );
    }

    #[test]
    fn profile_listing_display_with_no_active_profile() {
        let listing = testutil::listing(vec![testutil::profile(1, false, "Default")], None);
        assert_eq!(listing.to_string(), "  Profile 1 — Default\n");
    }
}
