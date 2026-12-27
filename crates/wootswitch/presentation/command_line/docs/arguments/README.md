# Arguments

The `Arguments` are the command line as clap parses it. Without a subcommand they are the request for the
listing, or with `--current` the one for the name of the active profile. A subcommand wins over
`--current`.
