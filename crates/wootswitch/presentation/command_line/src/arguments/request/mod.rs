use clap::{ArgGroup, Subcommand};
use clap_complete::Shell;
use domain_driven_design_application::layer::{Layer, PresentationLayer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Subcommand)]
pub(crate) enum Request {
    #[command(
        name = "list",
        about = "List all profiles with the active one marked (default)"
    )]
    Listing {
        #[arg(
            short,
            long,
            help = "Output Waybar-compatible JSON instead of plain text"
        )]
        waybar: bool,
    },
    #[command(
        about = "Switch profiles",
        group(ArgGroup::new("target").required(true).args(["profile", "next_profile", "previous_profile"]))
    )]
    Switch {
        #[arg(
            help = "Profile number (1-based) or profile name (case-insensitive); ambiguous names error with a list"
        )]
        profile: Option<String>,
        #[arg(long = "next", help = "Switch to the next profile (wraps around)")]
        next_profile: bool,
        #[arg(
            long = "previous",
            help = "Switch to the previous profile (wraps around)"
        )]
        previous_profile: bool,
    },
    #[command(hide = true, about = "Print a shell completion script to stdout")]
    Completions { shell: Shell },
    #[command(skip)]
    ActiveProfile,
}

impl Layer for Request {
    type Layer = PresentationLayer;
}
