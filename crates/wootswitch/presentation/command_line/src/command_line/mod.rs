pub(crate) mod error;

use crate::arguments::Arguments;
use crate::arguments::request::Request;
use crate::command_line::error::CommandLineError;
use crate::listing::ListingText;
use crate::waybar::WaybarModule;
use clap::CommandFactory;
use clap_complete::{Shell, generate};
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use std::fmt;
use std::io::{self, Write};
use std::process::ExitCode;
use wootswitch_application::clock::Clock;
use wootswitch_application::keyboard::Keyboard;
use wootswitch_application::listing::ProfileListing;
use wootswitch_application::listing::query::ListingQuery;
use wootswitch_application::profile::switch::ProfileSwitch;
use wootswitch_application::switcher::ProfileSwitcher;

type ReportOutcome<ReportType, KeyboardType> = Result<
    ReportType,
    CommandLineError<<KeyboardType as Keyboard>::KeyboardError>,
>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CommandLine {
    request: Request,
}

impl Layer for CommandLine {
    type Layer = PresentationLayer;
}

impl From<Arguments> for CommandLine {
    fn from(arguments: Arguments) -> Self {
        let request = Request::from(arguments);
        Self { request }
    }
}

impl CommandLine {
    const PROGRAM: &str = "wootswitch";

    pub(crate) fn try_respond_exit_code<KeyboardType: Keyboard, ClockType: Clock>(
        self,
        profile_switcher: &ProfileSwitcher<KeyboardType, ClockType>,
        mut output: impl Write,
        mut errors: impl Write,
    ) -> io::Result<ExitCode>
    where
        KeyboardType::KeyboardError: fmt::Display,
    {
        let report_outcome = self.try_compose_report(profile_switcher);
        match report_outcome {
            Ok(report) => writeln!(output, "{report}").map(|()| ExitCode::SUCCESS),
            Err(error) => writeln!(errors, "Error: {error}").map(|()| ExitCode::FAILURE),
        }
    }

    fn try_compose_report<KeyboardType: Keyboard, ClockType: Clock>(
        self,
        profile_switcher: &ProfileSwitcher<KeyboardType, ClockType>,
    ) -> ReportOutcome<String, KeyboardType> {
        match self.request {
            Request::Completions { shell } => Ok(Self::compose_completions(shell)),
            Request::ActiveProfile => {
                let profile_listing = Self::try_read_listing(profile_switcher)?;
                let maybe_active_profile = profile_listing.maybe_active_profile();
                maybe_active_profile
                    .map(|profile| String::from(profile.name()))
                    .ok_or(CommandLineError::ActiveProfileAbsence)
            }
            Request::Listing { waybar } => {
                let profile_listing = Self::try_read_listing(profile_switcher)?;
                if waybar {
                    let waybar_module = WaybarModule::from(&profile_listing);
                    serde_json::to_string(&waybar_module).map_err(CommandLineError::from)
                } else {
                    Ok(ListingText::from(&profile_listing).to_string())
                }
            }
            Request::Switch {
                profile,
                next_profile,
                previous_profile: _,
            } => {
                let profile_switch = match profile {
                    Some(text) => ProfileSwitch::Profile { text },
                    None if next_profile => ProfileSwitch::Successor,
                    None => ProfileSwitch::Predecessor,
                };
                profile_switcher
                    .dispatch_command(profile_switch)
                    .map(|profile| format!("switched to {profile}"))
                    .map_err(CommandLineError::from)
            }
        }
    }

    fn try_read_listing<KeyboardType: Keyboard, ClockType: Clock>(
        profile_switcher: &ProfileSwitcher<KeyboardType, ClockType>,
    ) -> ReportOutcome<ProfileListing, KeyboardType> {
        profile_switcher
            .resolve_query(ListingQuery::from(()))
            .map_err(CommandLineError::from)
    }

