<h1 align="center">Freeplay AI - LLM Prompt Evaluation and Debugging Platform for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Freeplay AI - prompt evaluation, regression test suites, human review workflows, trace analysis</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Freeplay AI on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://jennifersantoso.github.io/freeplay-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A senior AI engineer at a mid-sized SaaS company, two years with Freeplay AI, responsible for the LLM features behind a customer support assistant and an internal research copilot. Most days are spent comparing prompt versions against real traffic.

## Opening question

> Q: What does a typical day with Freeplay AI actually look like?
​
The morning starts in the trace view, filtering last night's sessions by a thumbs-down review label. If a pattern shows up across a dozen traces, the engineer forks the prompt, replays those exact sessions against the new version in a comparison run, and only then pushes it to staging. Most days end inside the regression suite.

## On the workflow

> Q: How do you start a new project in Freeplay AI?
​
Create the project, point the SDK at it with an environment key, and let production traffic flow in for a day before touching anything. The first valuable step is tagging real traces into a dataset. Building a test suite from synthetic prompts tells you almost nothing about how the app behaves under real users.
​
> Q: What happens in the middle of a working session?

It is usually a loop between the prompt editor and the comparison view. Fork a prompt, change three lines, run it against the saved dataset, then read the diff side by side. When scores disagree with the engineer's gut, the human review queue settles it. Labelling twenty traces by hand is tedious but stops bad changes early.

> Q: How do you wrap up and ship?

Every accepted prompt gets promoted with a commit message pointing at the dataset it passed. Before merge, the regression suite runs on the current traffic sample. The session export goes into the pull request so reviewers can see the before and after traces, not just a claim that it improved.

## Hot takes

| Topic | Hot take |
|---|---|
| Regression suites | worth learning early |
| Human review | underrated but unavoidable |
| Prompt versioning | commit messages matter more than branch names |
| Synthetic data | fine for smoke tests, never for scoring |
| Trace sampling | keep every failure, sample the rest |

## Closing question

> Q: What would you tell someone starting with Freeplay AI today?

Adopt one habit from day one: label every production trace you dislike with a review label. It feels like busywork for a week, then it quietly becomes your test dataset, your regression baseline and your argument in the next planning meeting.

## Notes

Freeplay AI is a product of its respective owner. Windows is a trademark of Microsoft Corporation. This page is an independent write-up and is not affiliated with or endorsed by either company.

<!-- m:566c0a8f92 -->

