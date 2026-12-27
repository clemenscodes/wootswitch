# Instruction

An `Instruction` is what a packet asks the firmware for. Wootswitch uses the ones with a name in the
column `Instruction`. The other codes are listed because the protocol has no public documentation.

| Code | Name in the firmware | Instruction |
|---|---|---|
| 0 | `Ping` |  |
| 1 | `GetVersion` |  |
| 2 | `ResetToBootloader` |  |
| 3 | `GetSerial` |  |
| 4 | `GetRgbProfileCount` |  |
| 5 | `GetCurrentRgbProfileIndex`, without effect |  |
| 6 | `GetRgbMainProfile`, without effect |  |
| 7 | `ReloadProfile0` |  |
| 8 | `SaveRgbProfile` |  |
| 9 | `GetDigitalProfilesCount` | `ProfileCount` |
| 10 | `GetAnalogProfilesCount` |  |
| 11 | `GetCurrentKeyboardProfileIndex` | `ActiveProfile` |
| 12 | `GetDigitalProfile` |  |
| 13 | `GetAnalogProfileMainPart` |  |
| 14 | `GetAnalogProfileCurveChangeMapPart1` |  |
| 15 | `GetAnalogProfileCurveChangeMapPart2` |  |
| 16 | `GetNumberOfKeys` |  |
| 17 | `GetMainMappingProfile` |  |
| 18 | `GetFunctionMappingProfile` |  |
| 19 | `GetDeviceConfig` |  |
| 20 | `GetAnalogValues` |  |
| 21 | `KeysOff` |  |
| 22 | `KeysOn` |  |
| 23 | `ActivateProfile` | `ProfileActivation` |
| 24 | `GetDksProfile` |  |
| 25 | `DoSoftReset` |  |
| 26 | `GetRgbColorsPart1`, without effect |  |
| 27 | `GetRgbColorsPart2`, without effect |  |
| 28 | `GetRgbEffects`, without effect |  |
| 29 | `RefreshRgbColors` |  |
| 30 | `WootDevSingleColor` |  |
| 31 | `WootDevResetColor` |  |
| 32 | `WootDevResetAll` |  |
| 33 | `WootDevInit` | `SessionStart` |
| 34 | `GetRgbProfileBase`, without effect |  |
| 35 | `GetRgbProfileColorsPart1` |  |
| 36 | `GetRgbProfileColorsPart2` |  |
| 37 | `GetRgbProfileEffect`, without effect |  |
| 38 | `ReloadProfile` | `ProfileReload` |
| 39 | `GetKeyboardProfile` |  |
| 40 | `GetGamepadMapping` |  |
| 41 | `GetGamepadProfile` |  |
| 42 | `SaveKeyboardProfile` |  |
| 43 | `ResetSettings` |  |
| 44 | `SetRawScanning` |  |
| 45 | `StartXinputDetection` |  |
| 46 | `StopXinputDetection` |  |
| 47 | `SaveDksProfile` |  |
| 48 | `GetMappingProfile` |  |
| 49 | `GetActuationProfile` |  |
| 50 | `GetRgbProfileCore` |  |
| 51 | `GetGlobalSettings` |  |
| 52 | `GetAkcProfile` |  |
| 53 | `SaveAkcProfile` |  |
| 54 | `GetRapidTriggerProfile` |  |
| 55 | `GetProfileMetadata` | `ProfileMetadata` |
| 56 | `IsFlashChipConnected` |  |
| 57 | `GetRgbLayer` |  |
| 58 | `GetFlashStats` |  |
| 59 | `GetRgbBins` |  |
