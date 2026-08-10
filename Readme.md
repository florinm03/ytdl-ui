# YTDL-UI

> "Why pull in 200MB of node_modules when you can compile down to a single bare-metal binary and render HTML over the wire?"

Minimal UI for searching and downloading via yt-dlp. (Only for content you legally own, obviously...) Built with the holy trinity of web performance: **Axum**, **htmx**, and **Askama**. It delivers 100% Rust-native performance without the bloat of modern npm dependency hell.

---
## The Stack of the Gods

* **Axum** — Eradicating runtime overhead with Tokio's hyper-async ecosystem.
* **htmx** — React and Vue are legacy tech. Locality of Behavior (LoB) over WebSocket/HTTP swaps.
* **Askama** — Type-safe, compiled HTML templates. If your HTML fails to compile, your build fails. *As it should be.*
* **Bulma** — Pure CSS. Zero JavaScript runtime bloat.
* **yt-dlp** — The engine under the hood.

## Sovereign Setup Protocol

Retrieve static assets locally to ensure zero third-party CDN pingbacks or external network reliance:

```bash
# Provision htmx
curl -o static/htmx.min.js [https://cdn.jsdelivr.net/npm/htmx.org@2.0.10/dist/htmx.min.js](https://cdn.jsdelivr.net/npm/htmx.org@2.0.10/dist/htmx.min.js)

# Provision Bulma CSS
curl -o static/bulma.min.css [https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css](https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css)
```

