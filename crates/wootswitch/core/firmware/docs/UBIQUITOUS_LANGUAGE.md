# The ubiquitous language

| Word | What it means |
|---|---|
| Active Profile | The instruction that asks for the active slot, GetCurrentKeyboardProfileIndex. |
| Active Slot Offset | The position of the active slot in the payload of a response. |
| Arm | The firmware of the keyboards with an ARM processor, such as the 60HE+. |
| Bytes | The bytes of a packet or of a response. |
| Channel Code | The byte 0xDA that marks a packet of the command channel. |
| Firmware | The program inside a keyboard, whose family decides the format of its packets and responses. |
| Instruction | What a packet asks the firmware for. |
| Instruction Code | The byte that identifies an instruction in a packet and in its response. |
| Instruction Offset | The position of the instruction code in a response. |
| Maybe Active Slot | The active slot, where a response contains one. |
| Maybe Firmware | The firmware behind a usage page, where the page accepts instructions. |
| Maybe Instruction Code | The instruction code of a response, or none where the keyboard sent nothing. |
| Maybe Profile Count | The number of profiles, where a response contains a valid one. |
| Maybe Profile Slot | The slot an instruction refers to, where it refers to one. |
| Name Bytes | The bytes from the start of the name in the metadata of a profile. |
| Name Length | The number of bytes of the name in the metadata of a profile. |
| Name Tag | The byte 0x0A in front of the name in the metadata of a profile, the field 1 of its protocol buffer. |
| Occupancy | What a slot contains. |
| Packet | The feature report of 8 bytes that sends one instruction to the keyboard. |
| Packet Length | The number of bytes of a packet. |
| Page Code | The number of a usage page. |
| Payload | The bytes of a response behind its header. |
| Payload Offset | The length of the header of a response. |
| Profile Activation | The instruction that makes the profile of a slot the active one, ActivateProfile. |
| Profile Metadata | The instruction that asks for the name of the profile of a slot, GetProfileMetadata. |
| Profile Reload | The instruction that loads the keys and lights of the profile of a slot, ReloadProfile. |
| Protocol Code | The byte that identifies the firmware family in a packet and in a response. |
| Report Identifier | The number of the HID report that transports packets and responses. |
| Response | The input report in which the keyboard replies to an instruction. |
| Response Length | The number of bytes of a response. |
| Session Start | The instruction that must precede the activation of a profile, WootDevInit. |
| Slot Count | The number of slots a keyboard has at most. |
| Slot Occupancy | Whether a slot contains a profile or is a vacancy. |
| Slot Offset | The position of the slot in a packet. |
| Standard | The firmware of the first keyboards, such as the Wooting One, the Wooting Two and the original 60HE. |
| Usage Page | The number by which an interface of a HID device states its purpose. |
| Vacancy | A slot without a profile. |
| Vacancy Length | The length 0 of the metadata of a slot without a profile. |
| Wootswitch Core Firmware | The crate wootswitch_core_firmware, the instructions, packets and responses of the firmware of a Wooting keyboard. |
