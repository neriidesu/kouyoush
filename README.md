<h1 align=center>kouyouSH</h1>

<div align=center>

![GitHub last commit](https://img.shields.io/github/last-commit/neriidesu/kouyoush?style=for-the-badge&labelColor=1E2326&color=A7C080) ![GitHub Repo stars](https://img.shields.io/github/stars/neriidesu/kouyoush?style=for-the-badge&labelColor=1E2326&color=D699B6) ![GitHub repo size](https://img.shields.io/github/repo-size/neriidesu/kouyoush?style=for-the-badge&labelColor=1E2326&color=E69875)

### highly opinionated shell built with [*amane*](https://github.com/MystiaFin/amane) for umbriel

</div>

> [!NOTE]
> this shell does not work with the base version of amane as of november 2026, due to using features not implemented on the main branch. Notably, it uses AstroJr0's tray implementation as well as external crates.

---

## What is it?
kouyouSH or 紅葉sh is a highly opinionated shell, made as a successor to nerii-shell. It is built with [amane](https://github.com/MystiaFin/amane) in rust for [umbriel](https://noctalia.dev/umbriel). The initial backed for some components were referenced from [suzuha](https://github.com/MystiaFin/suzuha).
## What is it not?
kouyouSH is **not** a drop-in replacement for major shells like noctalia. For one, it only works with umbriel, and will always only work with umbriel, unless I switch to a different compositor. I am aiming to make it slightly more customizable than nerii-shell was, but that will come after I make it work for me.

## Features
- Top bar with widgets for common stuff like workspaces, media, clock, audio, etc
- Fully* featured IPC
- Matugen-powered themes
- Wallpaper selector
- Notification daemon
- Control center useful stuff**
- Launcher with calculator and other useful stuff**

*fully enough **i think it's useful

# Installation

TBA

# Thanks
- [MystiaFin](https://github.com/MystiaFin) who made amane and the suzuha shell.
- [liixini](https://github.com/liixini) who helped me integrate skwd-paper.