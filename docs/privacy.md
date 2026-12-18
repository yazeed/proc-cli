---
layout: page
title: Privacy
description: "proc-cli collects nothing: it runs on your machine, never connects to the network and keeps no record. What this website and the places you install from see."
permalink: /privacy
---

proc-cli collects nothing about you. Last changed 17 December 2026.

## proc-cli and its agent skill

proc-cli runs on your own machine. It reads what your system already shows about processes and ports (names, PIDs, users, command lines, ports, open files) and prints it in your terminal. It never connects to the network, sends nothing anywhere and keeps no record of what it saw. The only files it writes are its manual pages, when you ask with `proc manpage --dir`.

The [agent skill](/skill) is text that tells an agent, such as Claude Code, how to use proc-cli. It contains no code and sends nothing. What an agent does with proc-cli's output is up to the agent and the company that runs it, under their privacy policy (for Claude, [Anthropic's](https://www.anthropic.com/legal/privacy)).

## Installing it

Each place you install from (crates.io, npm, PyPI, Homebrew, Docker Hub, GitHub's release page, this site's apt repository and the others on the [install page](/install)) is run by its own service, which sees your download as it sees any other, under its own privacy policy. The npm package downloads proc-cli from GitHub's release page when you install it.

## This website

proc-cli.com has no analytics, tracking, ads or cookies, and stores nothing in your browser.

- It is hosted by GitHub Pages, which logs each visitor's IP address for security, as [GitHub explains](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages#data-collection) under the [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).
- Its fonts come from Google Fonts, so your browser asks Google for them, under [Google's privacy policy](https://policies.google.com/privacy).

## Questions

Ask on [GitHub](https://github.com/yazeed/proc-cli/issues).
