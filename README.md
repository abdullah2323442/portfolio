# Abdullah Jobayer's portfolio

**Live: https://abdullah2323442.github.io/portfolio/**

![A 3D container port at the quay, with a stack of labelled containers for each project](static/og.jpg)

Chattogram is a port city, so the portfolio is a port. Each stack of containers is a system, and each container is a module inside it. Click one and it slides out and explains itself.

Everything is Rust: the content, the page generator, the 3D renderer and the local server.

| Crate | What it does |
| --- | --- |
| `crates/content` | Every fact on the site. The pages and the painted containers both read it. |
| `crates/site` | Writes the HTML pages, checks every link, and serves the result locally. |
| `crates/port` | The 3D port: a WebGL2 renderer compiled to WebAssembly, about 110 KB. |

## Run it

You need [Rust](https://rustup.rs). Nothing else.

```
cargo run -p site -- serve
```

Then open http://127.0.0.1:8080/portfolio/.

## Change the content

Edit `crates/content/src/lib.rs`. A new project gets its own stack, camera stop and case study automatically. Module names must fit on a container, and a test checks that they do.

## Publishing

Pushing to `main` runs `.github/workflows/site.yml`, which checks formatting, lints, tests, builds, checks every link and then publishes to GitHub Pages. If any step fails, the site that is already live stays up.

In the repository settings, **Pages > Source** must be **GitHub Actions**.

## Without 3D

The pages are plain HTML first. Without JavaScript or WebGL 2, a still picture of the port takes the canvas's place and everything stays readable. Reduced-motion settings are respected.

The fonts are Sofia Sans, under the [SIL Open Font License](static/fonts/OFL.txt).
