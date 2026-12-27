# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Wootswitch switches the profiles of a Wooting keyboard from the command line, a key binding or a status
bar, for people who use Linux and do not want to open Wootility for it. It talks to the keyboard over HID,
needs no service in the background and stores nothing.

## Requirements

### Profiles

- It lists every profile with its number and its name and marks the active one.
- It switches to a profile by number, by name regardless of case, or to the next or previous one, around
  the end.
- It reports a switch as done only once the keyboard reports the new profile as active.
- An ambiguous name is an error that lists the candidates.

### Keyboards

- It supports every Wooting keyboard, with the standard firmware and with the ARM firmware.
- Several calls at the same time never disturb each other.

### Integration

- It prints the name of the active profile alone for scripts and the JSON of a custom module for Waybar.
- It has completions for bash, zsh and fish.
- A NixOS module installs the program and the udev rules, so a person needs no root.
- The product ships for `x86_64-unknown-linux-gnu`.

## Approach

- `core/profile` states what a profile, a listing and a selection are.
- `core/firmware` states the protocol of the firmware.
- `application` lists and switches through the ports `Keyboard`, `Connection` and `Clock`.
- `infrastructure/keyboard/human_interface_device` implements the keyboard over hidapi, and
  `infrastructure/clock/standard_library` implements the clock.
- `presentation/command_line` is the program `wootswitch`.
