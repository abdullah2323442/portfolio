use content::*;
use maud::{html, Markup, PreEscaped, DOCTYPE};

const TAGLINE: &str = "Building software that actually ships.";

struct Page<'a> {
    file: &'a str,
    title: &'a str,
    description: &'a str,
    body_class: &'a str,
}

const NAV: [(&str, &str); 4] = [
    ("./", "Home"),
    ("portfolio.html", "Case studies"),
    ("paper-portfolio.html", "Gazette"),
    ("contact.html", "Contact"),
];

pub fn all(version: &str) -> Vec<(&'static str, String)> {
    vec![
        ("index.html", home(version).into_string()),
        ("portfolio.html", case_studies(version).into_string()),
        ("contact.html", contact(version).into_string()),
        ("paper-portfolio.html", gazette(version).into_string()),
        ("404.html", not_found(version).into_string()),
    ]
}

pub fn sitemap() -> String {
    let urls: String = ["", "portfolio.html", "paper-portfolio.html", "contact.html"]
        .iter()
        .map(|p| format!("<url><loc>{SITE}{p}</loc></url>"))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{urls}</urlset>"#
    )
}

fn paint(p: &Project) -> String {
    let [r, g, b] = p.color;
    format!("--paint: rgb({r} {g} {b})")
}

fn layout(page: Page, version: &str, main: Markup) -> Markup {
    let url = format!("{SITE}{}", if page.file == "./" { "" } else { page.file });
    let person = format!(
        r#"{{"@context":"https://schema.org","@type":"Person","name":"{FULL_NAME}","jobTitle":"Software engineer","url":"{SITE}","email":"mailto:{EMAIL}","image":"{SITE}profile.png","address":{{"@type":"PostalAddress","addressLocality":"Chattogram","addressCountry":"BD"}},"sameAs":["{GITHUB}"],"knowsAbout":["Laravel","PHP","React","Rust"]}}"#
    );
    // Applies a saved choice before the first paint, so the page never flashes.
    let theme = "try{var t=localStorage.getItem('theme');if(t)document.documentElement.dataset.theme=t}catch(e){}";
    let start = format!(
        r#"import init from "./assets/port.js?v={version}";init({{module_or_path:new URL("assets/port_bg.wasm?v={version}",document.baseURI)}}).catch(e=>console.warn("The 3D view could not start; the page works without it.",e));"#
    );
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                @if page.file == "404.html" {
                    base href="/portfolio/";
                    meta name="robots" content="noindex";
                }
                title { (page.title) }
                meta name="description" content=(page.description);
                meta name="theme-color" content="#cfe2e7" media="(prefers-color-scheme: light)";
                meta name="theme-color" content="#0a1c28" media="(prefers-color-scheme: dark)";
                meta property="og:type" content="website";
                meta property="og:title" content=(page.title);
                meta property="og:description" content=(page.description);
                meta property="og:url" content=(url);
                meta property="og:image" content={ (SITE) "og.jpg" };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content="A 3D container port. Each stack of containers is one of Abdullah's projects.";
                meta name="twitter:card" content="summary_large_image";
                link rel="canonical" href=(url);
                link rel="icon" href="favicon.svg" type="image/svg+xml";
                link rel="preload" href="fonts/sofia-xcond.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ "assets/style.css?v=" (version) };
                script { (PreEscaped(theme)) }
                script type="application/ld+json" { (PreEscaped(person)) }
            }
            body class=(page.body_class) {
                a.skip href={ (if page.file == "./" { "" } else { page.file }) "#main" } { "Skip to content" }
                header.bar {
                    a.name href="./" { (NAME) }
                    nav aria-label="Main" {
                        @for (href, label) in NAV {
                            a href=(href) aria-current=[(href == page.file).then_some("page")] { (label) }
                        }
                    }
                    @if page.file == "./" {
                        button #pause .switch type="button" aria-label="Pause the animation" hidden { "Pause" }
                    }
                    button #theme .switch type="button" hidden { "Night" }
                }
                main #main tabindex="-1" { (main) }
                footer.foot {
                    p { (FULL_NAME) ", Chattogram, Bangladesh" }
                    p {
                        a href={ "mailto:" (EMAIL) } { "Email" }
                        a href=(GITHUB) { "GitHub" }
                        a href=(SOURCE) { "Source of this site" }
                    }
                }
                script type="module" { (PreEscaped(start)) }
            }
        }
    }
}

