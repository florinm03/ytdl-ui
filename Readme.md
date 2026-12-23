# YTDL-UI

> "Why pull in 200MB of node_modules when you can compile down to a single bare-metal binary and render HTML over the wire?"

Minimal UI for searching and downloading via yt-dlp. (Only for content you legally own, obviously...) Built with the holy trinity of web performance: **Axum**, **htmx**, and **Askama**. It delivers 100% Rust-native performance without the bloat of modern npm dependency hell.

![Homepage](pictures/Home.png)

---

## The Stack

- **Axum** — Eradicating runtime overhead with Tokio's hyper-async ecosystem.
- **htmx** — React and Vue are legacy tech. Locality of Behavior (LoB) over WebSocket/HTTP swaps.
- **Askama** — Type-safe, compiled HTML templates. If your HTML fails to compile, your build fails. _As it should be._
- **Bulma** — Pure CSS. Zero JavaScript runtime bloat.
- **yt-dlp** — The engine under the hood.

## Setup

```bash
make up
```
