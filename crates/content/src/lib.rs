//! Every fact shown on the site, in one place.
//!
//! The HTML generator and the 3D port both read this crate, so the label
//! painted on a container can never disagree with the text beside it.

pub struct Module {
    /// Painted on the container. Keep it under about 20 characters.
    pub name: &'static str,
    pub detail: &'static str,
}

pub struct Project {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub summary: &'static str,
    /// Container paint, sRGB.
    pub color: [u8; 3],
    pub modules: &'static [Module],
    pub flow_title: &'static str,
    pub flow: &'static [&'static str],
    /// Plain statement of scope and limits.
    pub scope: &'static str,
    pub stack: &'static [&'static str],
    pub repo: Option<&'static str>,
}

pub const NAME: &str = "Abdullah Jobayer";
pub const FULL_NAME: &str = "MD Abdullah Jobayer";
pub const EMAIL: &str = "abdullahjobayernavid@gmail.com";
pub const PHONE: &str = "+880 1537 474 560";
pub const PHONE_URI: &str = "tel:+8801537474560";
pub const WHATSAPP: &str = "https://wa.me/8801537474560";
pub const GITHUB: &str = "https://github.com/abdullah2323442";
pub const SOURCE: &str = "https://github.com/abdullah2323442/portfolio";
pub const SITE: &str = "https://abdullah2323442.github.io/portfolio/";

const fn m(name: &'static str, detail: &'static str) -> Module {
    Module { name, detail }
}

