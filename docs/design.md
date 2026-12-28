<!-- SPDX-License-Identifier: Apache-2.0 -->
# Design

```text
 your machine
+------------------------------------------------------------------+
|  velarx-agent run policy.toml -- COMMAND                         |
|        | starts                                                  |
|        v                                                         |
|  +-- sandbox (velarx, rootless) --+      +-- broker ----------+  |
|  | the agent                      |      | reads the secrets  |  |
|  | /workspace (a copy)            |      | checks the policy  |  |      a service of
|  | no network, no secret          |      | records each call  |--+----> the policy
|  | relay: 127.0.0.1:8080 ---------+----->| holds a git push   |  |
|  +--------------------------------+ unix +--------------------+  |
|        | what changed             socket        | the calls       |
|        v                                        v                |
|  the signed receipt          the files and pushes that wait      |
+------------------------------------------------------------------+
```

* **`velarx-agent run`** reads the policy, refuses a workspace that is not
  safe, starts the sandbox with `velarx run`, and writes the receipt.
* **The broker** has the secrets while an agent runs.  (`velarx-agent keep` reads
  the one that a push needs.)  It is a unit of
  the user's service manager, shared by all runs, and leaves when there are none.
  Each sandbox is bound to it: no sandbox runs without its broker.
* **The relay** listens in the sandbox, because common tools speak TCP and the
  way out is a unix socket.  Nothing is trusted to it.
* **velarx** makes the container.  velarx-agent only runs its command and uses
  a few helpers of its packages `velarx-base` and `velarx-sys`.

## The receipt

It has the image and its digest, the hash of the policy, the command and its
exit code, each call (also the refused ones), what each push changes and whether
it was held, and each file that is new,
changed or deleted, in the workspace and in the container.  It is in
`~/.local/state/velarx-agent`, signed with a key made at the first run
(`~/.config/velarx-agent/key.pem`).  `velarx-agent verify RECEIPT` checks it
with that key.

A file is changed when its content or its mode is: a new time, or a new extended
attribute or ACL, does not show.

What could not be looked at has a line that starts with `NOT RECORDED`.  A
file that cannot be read, or that is too large to hash, has its size and the
time of its last change instead of a hash.

A run that is interrupted, or whose receipt cannot be written, has none; the record of its calls, which is
not signed, is `ID.calls` beside the receipts.
