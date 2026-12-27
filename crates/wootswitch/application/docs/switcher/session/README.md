# Session

A `Session` exchanges instructions and responses over one connection.

- Before it sends an instruction, it reads and drops every obsolete response. Afterward it ignores
  responses to other instructions up to a limit.
- It reads the profiles of `Standard` by their count, and those of `Arm`, or of a `Standard` keyboard
  without a valid count, slot by slot up to the first vacancy.
- After an activation it reads the active slot until it is the expected one. An error in one of these
  reads counts only once the deadline has passed, because the keyboard may miss a response while it loads
  a profile.
