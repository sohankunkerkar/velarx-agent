<!-- SPDX-License-Identifier: Apache-2.0 -->
# velarx-agent

Runs an AI agent, or any program you do not trust with your machine, in a
[velarx](https://github.com/velarx-project/velarx) sandbox:

* The sandbox has **no network and none of your secrets**.  One process outside
  of it lets the calls of your policy through and adds the secrets to them.
* The agent works in **a copy of your files**: its changes wait until you keep them.
* A **`git push` waits for you**, unless it only changes branches you gave the agent.
* The run ends with a **signed receipt**: each call, each push, each file that changed.

It runs on one Linux machine, as your own user, with no service to set up.
It is new: the policy and the receipt may still change.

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
* [docs/design.md](docs/design.md): the parts, and the receipt
* [docs/threat-model.md](docs/threat-model.md): what it protects, **and what it does not**
* [CONTRIBUTING.md](CONTRIBUTING.md)

Apache-2.0.
