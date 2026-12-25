use content::*;
use maud::{html, Markup, PreEscaped, DOCTYPE};

/// Addresses from earlier versions of the site, and where they lead now.
const MOVED: [(&str, &str); 3] =
    [("portfolio.html", "#projects"), ("contact.html", "#contact"), ("paper-portfolio.html", "#top")];

pub fn all(version: &str) -> Vec<(&'static str, String)> {
    let mut pages = vec![("index.html", home(version).into_string()), ("404.html", not_found(version).into_string())];
    pages.extend(MOVED.map(|(file, anchor)| (file, moved(anchor).into_string())));
    pages
}

pub fn sitemap() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>{SITE}</loc></url></urlset>"#
    )
}

fn moved(anchor: &str) -> Markup {
    let target = format!("./{anchor}");
    // Links to a project on the old page keep their place.
    let follow = format!("location.replace('./'+(location.hash||'{anchor}'))");
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                title { (NAME) }
                link rel="canonical" href=(SITE);
                script { (PreEscaped(follow)) }
                noscript { meta http-equiv="refresh" content={ "0; url=" (target) }; }
            }
            body { a href=(target) { "This page has moved" } }
        }
    }
}

fn colors(w: &World) -> String {
    let css = |[r, g, b]: Rgb| format!("rgb({r} {g} {b})");
    format!("--bg:{};--text:{};--hot:{}", css(w.bg), css(w.text), css(w.hot))
}

/// A headline split into letters, so each one can change width.
/// `ems` is the width of the longest line, so it can be set to fill the window.
fn kinetic(lines: &[&str], ems: f32) -> Markup {
    html! {
        span.quiet { (lines.join(" ")) }
        span.kinetic aria-hidden="true" style={ "--ems:" (ems) ";--lines:" (lines.len()) } {
            @for line in lines {
                span.line { @for c in line.chars() { i { @if c == ' ' { (PreEscaped("&nbsp;")) } @else { (c) } } } }
            }
        }
    }
}

fn head(title: &str, version: &str, more: Markup) -> Markup {
    let description = "Abdullah Jobayer works in enterprise IT in Chattogram, Bangladesh, and builds the software businesses run on: orders, stock, money and approvals.";
    let person = format!(
        r#"{{"@context":"https://schema.org","@type":"Person","name":"{FULL_NAME}","jobTitle":"Enterprise Support Agent","worksFor":{{"@type":"Organization","name":"Midas Safety Bangladesh"}},"alumniOf":{{"@type":"CollegeOrUniversity","name":"Premier University"}},"url":"{SITE}","email":"mailto:{EMAIL}","image":"{SITE}profile.png","address":{{"@type":"PostalAddress","addressLocality":"Chattogram","addressCountry":"BD"}},"sameAs":["{GITHUB}","{LINKEDIN}"],"knowsAbout":["IT support","Active Directory","Networking","Laravel","PHP","React"]}}"#
    );
    let [r, g, b] = HOME.bg;
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            (more)
            title { (title) }
            meta name="description" content=(description);
            meta name="theme-color" content={ "rgb(" (r) "," (g) "," (b) ")" };
            meta property="og:type" content="website";
            meta property="og:title" content=(title);
            meta property="og:description" content=(description);
            meta property="og:url" content=(SITE);
            meta property="og:image" content={ (SITE) "og.jpg" };
            meta property="og:image:width" content="1200";
            meta property="og:image:height" content="630";
            meta property="og:image:alt" content="Abdullah Jobayer’s name in large letters across a portrait photo.";
            meta name="twitter:card" content="summary_large_image";
            link rel="canonical" href=(SITE);
            link rel="icon" href="favicon.svg" type="image/svg+xml";
            link rel="preload" href="fonts/anybody.woff2" as="font" type="font/woff2" crossorigin;
            link rel="stylesheet" href={ "assets/style.css?v=" (version) };
            script type="application/ld+json" { (PreEscaped(person)) }
        }
    }
}

