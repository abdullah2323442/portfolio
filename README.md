# Abdullah Jobayer's portfolio

**Live: https://abdullah2323442.github.io/portfolio/**

![Abdullah Jobayer’s name in large letters across a portrait photo](static/og.jpg)

It opens with a portrait made of particles. Then a green Chattogram auto-rickshaw drives you through my story, from before dawn in 2021 to golden light today, while a garden opens beside the road. The first stop is Premier University. The door opens onto a classroom, where eight subjects are acted out in the air: a loop lays a pyramid of blocks, bars sort themselves, packets take three ways through a network. Later he goes back to class at Skill Zone, for networks. Each project has its own stop too, in the order they were built: a giant ink bottle, a leaf, a campus gate, a bottle of pills and a market stall, and inside each one its story is acted out. He also stops at the two companies I have worked for, walks in through the door and helps the people there: PCs get new memory and a new power supply, a printer lets go of its paper, a laptop gets a battery, somebody new gets a laptop, a network cable is replaced, an account is unlocked and an access point goes on the wall. A list beside the picture ticks off each job. At the end he parks, gets out with his toolbox and fits a new graphics card in his own PC and sits down to write code. Scroll to drive, or let it drive itself. Tap to plant flowers.

After the ride, about 60,000 particles rebuild themselves for every project. Each project then tells the same story more slowly, step by step, with the app’s screens in the scene:

- **PharmaCore:** a pharmacist lists what is running out, the list becomes one invoice for each supplier, the goods are counted in and paid for, and work goes on when the internet drops.
- **Thesis:** groups get a supervisor by lottery, meet, upload a report, get it back with corrections, and see it approved.
- **Plant disease:** a gardener photographs a sick leaf, the disease gets a name, and she treats the plant.
- **Commerce:** at a market stall, four rules settle one price, a Bangla word finds the right box, the last one is sold once, bids stay sealed, and a payment counts once.
- **InkByte:** a writer publishes a post, two readers find it, like it and talk about it, and the page switches to French.

The names and numbers on those screens are examples.

Everything is Rust. There is no JavaScript framework and no 3D library.

| Crate | What it does |
| --- | --- |
| `crates/content` | Every fact and colour on the site. |
| `crates/site` | Writes the HTML, checks every link, and serves the result locally. |
| `crates/engine` | The ride, the project stories, the particles and the stretching headlines: WebGL2 from WebAssembly. |

## Run it

You need [Rust](https://rustup.rs). Nothing else.

```
cargo run -p site -- serve
```

Then open http://127.0.0.1:8080/portfolio/.

## Change it

- **Words, projects and colours:** `crates/content/src/lib.rs`. A test checks that text stays readable on every background.
- **Shapes:** `crates/engine/src/shapes.rs`. Each one is a short function that places points. Add its name to `NAMES`, then use it in a project.
- **The ride:** its chapters and their light are `CHAPTERS` in `crates/content/src/lib.rs`. Models are built from code in `models.rs`; the road, planting and cameras are in `ride.rs`. The driver’s walk, repair and cheer are poses in `figure.rs`. He is sculpted in `person.rs`.
- **A project’s story:** its steps are the `story` of a project in `crates/content/src/lib.rs`. Who does what, and the cameras, are in `tale.rs`; what the screens show is drawn in `app.rs`; the furniture is in `props.rs`.
- **A class:** its subjects are the `jobs` of a chapter listed in `CLASSES`, and each one has a function in `lesson.rs` that builds its model. `SCENES`, next to it, says which chapter shows a class and which one shows a project’s story. What the board says is in `app.rs`.
- **The logos:** `static/logos.webp` holds the logos of Premier University, Ha-Meem Group, Skill Zone and Midas Safety, taken from their own websites and shown unchanged in front of their buildings. They belong to those organisations and only say where I have studied and worked. The chapters with a building he visits are listed in `VISITS` in `crates/content/src/lib.rs`.
- **The portrait:** `static/portrait.webp` is the photo and `crates/engine/src/portrait.gray` holds its dots, a 240 by 240 grid with one byte per point: 0 for background, brightness in the low 7 bits, and the top bit for the shirt. Change both together so they line up. The photo is `static/profile.png` relit with an image editor, with the skin tone matched back to the original.

## How the ride works

There are no model files, and the only pictures are the four logos. The rickshaw, buildings, computers and plants are generated when the page starts, and thousands of flowers share a few small meshes. Shading is printed as dots that grow where the light falls. Only the part of the garden near the camera is drawn, into a picture of limited size, so large screens stay smooth.

The driver is sculpted from distance functions, the way clay is: soft shapes melt into each other, and `sculpt.rs` lays a net of triangles over the result. His beard, glasses and shirt follow the portrait at the top of the page.

The project stories use the same people and light on a small stage. Their screens are painted on a canvas in the page’s own fonts, and only when something on them changes.

## How the particles work

Every shape is built once and kept on the GPU. A frame is a single draw call that blends each particle between the shape being left and the one being formed, so the processor has almost nothing to do. Where two sections meet, a particle takes the colours of the side it is on.

## Publishing

Pushing to `main` runs `.github/workflows/site.yml`, which checks formatting, lints, tests, builds, checks every link and then publishes to GitHub Pages. If any step fails, the site that is already live stays up.

In the repository settings, **Pages > Source** must be **GitHub Actions**.

## Without 3D

The page is plain HTML first. Without scripts or WebGL 2 it keeps its colours, text and a still portrait. Reduced-motion settings are respected, and the animation can be paused.

The fonts are [Anybody](static/fonts/OFL-Anybody.txt) and [Sofia Sans](static/fonts/OFL-SofiaSans.txt), under the SIL Open Font License.
