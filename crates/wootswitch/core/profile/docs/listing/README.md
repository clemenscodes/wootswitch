# ProfileListing

A `ProfileListing` contains at least one profile, and the active slot where the keyboard reports one.
`try_select_profile` resolves a selection. Names match regardless of ASCII case. The successor of the last
profile is the first one, and the predecessor of the first profile is the last one.