fn home(version: &str) -> Markup {
    let start = format!(
        r#"const start=()=>import("./assets/engine.js?v={version}").then(m=>m.default({{module_or_path:new URL("assets/engine_bg.wasm?v={version}",document.baseURI)}})).catch(e=>{{document.documentElement.classList.add("flat");const m=document.getElementById("menu");m.addEventListener("click",e=>e.target.closest("a")&&m.hidePopover());console.warn("The page continues without motion.",e)}});requestAnimationFrame(()=>setTimeout(start));"#
    );
    html! {
        (DOCTYPE)
        html lang="en" style=(colors(&HOME)) {
            (head("Abdullah Jobayer, IT support and software engineering", version, html! {}))
            body {
                a.skip href="#main" { "Skip to content" }
                canvas #stage aria-hidden="true" {}
                header.bar {
                    a #here href="#top" hidden {}
                    nav aria-label="Main" {
                        a href="#journey" { "Story" }
                        a href="#experience" { "Experience" }
                        @for p in PROJECTS { a.project href={ "#" (p.id) } { (p.short) } }
                        a.work href="#projects" { "Projects" }
                        a href="#about" { "About" }
                        a href="#contact" { "Contact" }
                    }
                    button #pause type="button" aria-label="Pause the animation" hidden { "Pause" }
                }
                (tabs())
                main #main tabindex="-1" {
                    section.world tabindex="-1" id="top" {
                        div.stop.poster.hero data-shape="portrait" {
                            h1 { (kinetic(&["Abdullah", "Jobayer"], 4.71)) }
                            div.copy {
                                p { "I work in enterprise IT in Chattogram, Bangladesh, and build the software businesses run on: orders, stock, money and approvals." }
                                p.actions {
                                    a.button href="#projects" { "See the work" }
                                    a.button.plain href={ "mailto:" (EMAIL) } { "Email me" }
                                }
                            }
                        }
                    }
                    (journey())
                    section.world tabindex="-1" id="experience" style=(colors(&WORK)) {
                        div.stop.beat.job data-shape="network" {
                            h2 { "By day, I keep the computers running" }
                            p { "I repair PCs and laptops, set up new ones, and manage the Active Directory accounts behind them. Switches, access points, VPN, printers and scanners are mine to look after, and so is the list of who has which machine." }
                            dl.jobs { @for (place, role) in JOBS { div { dt { (place) } dd { (role) } } } }
                        }
                        div.stop.beat.taught data-shape="pages" {
                            h2 { "Where I learned it" }
                            p { "Besides what you saw on the ride, I studied " (listed(SUBJECTS)) "." }
                            dl.jobs { @for (place, what) in SCHOOLS { div { dt { (place) } dd { (what) } } } }
                        }
                    }
                    div #projects { @for p in PROJECTS { (project(p)) } }
                    section.world tabindex="-1" id="about" {
                        div.stop.beat.about data-shape="portrait" {
                            h2 { "If it breaks, someone goes home without their medicine" }
                            p { "That’s the kind of software I work on, so I build for the bad day. Rules live on the server. Money is counted in whole units. A ledger is corrected, never rewritten. When the internet drops, work carries on." }
                            p { "I have a B.Sc. in Computer Science and Engineering from Premier University, and I’m preparing for the CCNA and MTCNA networking exams." }
                            dl.skills {
                                @for (group, items) in SKILLS { div { dt { (group) } dd { (items.join(", ")) } } }
                            }
                        }
                    }
                    section.world tabindex="-1" id="contact" {
                        div.stop.poster.closing data-shape="portrait" {
                            h2 { (kinetic(&["Let’s ship", "something"], 5.88)) }
                            div.copy {
                                p { "I’m open to freelance, contract and full-time work, on site or remote." }
                                ul.reach {
                                    li { a href={ "mailto:" (EMAIL) } { (EMAIL) } }
                                    li { a href=(WHATSAPP) { "WhatsApp" } a href=(PHONE_URI) { (PHONE) } }
                                    li { a href=(LINKEDIN) { "LinkedIn" } a href=(GITHUB) { "GitHub" } a href=(SOURCE) { "This site’s code" } }
                                }
                            }
                        }
                    }
                }
                @for p in PROJECTS { (inside(p)) }
                script type="module" { (PreEscaped(start)) }
            }
        }
    }
}

/// The ride through his story. With motion, the chapters share one window
/// while the page scrolls; without it, they simply follow each other.
fn journey() -> Markup {
    let css = |[r, g, b]: Rgb| format!("rgb({r} {g} {b})");
    html! {
        section.world.journey tabindex="-1" id="journey" aria-label="My story so far" style={ "--chapters:" (content::RIDE) } {
            div.window data-shape="rickshaw" {
                @for (i, c) in CHAPTERS.iter().enumerate() {
                    @let look = &c.look;
                    @let class = CLASSES.contains(&i);
                    article.chapter.class[class].many[!class && c.jobs.len() > 4] style={ "--bg:" (css(look.sky)) ";--haze:" (css(look.haze)) ";--text:" (css(look.text)) } {
                        p.when { (c.when) }
                        h2 { (c.title) }
                        p { (c.text) }
                        @if !c.jobs.is_empty() {
                            // The ride marks which one he is at, and which are done.
                            ol.jobs aria-label=(match i { 1..=3 | 5 | 8 => "How it works", _ if class => "What I learn there", _ => "What needs fixing" }) {
                                @for j in c.jobs {
                                    li { span.problem { (j.problem) } span.fixed { (j.fixed) } }
                                }
                            }
                        }
                    }
                }
                div.wheel {
                    button.button.drive #drive type="button" hidden { "Drive for me" }
                    p { "Scroll to drive. Tap to plant flowers." }
                }
            }
        }
    }
}

/// Subjects in a sentence: "a, b and c".
fn listed(subjects: &[&str]) -> String {
    let all: Vec<String> = subjects.iter().map(|s| s.to_lowercase()).collect();
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => all.concat(),
    }
}

