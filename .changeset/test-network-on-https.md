---
default: minor
---

# A test network on https with its own certificate authority

`EXTRA_CA_CERTS` names a PEM file of certificate authorities the host trusts beside the public ones, for every server it reaches over https: a PLC directory, members' PDSes, handles, relays, client metadata. `PRIVATE_ADDRESSES=on` lets it fetch what an account or an app names (a `did:web`'s host, a handle's, the PDS a DID document names, client metadata, a syncer's endpoint) from private addresses over https, as it already does while its `PUBLIC_URL` is http. Both are off unless set, so a host on a test network of servers on https, each with a certificate from that network's own authority, signs people in and reads their PDSes as it does on the real network.
