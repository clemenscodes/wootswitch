# KeyboardLock

A `KeyboardLock` is an exclusive lock on the lock file. It waits until every other Wootswitch has
released it, and it is released when it is dropped. The system also releases it when the program ends.
