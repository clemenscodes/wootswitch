# ProfileSwitcher

The application service `ProfileSwitcher` handles the query `ListingQuery` and the command
`ProfileSwitch`. A switch reads the listing, selects the profile and activates it over one connection, so
nothing changes between the selection and the activation. A switch to the active profile sends no
activation.
