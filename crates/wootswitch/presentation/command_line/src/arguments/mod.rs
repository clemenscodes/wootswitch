pub(crate) mod request;

use crate::arguments::request::Request;
use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Parser)]
#[command(name = "wootswitch", about = "Wooting keyboard profile switcher")]
pub(crate) struct Arguments {
    #[command(subcommand)]
    maybe_request: Option<Request>,
    #[arg(
        short = 'c',
        long = "current",
        help = "Print only the current profile name (plain text, for scripts)"
    )]
    active_profile: bool,
}

impl Layer for Arguments {
    type Layer = PresentationLayer;
}

impl From<Arguments> for Request {
    fn from(arguments: Arguments) -> Self {
        let Arguments {
            maybe_request,
            active_profile,
        } = arguments;
        let default_request = if active_profile {
            Self::ActiveProfile
        } else {
            Self::Listing { waybar: false }
        };
        maybe_request.unwrap_or(default_request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_line_without_a_request_lists_or_names_the_active_profile() {
        let command_lines = [vec!["wootswitch"], vec!["wootswitch", "--current"]];

        let requests = command_lines
            .map(|texts| Request::from(Arguments::try_parse_from(texts).unwrap()));

        assert_eq!(
            requests,
            [Request::Listing { waybar: false }, Request::ActiveProfile]
        );
    }

    #[test]
    fn a_request_wins_over_the_flag_of_the_active_profile() {
        let texts = ["wootswitch", "--current", "list", "--waybar"];

        let request = Request::from(Arguments::try_parse_from(texts).unwrap());

        assert_eq!(request, Request::Listing { waybar: true });
    }

    #[test]
    fn a_switch_needs_exactly_one_target() {
        let command_lines = [
            vec!["wootswitch", "switch"],
            vec!["wootswitch", "switch", "--next", "--previous"],
            vec!["wootswitch", "switch", "CS2", "--next"],
        ];

        let arguments = command_lines.map(Arguments::try_parse_from);

        assert!(arguments.iter().all(Result::is_err));
    }
}
