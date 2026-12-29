<!-- SPDX-License-Identifier: Apache-2.0 -->
# How it works

![The agent works on a copy of your project in a sandbox without network; its only way out is the broker; files and pushes wait until you keep them](how-it-works.svg)

One run, from the start to your decision:

1. `velarx-agent run policy.toml -- COMMAND` reads the policy, copies the
   workspace and starts the sandbox.
2. The agent works in the copy.  When it calls a service, the call goes to the
   relay, and through a unix socket to the broker.
3. The broker compares the call with the policy.  It refuses it, or adds the
   secret and sends it.  Both are recorded.
4. A `git push` to a branch that is not the agent's is kept, not sent.
5. The run ends with a receipt.  The changed files and the pushes wait.
6. You look at them with `velarx-agent held`, then `keep` or `discard` them.

## The parts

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

## A push

![A push that the policy does not allow is refused, one that changes only the agent's own branches and has no push options is sent at once, any other waits for you](push.svg)

An agent can push one commit and go on working, so what you try in the copy may
not be what is sent.  `held` and `keep` compare the two while the files wait too,
and name the files that differ.  [policy.md](policy.md) has the details.

## A file

![The copy is saved to the disk and waits; keep refuses it, or writes the new files aside and renames them into place](keep.svg)

`keep` writes nothing when you changed one of the same files since the run
began, or when the machine was restarted before the copy was saved.  A `keep`
that is stopped half way goes on when you give it again.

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