fn repo_link(p: &Project) -> Markup {
    html! {
        @if let Some(repo) = p.repo {
            a href=(repo) { "Code on GitHub" span.quiet-label { " for " (p.name) } }
        }
    }
}

fn home(version: &str) -> Markup {
    let mut container = 0;
    layout(
        Page {
            file: "./",
            title: "Abdullah Jobayer, software engineer",
            description: "Laravel and full-stack engineer in Chattogram, Bangladesh. Explore five real systems as a 3D container port, built in Rust.",
            body_class: "home",
        },
        version,
        html! {
            div.port {
                div.view aria-hidden="true" { canvas #port {} }
                section #top .hero {
                    h1 { (TAGLINE) }
                    p.lead {
                        "I’m Abdullah Jobayer, a software engineer in Chattogram, Bangladesh’s main port city. "
                        "So this is a port: each stack is a system I built, and each container is a working part of it."
                    }
                    p.actions {
                        a.button href="#pharmacore" { "See the projects" }
                        a.button.plain href="contact.html" { "Contact me" }
                    }
                }
                // Links to the old page used this anchor.
                div #projects {}
                @for p in PROJECTS {
                    section.stop id=(p.id) style=(paint(p)) aria-labelledby={ (p.id) "-title" } {
                        div.panel {
                            h2.plate id={ (p.id) "-title" } { (p.name) }
                            div.inside {
                                p.kind { (p.kind) }
                                p { (p.summary) }
                                div.modules {
                                    @for (i, m) in p.modules.iter().enumerate() {
                                        details id={ (p.id) "-" (i) } name=(p.id) data-container=({ container += 1; container - 1 }) {
                                            summary { (m.name) }
                                            p { (m.detail) }
                                        }
                                    }
                                }
                                p.links {
                                    a href={ "portfolio.html#" (p.id) } { "Case study" span.quiet-label { " of " (p.name) } }
                                    (repo_link(p))
                                }
                            }
                        }
                    }
                }
            }
            div.ground {
                section.about aria-labelledby="about" {
                    div.portrait { img src="portrait.webp" width="760" height="771" loading="lazy" alt="Abdullah Jobayer, wearing round glasses and a maroon shirt."; }
                    div.prose {
                        h2 #about { "I like software that people lean on every day" }
                        p { "Most of my work is business systems in Laravel: orders, stock, accounts, approvals. If they’re wrong, someone loses money or a customer goes home without their medicine. That shapes how I build." }
                        p { "Rules live on the server, not in the screen. Money is counted in whole units. A ledger is corrected, never rewritten. When the internet drops, work carries on and syncs once." }
                        p { "I’m studying for my degree in Chattogram alongside this work." }
                        p { "I also say plainly what a system doesn’t do. Every case study here states its limits." }
                    }
                }
                section.skills aria-labelledby="skills" {
                    h2 #skills { "What I work with" }
                    dl {
                        @for (group, items) in SKILLS {
                            div { dt { (group) } dd { (items.join(", ")) } }
                        }
                    }
                }
                section.made aria-labelledby="made" {
                    div {
                        h2 #made { "How this site is made" }
                        p {
                            "The port is drawn live in your browser by a small renderer written in Rust and compiled to WebAssembly. There’s no game engine and no 3D library. "
                            "The pages come from a Rust generator, and the names on the containers come from the same data as the text."
                        }
                        p { a href=(SOURCE) { "Read the source" } }
                    }
                }
                section.closing aria-labelledby="contact" {
                    h2 #contact { "Have something that needs to ship?" }
                    p { "I’m open to freelance, contract and full-time work, on site or remote." }
                    p.actions {
                        a.button href={ "mailto:" (EMAIL) } { "Email me" }
                        a.button.plain href="contact.html" { "All contact details" }
                    }
                }
            }
        },
    )
}

