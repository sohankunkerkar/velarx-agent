<!-- SPDX-License-Identifier: Apache-2.0 -->
# velarx-agent

Runs an AI agent, or any program you do not trust with your machine, in a
[velarx](https://github.com/velarx-project/velarx) sandbox:

* The sandbox has **no network and none of the secrets of your policy**.  One process outside
  of it lets the calls of your policy through and adds the secrets to them.
* The agent works in **a copy of your files**: its changes wait until you keep them.
* A **`git push` waits for you**, unless it only changes branches you gave the agent.
* The run ends with a **signed receipt**: each call, each push, and the files
  that differ at the end.

![How it works: the agent works on a copy in a sandbox without network, the broker lets the calls of the policy out, and you keep or discard what waits](docs/how-it-works.svg)

It runs on one Linux machine, as your own user, with no service to set up.

**It is experimental.**  There is no release and no outside user yet, nobody
outside of the project has reviewed its security, and the policy and the receipt
may still change.

## Is it for you?

Yes, if you want to decide *before* the work of an agent reaches your files or a
shared branch, on your own machine.

Perhaps not, if the agent may push to a branch of its own and a protected main
branch with CI does the rest: that is simpler.  Know these limits first:

* The agent can read all that is in its workspace: keep no secret there.
* Only files and `git push` wait.  Any other call that your policy allows is
  sent at once, and `discard` does not undo it.
* The services of the policy see what the agent sends them, your code too.
* What you keep is code of the agent, and runs as you once you use it.

## Start

You need velarx and what [it needs](https://github.com/velarx-project/velarx#requirements),
and [gVisor](https://gvisor.dev)'s `runsc` (release-20261130.0 or later) unless the policy says `wall = "container"`.
To build it you need pkg-config and the development files of OpenSSL too.

```sh
rustup target add x86_64-unknown-linux-musl   # or aarch64
make && sudo make install

velarx-agent run policy.toml -- python3 agent.py
velarx-agent held          # the files and the pushes that wait
velarx-agent keep ID       # take those of a run, or: discard ID
velarx-agent verify RECEIPT
```

[examples/github.toml](examples/github.toml) is a policy to start from.

## More

* [docs/policy.md](docs/policy.md): the policy, and the pushes that wait
* [docs/design.md](docs/design.md): how it works, step by step, and the receipt
* [docs/threat-model.md](docs/threat-model.md): what it protects, **and what it does not**
* [ROADMAP.md](ROADMAP.md): what comes next, and what would make us stop
* [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md) to report a
  problem in private

Apache-2.0.
