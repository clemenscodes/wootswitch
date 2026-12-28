# The ubiquitous language

| Word | What it means |
|---|---|
| Activation Absence | The error of an activation the keyboard did not report within the time limit. |
| Activation Error | The error an activation ends with once its deadline has passed. |
| Activation Interval | The time between two reads of the active slot. |
| Activation Limit | The time the keyboard has to report an activation. |
| Activity | The profile is the active one. |
| Clock | The driven port of the time, which measures it and pauses. |
| Clock Type | The type of the clock a service or a session uses. |
| Connection | The driven port of an open keyboard, which no other program uses at the same time. |
| Connection Type | The type of the connection a session uses. |
| Deadline | The time at which an activation ends without success. |
| Drain Limit | The time a read waits for an obsolete response. |
| Duration | The time a pause waits. |
| Elapsed Time | The time since the clock started. |
| Inactivity | The profile is not the active one. |
| Keyboard | The driven port of the connected keyboard, and the error of a keyboard that failed. |
| Keyboard Error | The error of the port of the keyboard. |
| Keyboard Error Type | The type of the error of the keyboard a switcher error contains. |
| Keyboard Switcher Error | The switcher error over the error of one port of the keyboard. |
| Keyboard Type | The type of the keyboard a switcher uses. |
| Listing Query | The query of the profiles of the connected keyboard. |
| Maybe Active Profile | The active profile of a listing, where the keyboard reports one. |
| Pause Thread | To wait for a duration. |
| Profile Activity | Whether a profile is the active one. |
| Profile Switch | The command that makes another profile the active one. |
| Profile Switcher | The application service that lists the profiles of the keyboard and switches between them. |
| Query Error | The error a query ends with. |
| Query Error Type | The type of the error a query ends with. |
| Response Absence | The error of an instruction the keyboard gave no matching response to. |
| Response Count | The number of responses a session reads for one instruction. |
| Response Length | The number of bytes of a response, which an adapter reads at most. |
| Response Limit | The time a read waits for the response to an instruction. |
| Session | The exchange of instructions and responses over one connection. |
| Session Error | The switcher error over the error of one connection. |
| Slot Outcome | The active slot a session read, or the error of that read. |
| Switch | The module of the command that switches the profile. |
| Switch Error | The error of a switch whose selection matches no profile or more than one. |
| Switcher | The module of the profile switcher. |
| Switcher Error | The error of the profile switcher. |
| Time Limit | The time a read or an activation takes at most. |
| Try Activate Selection | To select a profile and activate it, unless it is already the active one. |
| Try Activate Slot | To activate the profile of a slot and wait until the keyboard reports it. |
| Try Await Activation | To read the active slot until it is the expected one or the deadline passes. |
| Try Drain Responses | To read every obsolete response of an earlier instruction and drop it. |
| Try Exchange Instruction | To send an instruction and read its response. |
| Try Open Connection | To open the keyboard for this program alone. |
| Try Open Session | To open the keyboard and start a session. |
| Try Probe Profiles | To read the slots in order up to the first vacancy. |
| Try Read Active Slot | To read the active slot. |
| Try Read Counted Profiles | To read as many slots as the firmware counts. |
| Try Read Listing | To read every profile and the active slot. |
| Try Read Profiles | To read every profile, the way its firmware supports. |
| Try Read Response | To read the next response within a time limit. |
| Try Read Slot Occupancy | To read what a slot contains. |
| Try Send Packet | To send a packet to the keyboard. |
| Wootswitch Application | The crate wootswitch_application, the use cases of Wootswitch and the ports they drive. |
