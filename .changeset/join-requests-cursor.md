---
default: patch
---

# Lists leave out the cursor on their last page

`org.atgrp.listJoinRequests`, `org.atgrp.internal.listInvites`, `org.atgrp.internal.listSpaceRecords`, `com.atproto.repo.listRecords`, `com.atproto.sync.listRepos`, `com.atproto.sync.listBlobs`, and the space's `com.atproto.space.listRecords`, `listRepoOps` and `listBlobs` answer a cursor only when there may be more after the page, as their lexicons have it. On the last page they sent `"cursor": null`, which a client checking the answer against the lexicon refuses, since a cursor is a string.
