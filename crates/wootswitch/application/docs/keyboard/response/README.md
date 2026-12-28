# Response

A `Response` contains the bytes an adapter read from the keyboard. It is empty where the keyboard sent
nothing within the time limit. The application turns it into the response of the core, which reads the
bytes.