pub const PROJECTS: &[Project] = &[
    Project {
        id: "pharmacore",
        name: "PharmaCore",
        kind: "Pharmacy ordering and stock",
        summary: "The system a pharmacy uses to order from its suppliers, receive the goods and keep its accounts straight. It replaces a paper notebook, works in Bangla, and keeps going when the internet drops.",
        color: [15, 118, 104],
        modules: &[
            m("Company ordering", "Turns the day’s short list into one invoice per supplier, inside a single transaction. Manual and automatic orders go through the same code, so they can’t follow different rules."),
            m("Order automation", "Works out what to buy from what is needed, what is left, what is on the way and what was bought elsewhere, then rounds up to bonus packs. It waits if someone is still writing, and one switch turns it all off."),
            m("Receiving", "Handles partial deliveries, returns, bonus goods and shortfalls, and tracks what the supplier still owes on every line."),
            m("Purchase costs", "Finds the real cost of a medicine after layered discounts. A pure calculator with no database access, working in whole paisa, with rounding only at fixed steps."),
            m("Rep ledger", "The running account with each supplier’s sales rep. Entries are only ever added: a mistake gets a correction line, not an edit."),
            m("Approvals", "Fifteen kinds of request, from price changes to staff leave, behind one interface and one inbox, each with a record of who decided what."),
            m("Offline mode", "Work done without a connection waits on the device. When it syncs, the server applies each entry exactly once and checks permissions again."),
            m("Bangla search", "Type in Bangla and find a medicine listed in English, even one letter off. Indexed lookups run before any slow scan."),
        ],
        flow_title: "How an automatic order gets placed",
        flow: &[
            "A scheduler checks every minute for suppliers due today.",
            "Safety checks run: the off switch, orders already sent, and anyone still writing.",
            "The planner calculates quantities and skips medicines without reliable data.",
            "Draft lines are saved where staff can see them.",
            "The shared submitter creates the invoice in one transaction and enforces the limits.",
            "The result is logged, and the owner is told if anything was blocked.",
        ],
        scope: "Private client work, deployed and still being developed, so the code isn’t public. Stock is counted by hand at order time unless the owner switches on automatic tracking. The repository holds more than 3,200 automated test methods.",
        stack: &["Laravel 12", "PHP 8.2+", "Inertia 2", "React 18", "Tailwind CSS", "PHPUnit", "mPDF", "GitHub Actions"],
        repo: None,
    },
    Project {
        id: "commerce",
        name: "Multi-sector commerce",
        kind: "Wholesale, retail and marketplace",
        summary: "One platform that holds several separate businesses: pharmacy wholesale, a shop counter, a public marketplace and more. Each has its own people, prices and rules.",
        color: [214, 84, 38],
        modules: &[
            m("Pricing engine", "One set of rules decides every price: a rate for that customer first, then the medicine, the company and the customer’s tier. The counter, cart and invoice always agree."),
            m("Section access", "Eight account types and nine sections. A visitor who can’t use a section is sent home without learning that it exists."),
            m("Stock lots", "Selling locks the stock row, picks a profitable lot first and stops staff from selling at a loss."),
            m("Offline counter", "Retail sales continue without internet. Each sale syncs once by its reference, and conflicts are flagged to the owner."),
            m("Marketplace", "Sellers list goods for approval, with commission, trust limits for new sellers and price offers from buyers."),
            m("Blind bidding", "Bidders see only their own bid. The seller sees every bid, without names."),
            m("Payments", "Gateway payments are validated on the server and applied once, however many times the callback arrives."),
            m("Product search", "Matches Bangla spelling to English product names and tolerates typing mistakes."),
        ],
        flow_title: "How a sale survives a lost connection",
        flow: &[
            "The device keeps a snapshot of medicines and prices, without costs or stock levels.",
            "A sale is saved locally under a temporary reference.",
            "When the connection returns, waiting sales are sent to a rate-limited endpoint.",
            "If the server already knows the reference, it returns the existing invoice.",
            "If not, it validates the sale, applies the discount limits again and records it in one transaction.",
            "Stock or loss conflicts are flagged and the owner is notified.",
        ],
        scope: "In development. Game top-up orders are still fulfilled by hand because no provider is connected. The repository holds more than 2,300 automated test methods.",
        stack: &["Laravel 12", "PHP 8.2+", "Inertia 2", "React 19", "TypeScript", "Tailwind CSS 4", "PHPUnit", "GitHub Actions"],
        repo: Some("https://github.com/abdullah2323442/ecommerce"),
    },
    Project {
        id: "thesis",
        name: "Thesis management",
        kind: "University administration",
        summary: "Runs a university’s thesis process: who supervises whom, which reports are waiting, and what the reviewer said. Six roles work in it, each with their own screens.",
        color: [28, 88, 160],
        modules: &[
            m("Supervisor lottery", "Assigns supervisors by area of interest, by ranking in turn, or by both. It respects each supervisor’s capacity and shows a preview first."),
            m("Six workspaces", "Admins, advisors, supervisors, co-supervisors, panel members and students each get their own controllers and screens."),
            m("University sync", "Reads students, supervisors and batches from the university’s APIs through rate-limited routes with set timeouts."),
            m("Report review", "Students upload PDFs or slides. Reviewers write on the PDF in the browser and send feedback until the supervisor finalises it."),
            m("Meetings", "Schedules supervision meetings and records who attended."),
            m("Group import", "Advisors load thesis groups from an Excel file, starting from a template the system provides."),
        ],
        flow_title: "How a report moves to approval",
        flow: &[
            "The supervisor creates the report.",
            "The student uploads a PDF or slides.",
            "A reviewer annotates the file in the browser and sends feedback.",
            "The supervisor finalises the report, ready to download.",
        ],
        scope: "One application, not microservices. Advisor, supervisor, co-supervisor and panel roles share a teacher account type.",
        stack: &["Laravel 12", "PHP 8.2+", "Alpine.js", "Tailwind CSS", "PDF.js", "Maatwebsite Excel"],
        repo: Some("https://github.com/abdullah2323442/thesisrepo-backup"),
    },
    Project {
        id: "plant",
        name: "Plant disease detection",
        kind: "Image diagnosis",
        summary: "Photograph a sick leaf and get the likely disease, how sure the system is, and what to do about it.",
        color: [104, 128, 34],
        modules: &[
            m("Leaf scan", "Checks the uploaded photo, sends it to the Plant.id API and reads back diseases with confidence scores and similar images."),
            m("Diagnosis record", "Keeps the full API answer as JSON, so new fields don’t need a database change."),
            m("Treatment advice", "Asks a Hugging Face model for guidance, caches it for a day, and falls back to a built-in knowledge base."),
            m("Private history", "Every scan belongs to one user. Ownership is checked on viewing and deleting, and deleting removes the photo too."),
            m("Help chat", "Answers common questions with keyword rules. It is not an AI model."),
            m("Health checks", "The deploy script runs a health check, and the scheduler repeats it every five minutes."),
        ],
        flow_title: "How a photo becomes a diagnosis",
        flow: &[
            "The user uploads a leaf photo, which is validated and stored.",
            "The Plant.id client encodes it and calls the API.",
            "Treatment advice is added from the model or the knowledge base.",
            "The scan is saved against that user and shown to them.",
        ],
        scope: "It connects existing AI services. I did not train the disease model.",
        stack: &["Laravel 12", "PHP", "Plant.id API", "Hugging Face API", "Guzzle", "Alpine.js", "Tailwind CSS"],
        repo: Some("https://github.com/abdullah2323442/Plant-Disease-Detection"),
    },
    Project {
        id: "inkbyte",
        name: "InkByte",
        kind: "Community blog",
        summary: "A blogging platform with likes, comments, chat between members and a full admin panel.",
        color: [142, 38, 68],
        modules: &[
            m("Reading feed", "Lists posts with category filters and title search, updating without a page reload."),
            m("Admin panel", "Manages posts, categories, comments and users, with bulk actions and activity widgets."),
            m("Google sign-in", "Members can join with Google, or with a password and two-factor login."),
            m("Live chat", "Private messages with attachments, using the Chatify package over Pusher."),
            m("Comments and likes", "Livewire components save each like and comment without leaving the post."),
            m("Two languages", "The home page and blog switch between English and French."),
        ],
        flow_title: "How a like is saved",
        flow: &[
            "A reader presses the like button, a Livewire component.",
            "The server checks they are signed in.",
            "The like is added to or removed from the link between user and post.",
            "Only the button is redrawn, with the new count.",
        ],
        scope: "An early project, from 2023. Chat comes from an existing package that I integrated.",
        stack: &["Laravel 10", "Livewire 3", "Filament 3", "Jetstream", "Socialite", "Pusher", "Tailwind CSS"],
        repo: Some("https://github.com/abdullah2323442/InkByte"),
    },
];