/// The bar at the bottom of a phone, within reach of the thumb. Projects
/// opens a tray with a band for each one, in that project's colours.
fn tabs() -> Markup {
    let icon = |lines: &str| html! { svg viewBox="0 0 24 24" aria-hidden="true" { path d=(lines) {} } };
    let tab = |id: &str, name: &str, lines: &str| html! { a href={ "#" (id) } { (icon(lines)) (name) } };
    html! {
        div #menu popover="auto" role="dialog" aria-label="Projects" tabindex="-1" {
            nav aria-label="Projects" {
                @for (i, p) in PROJECTS.iter().enumerate() {
                    a.band href={ "#" (p.id) } style={ (colors(&p.world)) ";--i:" (i) } { (p.short) }
                }
            }
        }
        nav.tabs #tabs aria-label="Sections" {
            (tab("journey", "Story", "M5 17H3V6h10l2 5h4l2 3v3h-2M9 17h6M3 11h12M5 17.5a2 2 0 1 0 4 0a2 2 0 1 0-4 0M15 17.5a2 2 0 1 0 4 0a2 2 0 1 0-4 0"))
            (tab("experience", "Experience", "M3 4h18v12H3zM8 20.5h8M12 16v4.500M8 10l3 3l5-6"))
            button type="button" popovertarget="menu" { (icon("M12 3L3 7.500l9 4.500l9-4.500zM3 12l9 4.500l9-4.500M3 16.500l9 4.500l9-4.500")) "Projects" }
            (tab("about", "About", "M3 10a3.500 3.500 0 1 0 7 0a3.500 3.500 0 1 0-7 0M14 10a3.500 3.500 0 1 0 7 0a3.500 3.500 0 1 0-7 0M10 9.500q2-1.500 4 0M7 18q5 3 10 0"))
            (tab("contact", "Contact", "M3 4h18v13h-9l-5 4v-4H3zM8 10.500h8"))
        }
    }
}

fn project(p: &Project) -> Markup {
    html! {
        section.world tabindex="-1" id=(p.id) style=(colors(&p.world)) {
            div.stop.poster data-shape=(p.shape) {
                h2 { (kinetic(p.lines, p.ems)) }
                div.copy {
                    p { (p.summary) }
                    p.actions {
                        button.button type="button" popovertarget={ (p.id) "-inside" } { "What’s inside" span.quiet { " " (p.name) } }
                        @if let Some(repo) = p.repo { a.button.plain href=(repo) { "Code" span.quiet { " for " (p.name) } } }
                    }
                }
            }
            @if !p.story.is_empty() { (tale(p)) }
            @for b in p.beats {
                div.stop.beat data-shape=(b.shape) {
                    h3 { (b.title) }
                    p { (b.text) }
                }
            }
        }
    }
}

/// How a project works, step by step. Built like the ride: the steps share one
/// window while the page scrolls, and follow each other without motion.
fn tale(p: &Project) -> Markup {
    let steps = p.story.len();
    html! {
        div.journey.tale data-tale=(p.id) role="group" aria-label={ "How " (p.name) " works" } style={ "--chapters:" (steps as f32 * STEP) } {
            div.window data-shape=(p.shape) {
                @for s in p.story {
                    article.chapter {
                        p.when { (s.name) }
                        h3 { (s.title) }
                        p { (s.text) }
                    }
                }
                div.wheel {
                    button.button.drive type="button" hidden { "Play" }
                    span.dots aria-hidden="true" { @for _ in 0..steps { i {} } }
                }
            }
        }
    }
}

/// Everything else about a project, in a panel that slides over the page.
fn inside(p: &Project) -> Markup {
    let (panel, title) = (format!("{}-inside", p.id), format!("{}-inside-title", p.id));
    html! {
        div.inside id=(panel) popover="auto" role="dialog" aria-labelledby=(title) tabindex="-1" autofocus style=(colors(&p.world)) {
            div.top {
                h2 id=(title) { (p.name) }
                button type="button" popovertarget=(panel) popovertargetaction="hide" { "Close" }
            }
            dl.modules { @for m in p.modules { div { dt { (m.name) } dd { (m.detail) } } } }
            h3 { (p.flow_title) }
            ol { @for step in p.flow { li { (step) } } }
            h3 { "Where it stands" }
            p { (p.scope) }
            h3 { "Built with" }
            p { (p.stack.join(", ")) }
            @if let Some(repo) = p.repo { p { a href=(repo) { "Read the code on GitHub" } } }
        }
    }
}

fn not_found(version: &str) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" style=(colors(&HOME)) {
            (head("Page not found", version, html! {
                base href="/portfolio/";
                meta name="robots" content="noindex";
            }))
            body {
                main.stop.poster.lost {
                    h1 { (kinetic(&["Nothing here"], 7.6)) }
                    div.copy {
                        p { "This page doesn’t exist or has moved." }
                        p.actions { a.button href="./" { "Go to the home page" } }
                    }
                }
            }
        }
    }
}
