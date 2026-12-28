# Connection

The port `Connection` is an open keyboard. It names the firmware, sends a packet and reads a response
of at most a given length within a time limit. While a connection exists, no other Wootswitch reaches the keyboard: Waybar polls
the listing every second, and without that exclusion a switch would read the responses of a poll.