    fn compose_completions(shell: Shell) -> String {
        let mut command = Arguments::command();
        let program = String::from(Self::PROGRAM);
        let mut script = Vec::new();
        generate(shell, &mut command, program, &mut script);
        String::from_utf8_lossy(&script).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use wootswitch_application::clock::tests::fixture::FixtureClock;
    use wootswitch_application::keyboard::tests::fixture::{
        FixtureError, FixtureKeyboard, arm_keyboard_factory,
    };

    mod helper {
        use super::*;

        #[derive(Debug, PartialEq)]
        pub(super) struct Report {
            pub(super) exit_code: ExitCode,
            pub(super) output: String,
            pub(super) errors: String,
        }

        pub(super) fn report_factory(keyboard: &FixtureKeyboard, texts: &[&str]) -> Report {
            let program_texts = ["wootswitch"].iter().chain(texts);
            let arguments = Arguments::try_parse_from(program_texts).unwrap();
            let profile_switcher = ProfileSwitcher::from((
                keyboard.clone(),
                FixtureClock::default(),
            ));
            let mut output = Vec::new();
            let mut errors = Vec::new();
            let exit_code = CommandLine::from(arguments)
                .try_respond_exit_code(&profile_switcher, &mut output, &mut errors)
                .unwrap();
            Report {
                exit_code,
                output: String::from_utf8(output).unwrap(),
                errors: String::from_utf8(errors).unwrap(),
            }
        }
    }

    #[test]
    fn a_listing_is_printed_as_text_by_default_and_as_a_module_for_waybar() {
        let keyboard = arm_keyboard_factory();

        let reports = [&["list"][..], &["list", "--waybar"], &["--current"]]
            .map(|texts| helper::report_factory(&keyboard, texts).output);

        let expectation = [
            "* Profile 1: Coding (current)\n  Profile 2: CS2\n  Profile 3: WC3\n",
            concat!(
                r#"{"text":"Coding","tooltip":"* Profile 1: Coding (current)\n  Profile 2: CS2\n  Profile 3: WC3","class":"profile-1","alt":"Coding"}"#,
                "\n"
            ),
            "Coding\n",
        ];
        assert_eq!(reports, expectation);
    }

    #[test]
    fn a_switch_prints_the_profile_it_switched_to() {
        let keyboard = arm_keyboard_factory();

        let reports = [
            &["switch", "CS2"][..],
            &["switch", "--next"],
            &["switch", "--previous"],
        ]
        .map(|texts| helper::report_factory(&keyboard, texts).output);

        let expectation = [
            "switched to Profile 2: CS2\n",
            "switched to Profile 3: WC3\n",
            "switched to Profile 2: CS2\n",
        ];
        assert_eq!(reports, expectation);
    }

    #[test]
    fn completions_need_no_keyboard() {
        let mut keyboard = arm_keyboard_factory();
        keyboard.keyboard_errors = vec![FixtureError::Connection];

        let report = helper::report_factory(&keyboard, &["completions", "bash"]);

        assert_eq!(report.exit_code, ExitCode::SUCCESS);
        assert!(report.output.starts_with("_wootswitch()"));
    }

    #[test]
    fn an_error_of_the_keyboard_is_printed_to_the_errors_and_fails() {
        let mut keyboard = arm_keyboard_factory();
        keyboard.keyboard_errors = vec![FixtureError::Connection];

        let reports = [&["list"][..], &["--current"], &["switch", "2"]]
            .map(|texts| helper::report_factory(&keyboard, texts));

        assert!(reports.iter().all(|report| {
            report.exit_code == ExitCode::FAILURE
                && report.output.is_empty()
                && report.errors == "Error: the keyboard is broken\n"
        }));
    }

    #[test]
    fn a_keyboard_silent_about_its_active_profile_has_no_current_name() {
        let mut keyboard = arm_keyboard_factory();
        keyboard.response_absences = vec![11];

        let report = helper::report_factory(&keyboard, &["--current"]);

        assert_eq!(report.exit_code, ExitCode::FAILURE);
        assert_eq!(
            report.errors,
            "Error: Could not read current profile from keyboard\n"
        );
    }
}
