mod arguments;
mod command_line;
mod listing;
mod waybar;

use arguments::Arguments;
use clap::Parser;
use command_line::CommandLine;
use std::env::var_os;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;
use wootswitch_application::switcher::ProfileSwitcher;
use wootswitch_infrastructure_clock_standard_library::Clock;
use wootswitch_infrastructure_keyboard_human_interface_device::Keyboard;
use wootswitch_infrastructure_keyboard_human_interface_device::lock::path::LockPath;

fn main() -> io::Result<ExitCode> {
    let arguments = Arguments::parse();
    let command_line = CommandLine::from(arguments);
    let lock_path = LockPath::from(var_os("XDG_RUNTIME_DIR"));
    let keyboard = Keyboard::from(lock_path);
    let clock = Clock::from(());
    let profile_switcher = ProfileSwitcher::from((keyboard, clock));
    command_line.try_respond_exit_code(&profile_switcher, stdout(), stderr())
}