/// Skill group, then the tools in it. Only tools found in the projects above.
pub const SKILLS: &[(&str, &[&str])] = &[
    ("Backend", &["PHP 8", "Laravel 10 to 12", "Eloquent", "Livewire", "Filament", "Scheduled jobs"]),
    ("Frontend", &["React", "TypeScript", "Inertia", "Blade", "Alpine.js", "Tailwind CSS", "Vite"]),
    ("Data", &["MySQL and MariaDB", "SQLite", "Excel import and export", "PDF generation"]),
    ("Integrations", &["REST APIs", "Google sign-in", "Pusher", "Plant.id", "Hugging Face"]),
    (
        "Reliability",
        &["PHPUnit", "Offline sync", "Row locking and transactions", "Role-based access", "GitHub Actions"],
    ),
    ("This site", &["Rust", "WebAssembly", "WebGL2", "GLSL"]),
];

pub const SERVICES: &[(&str, &str)] = &[
    (
        "Laravel applications",
        "From database design to the finished screens, including admin panels, roles and reports.",
    ),
    (
        "Connecting other systems",
        "Payment gateways, sign-in providers, AI services and your existing APIs, with failures handled.",
    ),
    (
        "Taking over a codebase",
        "Finding out why something breaks, fixing the cause and adding tests so it stays fixed.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_fit_on_a_container() {
        for p in PROJECTS {
            assert!((4..=8).contains(&p.modules.len()), "{}", p.name);
            for m in p.modules {
                assert!(m.name.len() <= 20, "{} is too long to paint", m.name);
            }
        }
    }

    #[test]
    fn project_ids_are_unique() {
        for (i, p) in PROJECTS.iter().enumerate() {
            assert!(PROJECTS[i + 1..].iter().all(|q| q.id != p.id));
        }
    }
}
