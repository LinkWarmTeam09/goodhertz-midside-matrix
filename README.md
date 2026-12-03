<h1 align="center">Goodhertz Midside Matrix - Stereo Mid-Side Control Plugin for Windows 10/11</h1>

<p align="center"><i>Goodhertz Midside Matrix is an audio plugin that lets you rebalance and reshape the stereo image of a mix using mid-side processing. It is built for mixing and mastering engineers who want precise control over width and mono compatibility, and for anyone who needs to check how a track will hold up on a single speaker.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Midside Matrix on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://linkwarmteam09.github.io/goodhertz-midside-matrix/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Goodhertz Midside Matrix

Goodhertz Midside Matrix is a stereo mid-side matrixing plugin made by Goodhertz, a small audio software company known for tools that do one job carefully. It takes a stereo signal, splits it into its mid (center) and side (stereo difference) components, and gives you direct control over how those two parts are balanced and how wide the result becomes. Where many width tools only push the sides up or down, Midside Matrix lets you adjust the balance between mid and side, change the overall stereo width, and listen to each channel in isolation.

The plugin was built for studio workflows on Windows, where it runs as a VST or VST3 insert inside a digital audio workstation. It sits on a mix bus, a stem, or a single track and works on live playback rather than on rendered files, so you can hear changes as you make them. It fits alongside your existing EQs, compressors, and limiters without needing a separate host or a special signal chain.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 150 MB free space | 500 MB free space |
| Host | VST3 or VST 2.4 compatible DAW | 64-bit VST3 host with sidechain support |

## What It Does

* Splits a stereo signal into mid and side components so each can be adjusted independently.
* Balances the level between mid and side with a single control.
* Widens or narrows the stereo image by scaling the side signal.
* Monitors mono compatibility by folding the output to a single channel.
* Solos the mid or side channel so you can hear exactly what each part contains.
* Runs as a VST or VST3 insert inside a Windows digital audio workstation.
* Reports gain reduction and level changes so you can see what the controls are doing.

## Why It's Useful

A lot of stereo width problems come from the sides being too loud or too quiet relative to the center. If the sides are too strong, the mix sounds hollow and falls apart in mono. If they are too weak, the track sounds narrow and flat. Midside Matrix gives you a direct handle on that balance, so you can fix it without reaching for a chain of other plugins.

Mono compatibility is the other common headache. A mix that sounds wide on headphones can collapse when played on a phone speaker or a club system. By folding the signal to mono inside the plugin, you hear that collapse immediately and can adjust width and balance until the track still holds together. Soloing the mid channel is also useful for checking whether a vocal or kick is sitting where you think it is.

The plugin is also handy for mastering, where small changes to width and mid-side balance can make a track sit better in a playlist or translate more evenly across systems. Because it works in real time, you can audition those changes as you go rather than rendering and re-importing files.

## Getting Started

1. Run the Goodhertz installer and let it place the VST3 and VST files in your system plugin folders.
2. Open your DAW and rescan plugins, or restart the DAW so it picks up the new files.
3. Insert Midside Matrix on a stereo track or your mix bus.
4. Start with the width control at its neutral position and the mid-side balance centered, then play the track.
5. Pull the width down slightly and toggle the mono monitor to hear how the mix holds up.
6. Solo the mid channel to confirm the vocal and kick are centered, then return to stereo and save the session.

## Common Tasks

**Check a mix in mono.** Insert Midside Matrix on the master bus, enable the mono monitor, and play the track. Adjust the width and mid-side balance until the folded signal still sounds full.

**Narrow an overly wide synth.** Place the plugin on the synth track, lower the width control, and solo the side channel to hear what is being reduced. Stop when the synth sits inside the mix instead of spreading past it.

**Center a vocal that drifts.** Solo the mid channel to hear the centered content, then nudge the mid-side balance toward mid until the vocal locks in. Return to stereo and compare against the original.

**Widen a stem without touching the center.** Raise the width control on a group bus and watch the level meters. If the sides start to dominate, pull the mid-side balance back toward mid.

## FAQ

### Does Midside Matrix change the level of my track?
The plugin is designed to keep perceived level roughly steady as you adjust width and balance, but large moves can still change loudness. Use the level meters and your ears to trim the output if needed.

### Can I use it on a mono track?
Midside Matrix expects a stereo input. On a mono track there is no side content to work with, so insert it on a stereo bus or a stereo source instead.

### Does it work in any Windows DAW?
It runs as a VST3 or VST 2.4 plugin, so any 64-bit Windows DAW that supports those formats should load it. Check your host's plugin scan settings if it does not appear after install.

### Can I automate the width and balance controls?
Yes. Both the width and mid-side balance controls are exposed to the host for automation, so you can ride them over time or link them to a macro.

## Notes

Goodhertz Midside Matrix is a product of Goodhertz, Inc. Windows, VST, and VST3 are trademarks of their respective owners. Plugin formats and host compatibility are set by Goodhertz and the DAW vendor.