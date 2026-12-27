# SwitcherError

A `SwitcherError` is the error of both use cases. It wraps the error of the port of the keyboard, the
errors of the listing and of the selection, and adds two of its own: an instruction without a matching
response, and an activation the keyboard did not report within the time limit.
