<!-- SPDX-License-Identifier: Apache-2.0 -->
# Roadmap

The aim: you can say yes or no to the work of an agent quickly, and be right,
before it leaves your machine.

There are three steps, and each has a reason to stop.  There are no dates.

## 1. Correct

What it says must be true, also when something fails.

- [x] After a power loss `keep` refuses a copy that may not have been saved
- [x] `held` says when a push does not have the files that wait
- [ ] The record says what became of each push that waited: sent, refused,
      replaced, discarded or unknown
- [ ] The commits of an agent come in as a branch of their own.  Today two agents
      that both commit clash, because each changes git's own files
- [ ] A push that is kept after its files is compared too
- [ ] Somebody else reviews how `keep` writes, and how the broker hides a secret
- [ ] It checks that velarx is new enough
- [ ] A limit of the disk and of the CPU

*Change course if* a push can still end without a recorded outcome.

A first release comes after this step.

## 2. Useful

It must be better than what people do now.

- [ ] Real tasks with real coding agents, with the failures written down
- [ ] Ten people from outside, who compare it with a plain clone, a protected
      branch and CI.  Good and bad changes are mixed, and what counts is how many bad
      ones they approve and how long a review takes, not only what they like

*Stop if* most of them prefer the branch.

## 3. The bet

An agent says that the tests pass.  Which commit did it test, and did it change
the tests?

- [ ] Build the exact commit of a push again in a new sandbox, run *your* check
      on it, and show the result beside the tests that the agent changed.  When it
      was not tested, say so

*Stop if* it does not save reviewers time, or they approve more bad changes.

This step is not designed to the end.  A first trial with a script checked the
files of an agent, not yet the commit of a push.  A program could fake a pass by
ending early with exit code 0, and a gap in the list of tests hid a mistake.  So a
result can help a reviewer, but does not prove that the code is right.

## Not planned

* A scheduler for many agents, or a cluster: Kubernetes has those.
* Another container engine: that is velarx.
* An agent, or a model: bring your own.
* To say that code is safe.
