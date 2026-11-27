---
default: patch
---

# The approval page lists an app's permissions on one space type in one row

An app that asked for more than one permission on spaces of one type and owner with different keys, such as reading the group's meta space at any key beside writing its profile there (`skey=self`), broke the console's approval page in the browser: it drew, then showed "Something went wrong", and the app could not be approved. The page made a row for each key, and two rows for the same type and owner clashed. They are one row now, with the reads and writes of each merged, as the page never says a space's key.
