<h1 align="center">Openllmetry - LLM Observability for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7c3aed?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Openllmetry, OpenTelemetry for LLMs, trace export, Windows observability</i></p>

<p align="center"><img src="./assets/cover.png" alt="Openllmetry on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Launch the Installer</h2>

<p align="center">
  <a href="https://julia-cox.github.io/openllmetry/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A platform engineer at a small SaaS company, working on Windows 11, has run Openllmetry for roughly eighteen months. They instrument internal LLM assistants and chat features, then forward traces to a hosted backend for debugging and cost review.

## Opening question

> Q: Walk me through an ordinary Tuesday with Openllmetry.
​
Most mornings start with the trace list in the Openllmetry dashboard, filtered to yesterday's chat assistant. The engineer scans for slow spans and token-heavy prompts, then drills into one trace to see which LLM call bloated the bill. It is a quick triage habit before standup.

## On the workflow

> Q: How do you start a new project with it?

Copy the init snippet from the Openllmetry docs into the app's entry point, set the exporter endpoint, and point it at the collector. On Windows the local collector runs as a service, so a fresh project is mostly confirming the API key and checking the first span lands in the trace view.

> Q: What does the middle of a session look like?
​
Sessions are mostly watching the live trace stream while reproducing a bug. The engineer tags a trace with a session ID, replays the failing prompt, and compares spans side by side. If something looks off, the span detail panel shows model, token counts, and latency without touching the app logs.

> Q: And when you are wrapping up or handing off?

Before heading out, export the filtered trace set as JSON for the ticket, then snapshot the metrics panel for weekly token spend. Handoffs go smoother when the collector config is checked in, so a teammate can rerun the same export on their machine.

## Hot takes

| Topic | Hot take |
|---|---|
| Span attributes | worth learning early |
| Prompt logging | trim it, less is more |
| Collector config | keep it in version control |
| Sampling | best kept at defaults |
| Dashboards | one panel per assistant, no more |

## Closing question

> Q: What would you tell someone starting with Openllmetry today?

Set a consistent service name and environment tag on every instrumented app from day one. That single habit makes filtering traces, comparing environments, and exporting metrics painless six months later, when the dashboards actually matter.

## Notes

Openllmetry is an open source project. OpenTelemetry is a trademark of the Linux Foundation. Backend names mentioned are trademarks of their respective owners.

<!-- m:b14e8c53dc -->