fn case_studies(version: &str) -> Markup {
    layout(
        Page {
            file: "portfolio.html",
            title: "Case studies by Abdullah Jobayer",
            description: "How five systems work inside: PharmaCore, a multi-sector commerce platform, thesis management, plant disease detection and InkByte.",
            body_class: "",
        },
        version,
        html! {
            div.page {
                div.intro {
                    h1 { "Case studies" }
                    p.lead { "What each system does, how one important job runs from start to finish, and where its limits are." }
                    ul.jump {
                        @for p in PROJECTS { li style=(paint(p)) { a href={ "#" (p.id) } { (p.name) } } }
                    }
                }
                @for p in PROJECTS {
                    article.study id=(p.id) style=(paint(p)) {
                        h2.plate { (p.name) }
                        div.columns {
                            div {
                                p.lead { (p.summary) }
                                h3 { (p.flow_title) }
                                ol { @for step in p.flow { li { (step) } } }
                            }
                            div {
                                h3 { "What’s inside" }
                                dl { @for m in p.modules { dt { (m.name) } dd { (m.detail) } } }
                            }
                        }
                        dl.facts {
                            div { dt { "Scope" } dd { (p.scope) } }
                            div { dt { "Built with" } dd { (p.stack.join(", ")) } }
                            @if p.repo.is_some() { div { dt { "Code" } dd { (repo_link(p)) } } }
                        }
                    }
                }
            }
        },
    )
}

fn contact(version: &str) -> Markup {
    layout(
        Page {
            file: "contact.html",
            title: "Contact Abdullah Jobayer",
            description: "Hire Abdullah Jobayer for Laravel and full-stack work. Email, phone and WhatsApp details.",
            body_class: "",
        },
        version,
        html! {
            div.page {
                div.intro {
                    h1 { "Let’s talk about your project" }
                    p.lead { "I’m open to freelance, contract and full-time work. Email is best, and I usually answer within a day." }
                }
                dl.reach {
                    div { dt { "Email" } dd { a href={ "mailto:" (EMAIL) } { (EMAIL) } } }
                    div { dt { "Phone" } dd { a href=(PHONE_URI) { (PHONE) } a href=(WHATSAPP) { "Message on WhatsApp" } } }
                    div { dt { "GitHub" } dd { a href=(GITHUB) { "abdullah2323442" } } }
                    div { dt { "Location" } dd { "Chattogram, Bangladesh (GMT+6). Remote work is welcome." } }
                }
                section.services aria-labelledby="help" {
                    h2 #help { "What I can help with" }
                    @for (title, text) in SERVICES {
                        div { h3 { (title) } p { (text) } }
                    }
                }
            }
        },
    )
}

fn gazette(version: &str) -> Markup {
    let (first, rest) = PROJECTS.split_first().expect("there are projects");
    layout(
        Page {
            file: "paper-portfolio.html",
            title: "The Engineering Gazette, by Abdullah Jobayer",
            description: "Abdullah Jobayer’s portfolio as a printable newspaper.",
            body_class: "press",
        },
        version,
        html! {
            div.gazette {
                header.masthead {
                    h1 { "The Engineering Gazette" }
                    p { span { "Chattogram, Bangladesh" } span { "The work of " (FULL_NAME) } span { "Printable edition" } }
                }
                article.front {
                    h2 { "Pharmacy retires its paper notebook" }
                    p.deck { (first.summary) }
                    div.text {
                        @for m in first.modules { p { b { (m.name) ". " } (m.detail) } }
                        p { (first.scope) }
                    }
                }
                div.stories {
                    @for p in rest {
                        article {
                            h2 { (p.name) }
                            p.deck { (p.summary) }
                            @for m in p.modules.iter().take(3) { p { b { (m.name) ". " } (m.detail) } }
                            p { (p.scope) }
                        }
                    }
                }
                aside.notices {
                    div {
                        h2 { "Skills" }
                        @for (group, items) in SKILLS { p { b { (group) ". " } (items.join(", ")) "." } }
                    }
                    div {
                        h2 { "Situations wanted" }
                        p { "Software engineer seeks freelance, contract or full-time work, on site or remote." }
                        p { a href={ "mailto:" (EMAIL) } { (EMAIL) } }
                        p { a href=(PHONE_URI) { (PHONE) } }
                        p { a href=(GITHUB) { "github.com/abdullah2323442" } }
                    }
                }
            }
        },
    )
}

fn not_found(version: &str) -> Markup {
    layout(
        Page { file: "404.html", title: "Page not found", description: "This page does not exist.", body_class: "" },
        version,
        html! {
            div.page {
                div.intro {
                    h1 { "This container isn’t in the yard" }
                    p.lead { "The page you followed doesn’t exist or has moved." }
                    p.actions { a.button href="./" { "Go to the home page" } }
                }
            }
        },
    )
}
