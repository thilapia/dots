# dots — A code forge for small teams

dots is my take on what a code forge should be: efficient, pragmatic, and feature-rich without becoming unnecessarily
bloated.

The project aims to bring together several aspects of software development that modern platforms either neglect,
overcomplicate, or lock behind artificial limitations, whether due to institutional inertia, technical debt, or plain
greed.

It also aims to provide a secure and independent environment for individuals and organizations to develop, collaborate
on, and distribute software without entrusting their valuable source code to questionable enterprises or subjecting
themselves to the ideological whims of platform operators.

When established forges start banning entire **categories** of software for ideological reasons (looking at you,
Codeberg and SourceHut), having control over your own infrastructure becomes increasingly important.

Your code. Your infrastructure. Your rules.

## Roadmap

The development philosophy is simple: start small, build one vertical slice at a time, make it dependable, and only then
move on to the next.

There is little value in having a hundred half-baked features when the fundamentals barely work.

The initial roadmap is as follows:

- [ ] Establish the VCS foundation with Git over SSH, including the necessary identity and access management modules.
- [ ] Implement point-in-time repository navigation, allowing projects to be explored as they existed at any given
  commit.
- [ ] Implement branch management, branch protection rules, default branch selection, and related functionality.
- [ ] Implement file-level and commit-level diffing.
- [ ] Implement Merge Requests with proper code review and collaboration capabilities.
- [ ] ???

And that's the gist of it (no pun intended).

Further down the road, I intend to introduce:

- Package registries for Maven, Cargo, npm, and other ecosystems.
- A powerful and extensible CI/CD engine built around WebAssembly actions and Lua scripting.
- Integrated issue tracking, task management, and project planning, taking inspiration from Linear and Plane.
- Whatever else proves genuinely useful along the way.

The goal is not to reproduce every feature of every existing forge. It is to build a cohesive software development
platform whose components actually work well together.

## AI Usage Policy

I do not use AI to write the project's implementation, but I have no fundamental objection to accepting AI-generated
contributions.

However, I expect the vibe coders out there to, at the very least, read, understand, test, and review their own shit
before submitting it.

You are responsible for every line of code you submit, regardless of whether you wrote it yourself, copied it from Stack
Overflow, or had a language model generate it for you.

AI is a tool, not an excuse for incompetence.

**AI slop will not be tolerated.**

Read the [contribution guidelines](./CONTRIBUTING.md) before opening an issue or submitting a Merge Request.

## Community

There is no formal community infrastructure yet. For the time being, discussions, issues, and contributions will take
place on GitHub.

The project operates on the principles of voluntary association, individual responsibility, intellectual independence,
and technical merit.

There is no corporate HR department here, nor do I intend to emulate one. Contributors are expected to behave like
mature, reasonable adults capable of handling criticism, disagreement, and occasionally colorful language.

Disagreement is not harassment. Criticism is not violence. Being offended does not make you right.

Likewise, freedom of expression does not excuse being an obnoxious douche to everyone around you.

This is a software development project, not a political activism platform, a daycare, or a support group for people with
fragile egos.

The project's philosophical foundations and expectations regarding conduct are outlined in
the [Code of Ethics](./CODE_OF_CONDUCT.md).

## Minimum Supported Rust Version (MSRV)

The project is being bootstrapped using Rust `1.101.0` on the stable release channel and the `2024` edition.

The following rules apply to changes in the minimum supported Rust version:

- Rust patch-level updates are not considered breaking changes.
- Increasing the minimum required minor or major Rust version is considered a breaking change and will be communicated
  accordingly.
- Changing the Rust edition is considered a breaking change.

Where appropriate, significant toolchain changes may be discussed with the community beforehand.

### Dependencies

External dependencies are to be kept to a reasonable minimum.

Every dependency introduces additional complexity, maintenance obligations, supply-chain exposure, and potential
security liabilities. Dependencies should justify their existence rather than be introduced merely for convenience.

The dependency tree will be periodically reviewed to remove unnecessary dependencies, address security vulnerabilities,
and keep the project maintainable.

Dependency versions are to be explicitly pinned where appropriate:

```toml
serde = { version = "=1.120.0" }
```

Dependency resolution must be reproducible, and upgrades should be deliberate rather than incidental.

## Security and Reliability

Security and correctness are engineering requirements, not marketing features.

Code should be thoroughly exercised through automated testing. Unit tests, integration tests, property-based testing,
and fuzzing are encouraged wherever applicable across the project's crates.

Safe Rust is the default.

Where `unsafe` Rust is genuinely necessary, its usage must be:

- Technically justified.
- Properly documented, including its safety invariants.
- Contained within the smallest practical scope.
- Isolated to minimize the potential blast radius.
- Adequately tested.

Memory safety alone does not make software secure, and the absence of known vulnerabilities does not establish their
absence.

This software has not undergone an independent security audit, and I have no intention of personally financing one.
Anyone interested in conducting an independent audit is free to do so.

Use this software at your own discretion.

While maintainers and contributors are expected to exercise reasonable engineering diligence, neither the author nor any
contributor or maintainer provides warranties or accepts liability for data loss, security breaches, service
interruptions, or other damages arising from its use, as set forth in The Unlicense.

## License

This project is released under [The Unlicense](./COPYING.md) and dedicated to the public domain to the fullest extent
permitted by law.

Individuals and organizations alike are free to use, study, modify, distribute, commercialize, and build upon this
software without seeking permission from its authors.

No royalties. No attribution requirements. No reciprocal licensing obligations. No ideological conditions.

You do not need to agree with me to use my software, and I do not need to agree with you to give it away.

Freedom of software does not imply compulsory association. The project's Code of Ethics governs upstream collaboration,
not your use of the software.

I believe software freedom should be unconditional, rather than contingent upon a lengthy set of obligations imposed by
its original authors.

**Free as in freedom. Free as in beer. Free as in mind your own business.**
