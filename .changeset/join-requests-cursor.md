---
default: patch
---

# listJoinRequests leaves out the cursor on its last page

`org.atgrp.listJoinRequests` answers a cursor only when there may be more requests after the page, as its lexicon has it. On the last page it sent `"cursor": null`, which a client checking the answer against the lexicon refuses, since a cursor is a string.
